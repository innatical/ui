use bytemuck::{Pod, Zeroable};
use gpui::{BackdropBlur, DevicePixels, RoundedClip, Size};
use std::num::NonZeroU64;

const MAX_LEVELS: usize = 6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlurParams {
    target_size: [f32; 2],
    source_size: [f32; 2],
    bounds: [f32; 4],
    radii: [f32; 4],
    offset: f32,
    premultiplied: u32,
    fade: f32,
    levels: f32,
    clip: [f32; 4],
    shift: [f32; 2],
    fade_left: f32,
    circular: f32,
}

struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

struct Targets {
    size: (u32, u32),
    scene: Target,
    levels: Vec<Target>,
    /// What each level of nested rounded clips keeps at its corners, side by side in squares of `slot` pixels.
    saved: Vec<Saved>,
}

struct Saved {
    target: Target,
    slot: u32,
}

/// Pixel rectangle in some target, as `(x, y, width, height)`.
#[derive(Clone, Copy)]
struct Rect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

impl Rect {
    fn outward(x0: f32, y0: f32, x1: f32, y1: f32, limit: (u32, u32)) -> Option<Self> {
        let x0 = x0.floor().clamp(0.0, limit.0 as f32) as u32;
        let y0 = y0.floor().clamp(0.0, limit.1 as f32) as u32;
        let x1 = x1.ceil().clamp(0.0, limit.0 as f32) as u32;
        let y1 = y1.ceil().clamp(0.0, limit.1 as f32) as u32;
        (x1 > x0 && y1 > y0).then_some(Self { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
    }
}

/// A blur whose downsampled levels are ready, waiting to be composited into the frame.
/// The end of a rounded clip, waiting to put back what its start kept.
pub(crate) struct PendingRestore {
    bind_group: wgpu::BindGroup,
    corners: Vec<(Rect, u32)>,
}

pub(crate) struct PendingComposite {
    bind_group: wgpu::BindGroup,
    offset: u32,
    scissor: Rect,
    progressive: bool,
}

/// Composites and restores replace what they cover, even where it is transparent: these clear
/// it first, and the composite and restore pipelines then add.
struct Erase {
    composite: wgpu::RenderPipeline,
    composite_progressive: wgpu::RenderPipeline,
    restore: wgpu::RenderPipeline,
}

pub(crate) struct BlurRenderer {
    format: wgpu::TextureFormat,
    premultiplied: bool,
    layout: wgpu::BindGroupLayout,
    progressive_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    composite_progressive: wgpu::RenderPipeline,
    restore: wgpu::RenderPipeline,
    erase: Erase,
    params: Option<wgpu::Buffer>,
    params_stride: u64,
    params_data: Vec<u8>,
    targets: Option<Targets>,
}

impl BlurRenderer {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        premultiplied: bool,
        depth_format: wgpu::TextureFormat,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blur_shaders"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blur.wgsl").into()),
        });
        let texture_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let shared_entries = [
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: NonZeroU64::new(std::mem::size_of::<BlurParams>() as u64),
                },
                count: None,
            },
        ];
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur_layout"),
            entries: &[texture_entry(0), shared_entries[0], shared_entries[1]],
        });
        let mut progressive_entries = shared_entries.to_vec();
        progressive_entries.extend((0..MAX_LEVELS as u32).map(|i| texture_entry(3 + i)));
        let progressive_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur_progressive_layout"),
            entries: &progressive_entries,
        });
        let pipeline_layout = |layout: &wgpu::BindGroupLayout| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("blur_pipeline_layout"),
                bind_group_layouts: &[Some(layout)],
                immediate_size: 0,
            })
        };
        let single = pipeline_layout(&layout);
        let progressive = pipeline_layout(&progressive_layout);
        let pipeline = |name: &str, entry: &str, layout: &wgpu::PipelineLayout, blend: Option<wgpu::BlendState>, depth: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: depth.then(|| wgpu::DepthStencilState {
                    format: depth_format,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("blur_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let params_stride = (std::mem::size_of::<BlurParams>() as u64)
            .next_multiple_of(device.limits().min_uniform_buffer_offset_alignment as u64);
        let erasing = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let adding = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let erase_blend = wgpu::BlendState { color: erasing, alpha: erasing };
        let blend = wgpu::BlendState { color: adding, alpha: adding };
        let erase = Erase {
            composite: pipeline("blur_erase", "fs_erase_composite", &single, Some(erase_blend), true),
            composite_progressive: pipeline(
                "blur_erase_progressive",
                "fs_erase_composite_progressive",
                &progressive,
                Some(erase_blend),
                true,
            ),
            restore: pipeline("rounded_clip_erase", "fs_erase_restore", &single, Some(erase_blend), true),
        };
        Self {
            format,
            premultiplied,
            erase,
            down: pipeline("blur_down", "fs_down", &single, None, false),
            up: pipeline("blur_up", "fs_up", &single, None, false),
            blit: pipeline("blur_blit", "fs_blit", &single, None, false),
            composite: pipeline("blur_composite", "fs_composite", &single, Some(blend), true),
            composite_progressive: pipeline(
                "blur_composite_progressive",
                "fs_composite_progressive",
                &progressive,
                Some(blend),
                true,
            ),
            restore: pipeline("rounded_clip_restore", "fs_restore", &single, Some(blend), true),
            layout,
            progressive_layout,
            sampler,
            params: None,
            params_stride,
            params_data: Vec::new(),
            targets: None,
        }
    }

    pub(crate) fn matches(&self, format: wgpu::TextureFormat, premultiplied: bool) -> bool {
        self.format == format && self.premultiplied == premultiplied
    }

    /// The offscreen texture a frame with blurs is drawn into before it is copied to the surface.
    pub(crate) fn scene_view(&mut self, device: &wgpu::Device, size: Size<DevicePixels>) -> &wgpu::TextureView {
        let size = (size.width.0 as u32, size.height.0 as u32);
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            let target = |label: &str, w: u32, h: u32, usage: wgpu::TextureUsages| {
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                let view = texture.create_view(&Default::default());
                Target { texture, view }
            };
            let none = wgpu::TextureUsages::empty();
            let levels = (1..=MAX_LEVELS).map(|i| target("blur_level", size.0 >> i, size.1 >> i, none)).collect();
            let scene = target("blur_scene", size.0, size.1, wgpu::TextureUsages::COPY_SRC);
            self.targets = Some(Targets { size, scene, levels, saved: Vec::new() });
        }
        &self.targets.as_ref().unwrap().scene.view
    }

    pub(crate) fn begin_frame(&mut self) {
        self.params_data.clear();
    }

    fn push_params(&mut self, params: BlurParams) -> u32 {
        let offset = self.params_data.len();
        self.params_data.extend_from_slice(bytemuck::bytes_of(&params));
        self.params_data.resize(offset + self.params_stride as usize, 0);
        offset as u32
    }

    /// Uploads this frame's pass parameters. Every bind group of the frame refers to this buffer,
    /// so they are created after it.
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let needed = (self.params_data.len() as u64).max(self.params_stride);
        if self.params.as_ref().is_none_or(|b| b.size() < needed) {
            self.params = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("blur_params"),
                size: needed.next_power_of_two(),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        queue.write_buffer(self.params.as_ref().unwrap(), 0, &self.params_data);
    }

    fn progressive_bind_group(&self, device: &wgpu::Device) -> Option<wgpu::BindGroup> {
        let targets = self.targets.as_ref()?;
        let mut entries = vec![
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: self.params.as_ref()?,
                    offset: 0,
                    size: NonZeroU64::new(std::mem::size_of::<BlurParams>() as u64),
                }),
            },
        ];
        entries.extend(targets.levels.iter().enumerate().map(|(i, level)| wgpu::BindGroupEntry {
            binding: 3 + i as u32,
            resource: wgpu::BindingResource::TextureView(&level.view),
        }));
        Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blur_progressive_bind_group"),
            layout: &self.progressive_layout,
            entries: &entries,
        }))
    }

    fn bind_group(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blur_bind_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: self.params.as_ref().unwrap(),
                        offset: 0,
                        size: NonZeroU64::new(std::mem::size_of::<BlurParams>() as u64),
                    }),
                },
            ],
        })
    }

    /// Blurs the region under `blur` from the offscreen scene into the level textures, and
    /// returns what composites the result back. Must be called between render passes.
    pub(crate) fn blur(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        blur: &BackdropBlur,
    ) -> Option<PendingComposite> {
        let size = self.targets.as_ref()?.size;
        let sigma = blur.radius.0.max(0.5);
        let mut levels = ((sigma / 1.2).log2().round() as i32).clamp(1, MAX_LEVELS as i32) as usize;
        while levels > 1 && (size.0 >> levels == 0 || size.1 >> levels == 0) {
            levels -= 1;
        }
        let offset = (sigma / ((1u32 << levels) as f32 * 0.8)).clamp(1.0, 4.0);

        let visible = blur.bounds.intersect(&blur.content_mask.bounds);
        let scissor = Rect::outward(
            visible.origin.x.0,
            visible.origin.y.0,
            visible.origin.x.0 + visible.size.width.0,
            visible.origin.y.0 + visible.size.height.0,
            size,
        )?;
        let pad = sigma * 3.0 + (1u32 << levels) as f32 * 2.0;
        let region = (
            scissor.x as f32 - pad,
            scissor.y as f32 - pad,
            (scissor.x + scissor.w) as f32 + pad,
            (scissor.y + scissor.h) as f32 + pad,
        );

        let level_size = |i: usize| -> (u32, u32) { if i == 0 { size } else { (size.0 >> i, size.1 >> i) } };
        let level_rect = |i: usize| {
            let scale = (1u32 << i) as f32;
            Rect::outward(region.0 / scale, region.1 / scale, region.2 / scale, region.3 / scale, level_size(i))
        };

        let premultiplied = self.premultiplied as u32;
        let clip = [
            scissor.x as f32 / size.0 as f32,
            scissor.y as f32 / size.1 as f32,
            (scissor.x + scissor.w) as f32 / size.0 as f32,
            (scissor.y + scissor.h) as f32 / size.1 as f32,
        ];
        let params = |target: (u32, u32), source: (u32, u32)| BlurParams {
            target_size: [target.0 as f32, target.1 as f32],
            source_size: [source.0 as f32, source.1 as f32],
            bounds: [blur.bounds.origin.x.0, blur.bounds.origin.y.0, blur.bounds.size.width.0, blur.bounds.size.height.0],
            radii: [
                blur.corner_radii.top_left.0,
                blur.corner_radii.top_right.0,
                blur.corner_radii.bottom_right.0,
                blur.corner_radii.bottom_left.0,
            ],
            offset,
            premultiplied,
            fade: blur.fade.0,
            levels: levels as f32,
            clip,
            shift: [0.0; 2],
            fade_left: blur.fade_left.0,
            circular: 0.0,
        };

        let mut passes = Vec::new();
        for i in 1..=levels {
            passes.push((i - 1, i, self.push_params(params(level_size(i), level_size(i - 1)))));
        }
        let progressive = blur.fade.0 != 0.0 || blur.fade_left.0 != 0.0;
        if !progressive {
            for i in (1..levels).rev() {
                passes.push((i + 1, i, self.push_params(params(level_size(i), level_size(i + 1)))));
            }
        }
        let composite_offset = self.push_params(params(size, level_size(1)));
        self.upload(device, queue);

        let targets = self.targets.as_ref()?;
        let view = |i: usize| if i == 0 { &targets.scene.view } else { &targets.levels[i - 1].view };
        for (step, (source, target, offset)) in passes.into_iter().enumerate() {
            let Some(rect) = level_rect(target) else { return None };
            let bind_group = self.bind_group(device, view(source));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blur_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: view(target),
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    depth_slice: None,
                })],
                ..Default::default()
            });
            pass.set_pipeline(if step < levels { &self.down } else { &self.up });
            pass.set_bind_group(0, &bind_group, &[offset]);
            pass.set_scissor_rect(rect.x, rect.y, rect.w, rect.h);
            pass.draw(0..3, 0..1);
        }
        let bind_group = if progressive { self.progressive_bind_group(device)? } else { self.bind_group(device, view(1)) };
        Some(PendingComposite { bind_group, offset: composite_offset, scissor, progressive })
    }

    /// The squares at the corners of a rounded clip that lie outside its rectangle.
    fn corners(clip: &RoundedClip, size: (u32, u32)) -> Vec<Rect> {
        let b = clip.bounds.intersect(&clip.content_mask.bounds);
        let (x0, y0) = (clip.bounds.origin.x.0, clip.bounds.origin.y.0);
        let (x1, y1) = (x0 + clip.bounds.size.width.0, y0 + clip.bounds.size.height.0);
        let r = clip.corner_radii;
        if clip.cutout {
            let (bx0, by0) = (b.origin.x.0, b.origin.y.0);
            return Rect::outward(bx0, by0, bx0 + b.size.width.0, by0 + b.size.height.0, size).into_iter().collect();
        }
        let squares = [
            (x0, y0, r.top_left.0),
            (x1 - r.top_right.0, y0, r.top_right.0),
            (x1 - r.bottom_right.0, y1 - r.bottom_right.0, r.bottom_right.0),
            (x0, y1 - r.bottom_left.0, r.bottom_left.0),
        ];
        let (bx0, by0) = (b.origin.x.0, b.origin.y.0);
        let (bx1, by1) = (bx0 + b.size.width.0, by0 + b.size.height.0);
        squares
            .into_iter()
            .filter(|&(_, _, radius)| radius > 0.0)
            .filter_map(|(x, y, radius)| {
                Rect::outward((x - 1.0).max(bx0), (y - 1.0).max(by0), (x + radius + 1.0).min(bx1), (y + radius + 1.0).min(by1), size)
            })
            .collect()
    }

    /// Keeps what lies at the corners of a rounded clip as it starts, for its end to put back.
    /// Must be called between render passes.
    pub(crate) fn save(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, clip: &RoundedClip, depth: usize) {
        let format = self.format;
        let Some(targets) = self.targets.as_mut() else { return };
        let corners = Self::corners(clip, targets.size);
        let needed = corners.iter().map(|c| c.w.max(c.h)).max().unwrap_or(0).next_multiple_of(32).max(32);
        let saved = |slot: u32| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("rounded_clip_saved"),
                size: wgpu::Extent3d { width: slot * 4, height: slot, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            Saved { target: Target { texture, view }, slot }
        };
        while targets.saved.len() <= depth {
            targets.saved.push(saved(needed));
        }
        if targets.saved[depth].slot < needed {
            targets.saved[depth] = saved(needed);
        }
        let slot = targets.saved[depth].slot;
        for (i, corner) in corners.iter().enumerate() {
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &targets.scene.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: corner.x, y: corner.y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &targets.saved[depth].target.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: i as u32 * slot, y: 0, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d { width: corner.w, height: corner.h, depth_or_array_layers: 1 },
            );
        }
    }

    /// Prepares the end of a rounded clip, which puts back what its start kept.
    pub(crate) fn end_clip(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, clip: &RoundedClip, depth: usize) -> Option<PendingRestore> {
        let size = self.targets.as_ref()?.size;
        let slot = self.targets.as_ref()?.saved.get(depth)?.slot;
        let corners = Self::corners(clip, size);
        if corners.is_empty() {
            return None;
        }
        let corners = corners
            .into_iter()
            .enumerate()
            .map(|(i, corner)| {
                let offset = self.push_params(BlurParams {
                    target_size: [size.0 as f32, size.1 as f32],
                    source_size: [(slot * 4) as f32, slot as f32],
                    bounds: [clip.bounds.origin.x.0, clip.bounds.origin.y.0, clip.bounds.size.width.0, clip.bounds.size.height.0],
                    radii: [
                        clip.corner_radii.top_left.0,
                        clip.corner_radii.top_right.0,
                        clip.corner_radii.bottom_right.0,
                        clip.corner_radii.bottom_left.0,
                    ],
                    offset: if clip.cutout { 1.0 } else { 0.0 },
                    premultiplied: self.premultiplied as u32,
                    fade: 0.0,
                    levels: 0.0,
                    clip: [0.0, 0.0, 1.0, 1.0],
                    shift: [corner.x as f32 - (i as u32 * slot) as f32, corner.y as f32],
                    fade_left: 0.0,
                    circular: if clip.circular { 1.0 } else { 0.0 },
                });
                (corner, offset)
            })
            .collect();
        self.upload(device, queue);
        let bind_group = self.bind_group(device, &self.targets.as_ref()?.saved.get(depth)?.target.view);
        Some(PendingRestore { bind_group, corners })
    }

    /// Puts back what a rounded clip kept at its corners. Leaves the scissor covering `size`.
    pub(crate) fn restore(&self, pending: &PendingRestore, pass: &mut wgpu::RenderPass<'_>, size: Size<DevicePixels>) {
        let (w, h) = (size.width.0 as u32, size.height.0 as u32);
        pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        for (corner, offset) in &pending.corners {
            pass.set_bind_group(0, &pending.bind_group, &[*offset]);
            pass.set_scissor_rect(corner.x, corner.y, corner.w, corner.h);
            pass.set_pipeline(&self.erase.restore);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.restore);
            pass.draw(0..3, 0..1);
        }
        pass.set_scissor_rect(0, 0, w, h);
    }

    /// Draws a blurred region back into the frame. Leaves the scissor covering `size`.
    pub(crate) fn composite(&self, pending: &PendingComposite, pass: &mut wgpu::RenderPass<'_>, size: Size<DevicePixels>) {
        let (w, h) = (size.width.0 as u32, size.height.0 as u32);
        pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        pass.set_bind_group(0, &pending.bind_group, &[pending.offset]);
        pass.set_scissor_rect(pending.scissor.x, pending.scissor.y, pending.scissor.w, pending.scissor.h);
        let erase = if pending.progressive { &self.erase.composite_progressive } else { &self.erase.composite };
        pass.set_pipeline(erase);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(if pending.progressive { &self.composite_progressive } else { &self.composite });
        pass.draw(0..3, 0..1);
        pass.set_scissor_rect(0, 0, w, h);
    }

    /// Copies the offscreen scene to the surface.
    pub(crate) fn present(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame_view: &wgpu::TextureView,
        drawn: Size<DevicePixels>,
    ) {
        let Some(size) = self.targets.as_ref().map(|t| t.size) else { return };
        let offset = self.push_params(BlurParams {
            target_size: [size.0 as f32, size.1 as f32],
            source_size: [size.0 as f32, size.1 as f32],
            bounds: [0.0; 4],
            radii: [0.0; 4],
            offset: 0.0,
            premultiplied: 0,
            fade: 0.0,
            levels: 0.0,
            clip: [0.0, 0.0, 1.0, 1.0],
            shift: [0.0; 2],
            fade_left: 0.0,
            circular: 0.0,
        });
        self.upload(device, queue);
        let bind_group = self.bind_group(device, &self.targets.as_ref().unwrap().scene.view);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("blur_present"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: frame_view,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                depth_slice: None,
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.blit);
        pass.set_bind_group(0, &bind_group, &[offset]);
        pass.set_scissor_rect(0, 0, (drawn.width.0 as u32).min(size.0), (drawn.height.0 as u32).min(size.1));
        pass.draw(0..3, 0..1);
    }
}
