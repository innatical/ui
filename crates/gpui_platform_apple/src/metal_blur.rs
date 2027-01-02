use anyhow::{Context as _, Result};
use gpui::{BackdropBlur, DevicePixels, RoundedClip, Size};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBlendFactor, MTLBlendOperation, MTLBlitCommandEncoder, MTLCommandBuffer, MTLCommandEncoder, MTLCompareFunction,
    MTLDepthStencilDescriptor, MTLDepthStencilState, MTLDevice, MTLLibrary, MTLLoadAction,
    MTLPixelFormat, MTLPrimitiveType, MTLRenderCommandEncoder, MTLRenderPassDescriptor,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLSamplerAddressMode,
    MTLSamplerDescriptor, MTLSamplerMinMagFilter, MTLSamplerState, MTLScissorRect, MTLStorageMode,
    MTLOrigin, MTLSize, MTLStoreAction, MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
    MTLViewport,
};
use std::{mem, ptr};

const MAX_LEVELS: usize = 6;

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Pipeline = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;

#[repr(C)]
#[derive(Clone, Copy)]
struct BlurParams {
    target_size: [f32; 2],
    source_size: [f32; 2],
    bounds: [f32; 4],
    radii: [f32; 4],
    offset: f32,
    fade: f32,
    levels: f32,
    fade_left: f32,
    clip: [f32; 4],
    shift: [f32; 2],
    circular: f32,
    _pad: f32,
}

#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    fn outward(x0: f32, y0: f32, x1: f32, y1: f32, limit: (usize, usize)) -> Option<Self> {
        let x0 = x0.floor().clamp(0.0, limit.0 as f32) as usize;
        let y0 = y0.floor().clamp(0.0, limit.1 as f32) as usize;
        let x1 = x1.ceil().clamp(0.0, limit.0 as f32) as usize;
        let y1 = y1.ceil().clamp(0.0, limit.1 as f32) as usize;
        (x1 > x0 && y1 > y0).then(|| Self { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
    }

    fn scissor(self) -> MTLScissorRect {
        MTLScissorRect { x: self.x, y: self.y, width: self.w, height: self.h }
    }
}

struct Targets {
    size: (usize, usize),
    scene: Texture,
    levels: Vec<Texture>,
    /// What each level of nested rounded clips keeps at its corners, side by side in squares of `slot` pixels.
    saved: Vec<(Texture, usize)>,
}

/// The end of a rounded clip, waiting to put back what its start kept.
pub(crate) struct PendingRestore {
    depth: usize,
    corners: Vec<(Rect, BlurParams)>,
}

/// A blur whose downsampled levels are ready, waiting to be composited into the frame.
pub(crate) struct PendingComposite {
    params: BlurParams,
    scissor: Rect,
    progressive: bool,
}

pub(crate) struct MetalBlur {
    down: Pipeline,
    up: Pipeline,
    blit: Pipeline,
    composite: Pipeline,
    composite_progressive: Pipeline,
    restore: Pipeline,
    always: Retained<ProtocolObject<dyn MTLDepthStencilState>>,
    sampler: Retained<ProtocolObject<dyn MTLSamplerState>>,
    targets: Option<Targets>,
}

impl MetalBlur {
    pub(crate) fn new(
        device: &ProtocolObject<dyn MTLDevice>,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<Self> {
        let pipeline = |label: &str, fragment: &str, blending: bool, depth: bool| -> Result<Pipeline> {
            let vertex_fn = library
                .newFunctionWithName(&NSString::from_str("blur_vertex"))
                .context("locating blur_vertex")?;
            let fragment_fn = library
                .newFunctionWithName(&NSString::from_str(fragment))
                .with_context(|| format!("locating {fragment}"))?;
            let descriptor = MTLRenderPipelineDescriptor::new();
            descriptor.setLabel(Some(&NSString::from_str(label)));
            descriptor.setVertexFunction(Some(&vertex_fn));
            descriptor.setFragmentFunction(Some(&fragment_fn));
            // SAFETY: Index zero is within the pipeline's color attachment array.
            let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
            color.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            color.setBlendingEnabled(blending);
            color.setRgbBlendOperation(MTLBlendOperation::Add);
            color.setAlphaBlendOperation(MTLBlendOperation::Add);
            color.setSourceRGBBlendFactor(MTLBlendFactor::SourceAlpha);
            color.setSourceAlphaBlendFactor(MTLBlendFactor::One);
            color.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
            color.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
            if depth {
                descriptor.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
            }
            device
                .newRenderPipelineStateWithDescriptor_error(&descriptor)
                .with_context(|| format!("creating {label} render pipeline"))
        };
        let depth = MTLDepthStencilDescriptor::new();
        depth.setDepthCompareFunction(MTLCompareFunction::Always);
        depth.setDepthWriteEnabled(false);
        let sampler = MTLSamplerDescriptor::new();
        sampler.setMinFilter(MTLSamplerMinMagFilter::Linear);
        sampler.setMagFilter(MTLSamplerMinMagFilter::Linear);
        sampler.setSAddressMode(MTLSamplerAddressMode::ClampToEdge);
        sampler.setTAddressMode(MTLSamplerAddressMode::ClampToEdge);
        Ok(Self {
            down: pipeline("blur_down", "blur_down_fragment", false, false)?,
            up: pipeline("blur_up", "blur_up_fragment", false, false)?,
            blit: pipeline("blur_blit", "blur_blit_fragment", false, false)?,
            composite: pipeline("blur_composite", "blur_composite_fragment", true, true)?,
            restore: pipeline("rounded_clip_restore", "rounded_clip_restore_fragment", true, true)?,
            composite_progressive: pipeline(
                "blur_composite_progressive",
                "blur_composite_progressive_fragment",
                true,
                true,
            )?,
            always: device
                .newDepthStencilStateWithDescriptor(&depth)
                .context("creating blur depth state")?,
            sampler: device
                .newSamplerStateWithDescriptor(&sampler)
                .context("creating blur sampler")?,
            targets: None,
        })
    }

    /// The offscreen texture a frame with blurs is drawn into before it is copied to the target.
    pub(crate) fn scene_texture(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        size: Size<DevicePixels>,
    ) -> Result<Texture> {
        let size = (size.width.0 as usize, size.height.0 as usize);
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            let texture = |w: usize, h: usize| -> Result<Texture> {
                let descriptor = MTLTextureDescriptor::new();
                // SAFETY: The dimensions are positive and this descriptor creates a 2D texture.
                unsafe {
                    descriptor.setWidth(w.max(1));
                    descriptor.setHeight(h.max(1));
                }
                descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
                descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
                descriptor.setStorageMode(MTLStorageMode::Private);
                device.newTextureWithDescriptor(&descriptor).context("allocating blur texture")
            };
            let levels = (1..=MAX_LEVELS)
                .map(|i| texture(size.0 >> i, size.1 >> i))
                .collect::<Result<_>>()?;
            self.targets = Some(Targets { size, scene: texture(size.0, size.1)?, levels, saved: Vec::new() });
        }
        Ok(self.targets.as_ref().unwrap().scene.clone())
    }

    fn pass(
        &self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        load: MTLLoadAction,
        pipeline: &Pipeline,
        source: &ProtocolObject<dyn MTLTexture>,
        params: &BlurParams,
        scissor: Option<Rect>,
    ) -> Result<()> {
        let descriptor = MTLRenderPassDescriptor::new();
        // SAFETY: Index zero is within the render pass's color attachment array.
        let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
        color.setTexture(Some(target));
        color.setLoadAction(load);
        color.setStoreAction(MTLStoreAction::Store);
        let encoder = command_buffer
            .renderCommandEncoderWithDescriptor(&descriptor)
            .context("creating blur render command encoder")?;
        encoder.setViewport(MTLViewport {
            originX: 0.0,
            originY: 0.0,
            width: target.width() as f64,
            height: target.height() as f64,
            znear: 0.0,
            zfar: 1.0,
        });
        self.encode(&encoder, pipeline, source, params, scissor);
        encoder.endEncoding();
        Ok(())
    }

    fn encode(
        &self,
        encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
        pipeline: &Pipeline,
        source: &ProtocolObject<dyn MTLTexture>,
        params: &BlurParams,
        scissor: Option<Rect>,
    ) {
        encoder.setRenderPipelineState(pipeline);
        if let Some(scissor) = scissor {
            encoder.setScissorRect(scissor.scissor());
        }
        // SAFETY: The texture, sampler, and copied parameters match the blur shaders' slots.
        unsafe {
            encoder.setFragmentTexture_atIndex(Some(source), 0);
            encoder.setFragmentSamplerState_atIndex(Some(&self.sampler), 0);
            encoder.setFragmentBytes_length_atIndex(
                ptr::NonNull::from(params).cast(),
                mem::size_of::<BlurParams>(),
                0,
            );
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
    }

    /// Blurs the region under `blur` from the offscreen scene into the level textures, and
    /// returns what composites the result back. Must be called between render passes.
    pub(crate) fn blur(
        &self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        blur: &BackdropBlur,
    ) -> Result<Option<PendingComposite>> {
        let Some(targets) = self.targets.as_ref() else { return Ok(None) };
        let size = targets.size;
        let sigma = blur.radius.0.max(0.5);
        let mut levels = ((sigma / 1.2).log2().round() as i32).clamp(1, MAX_LEVELS as i32) as usize;
        while levels > 1 && (size.0 >> levels == 0 || size.1 >> levels == 0) {
            levels -= 1;
        }
        let offset = (sigma / ((1u32 << levels) as f32 * 0.8)).clamp(1.0, 4.0);

        let visible = blur.bounds.intersect(&blur.content_mask.bounds);
        let Some(scissor) = Rect::outward(
            visible.origin.x.0,
            visible.origin.y.0,
            visible.origin.x.0 + visible.size.width.0,
            visible.origin.y.0 + visible.size.height.0,
            size,
        ) else {
            return Ok(None);
        };
        let pad = sigma * 3.0 + (1u32 << levels) as f32 * 2.0;
        let region = (
            scissor.x as f32 - pad,
            scissor.y as f32 - pad,
            (scissor.x + scissor.w) as f32 + pad,
            (scissor.y + scissor.h) as f32 + pad,
        );
        let level_size = |i: usize| (size.0 >> i, size.1 >> i);
        let clip = [
            scissor.x as f32 / size.0 as f32,
            scissor.y as f32 / size.1 as f32,
            (scissor.x + scissor.w) as f32 / size.0 as f32,
            (scissor.y + scissor.h) as f32 / size.1 as f32,
        ];
        let level_rect = |i: usize| {
            let scale = (1u32 << i) as f32;
            Rect::outward(region.0 / scale, region.1 / scale, region.2 / scale, region.3 / scale, level_size(i))
        };
        let texture = |i: usize| if i == 0 { &targets.scene } else { &targets.levels[i - 1] };
        let params = |target: (usize, usize), source: (usize, usize)| BlurParams {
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
            fade: blur.fade.0,
            levels: levels as f32,
            fade_left: blur.fade_left.0,
            clip,
            shift: [0.0; 2],
            circular: 0.0,
            _pad: 0.0,
        };

        for i in 1..=levels {
            let Some(rect) = level_rect(i) else { return Ok(None) };
            self.pass(command_buffer, texture(i), MTLLoadAction::Load, &self.down, texture(i - 1), &params(level_size(i), level_size(i - 1)), Some(rect))?;
        }
        let progressive = blur.fade.0 != 0.0 || blur.fade_left.0 != 0.0;
        for i in (1..levels).rev().filter(|_| !progressive) {
            let Some(rect) = level_rect(i) else { return Ok(None) };
            self.pass(command_buffer, texture(i), MTLLoadAction::Load, &self.up, texture(i + 1), &params(level_size(i), level_size(i + 1)), Some(rect))?;
        }
        Ok(Some(PendingComposite { params: params(size, level_size(1)), scissor, progressive }))
    }

    /// The squares at the corners of a rounded clip that lie outside its rectangle.
    fn corners(clip: &RoundedClip, size: (usize, usize)) -> Vec<Rect> {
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
    pub(crate) fn save(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        clip: &RoundedClip,
        depth: usize,
    ) -> Result<()> {
        let Some(targets) = self.targets.as_mut() else { return Ok(()) };
        let corners = Self::corners(clip, targets.size);
        let needed = corners.iter().map(|c| c.w.max(c.h)).max().unwrap_or(0).next_multiple_of(32).max(32);
        let saved = |slot: usize| -> Result<(Texture, usize)> {
            let descriptor = MTLTextureDescriptor::new();
            // SAFETY: The dimensions are positive and this descriptor creates a 2D texture.
            unsafe {
                descriptor.setWidth(slot * 4);
                descriptor.setHeight(slot);
            }
            descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            descriptor.setUsage(MTLTextureUsage::ShaderRead);
            descriptor.setStorageMode(MTLStorageMode::Private);
            let texture = device.newTextureWithDescriptor(&descriptor).context("allocating rounded clip texture")?;
            Ok((texture, slot))
        };
        while targets.saved.len() <= depth {
            targets.saved.push(saved(needed)?);
        }
        if targets.saved[depth].1 < needed {
            targets.saved[depth] = saved(needed)?;
        }
        if corners.is_empty() {
            return Ok(());
        }
        let (texture, slot) = &targets.saved[depth];
        let blit = command_buffer.blitCommandEncoder().context("creating blit command encoder")?;
        for (i, corner) in corners.iter().enumerate() {
            // SAFETY: The region lies within the scene, and its slot within the saved texture; both share a pixel format.
            unsafe {
                blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                    &targets.scene,
                    0,
                    0,
                    MTLOrigin { x: corner.x, y: corner.y, z: 0 },
                    MTLSize { width: corner.w, height: corner.h, depth: 1 },
                    texture,
                    0,
                    0,
                    MTLOrigin { x: i * slot, y: 0, z: 0 },
                );
            }
        }
        blit.endEncoding();
        Ok(())
    }

    /// Prepares the end of a rounded clip, which puts back what its start kept.
    pub(crate) fn end_clip(&self, clip: &RoundedClip, depth: usize) -> Option<PendingRestore> {
        let targets = self.targets.as_ref()?;
        let corners = Self::corners(clip, targets.size);
        let slot = targets.saved.get(depth)?.1;
        if corners.is_empty() {
            return None;
        }
        let size = [targets.size.0 as f32, targets.size.1 as f32];
        let corners = corners
            .into_iter()
            .enumerate()
            .map(|(i, corner)| {
                let params = BlurParams {
                    target_size: size,
                    source_size: [(slot * 4) as f32, slot as f32],
                    bounds: [clip.bounds.origin.x.0, clip.bounds.origin.y.0, clip.bounds.size.width.0, clip.bounds.size.height.0],
                    radii: [
                        clip.corner_radii.top_left.0,
                        clip.corner_radii.top_right.0,
                        clip.corner_radii.bottom_right.0,
                        clip.corner_radii.bottom_left.0,
                    ],
                    offset: if clip.cutout { 1.0 } else { 0.0 },
                    fade: 0.0,
                    levels: 0.0,
                    fade_left: 0.0,
                    clip: [0.0, 0.0, 1.0, 1.0],
                    shift: [corner.x as f32 - (i * slot) as f32, corner.y as f32],
                    circular: if clip.circular { 1.0 } else { 0.0 },
                    _pad: 0.0,
                };
                (corner, params)
            })
            .collect();
        Some(PendingRestore { depth, corners })
    }

    /// Puts back what a rounded clip kept at its corners, then restores the full scissor.
    pub(crate) fn restore(&self, pending: &PendingRestore, encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>) {
        let Some(targets) = self.targets.as_ref() else { return };
        encoder.setDepthStencilState(Some(&self.always));
        for (corner, params) in &pending.corners {
            self.encode(encoder, &self.restore, &targets.saved[pending.depth].0, params, Some(*corner));
        }
        encoder.setScissorRect(MTLScissorRect { x: 0, y: 0, width: targets.size.0, height: targets.size.1 });
    }

    /// Draws a blurred region back into the frame, then restores the full viewport and scissor.
    pub(crate) fn composite(
        &self,
        pending: &PendingComposite,
        encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    ) {
        let Some(targets) = self.targets.as_ref() else { return };
        encoder.setDepthStencilState(Some(&self.always));
        if pending.progressive {
            for (index, level) in targets.levels.iter().enumerate() {
                // SAFETY: Slots 1 through 6 are the progressive composite's level textures.
                unsafe { encoder.setFragmentTexture_atIndex(Some(level), index + 1) };
            }
        }
        let pipeline = if pending.progressive { &self.composite_progressive } else { &self.composite };
        self.encode(encoder, pipeline, &targets.levels[0], &pending.params, Some(pending.scissor));
        encoder.setScissorRect(MTLScissorRect { x: 0, y: 0, width: targets.size.0, height: targets.size.1 });
    }

    /// Copies the offscreen scene to the frame's target.
    pub(crate) fn present(
        &self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
    ) -> Result<()> {
        let Some(targets) = self.targets.as_ref() else { return Ok(()) };
        let size = [targets.size.0 as f32, targets.size.1 as f32];
        let params = BlurParams {
            target_size: size,
            source_size: size,
            bounds: [0.0; 4],
            radii: [0.0; 4],
            offset: 0.0,
            fade: 0.0,
            levels: 0.0,
            fade_left: 0.0,
            clip: [0.0, 0.0, 1.0, 1.0],
            shift: [0.0; 2],
            circular: 0.0,
            _pad: 0.0,
        };
        self.pass(command_buffer, target, MTLLoadAction::DontCare, &self.blit, &targets.scene, &params, None)
    }
}
