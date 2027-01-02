// Dual Kawase backdrop blur: halving downsamples, doubling upsamples, and a
// final upsample that composites into the frame through a rounded rectangle.

struct BlurParams {
    target_size: vec2<f32>,
    source_size: vec2<f32>,
    bounds: vec4<f32>,
    radii: vec4<f32>,
    offset: f32,
    premultiplied: u32,
    fade: f32,
    levels: f32,
    // The visible part of the blur in texture coordinates. Samples stay inside it, so what
    // surrounds the blur doesn't bleed in, as with CSS backdrop-filter.
    clip: vec4<f32>,
    // Where a restore's saved corner sits in the frame, less where it sits in the saved texture.
    shift: vec2<f32>,
    // How far in from the left edge the blur grows to full strength, or zero.
    fade_left: f32,
    // Nonzero for circular corners rather than squircles.
    circular: f32,
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var<uniform> params: BlurParams;
// The downsampled levels a progressive blur blends between, from half size down.
@group(0) @binding(3) var level1: texture_2d<f32>;
@group(0) @binding(4) var level2: texture_2d<f32>;
@group(0) @binding(5) var level3: texture_2d<f32>;
@group(0) @binding(6) var level4: texture_2d<f32>;
@group(0) @binding(7) var level5: texture_2d<f32>;
@group(0) @binding(8) var level6: texture_2d<f32>;

@vertex
fn vs_fullscreen(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
}

fn clamped(uv: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    let half_texel = 0.5 / size;
    return clamp(uv, params.clip.xy + half_texel, max(params.clip.zw - half_texel, params.clip.xy + half_texel));
}

fn tap(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(source, source_sampler, clamped(uv, params.source_size), 0.0);
}

fn upsample(uv: vec2<f32>) -> vec4<f32> {
    let h = 0.5 / params.source_size * params.offset;
    var sum = tap(uv + vec2<f32>(-h.x * 2.0, 0.0));
    sum += tap(uv + vec2<f32>(-h.x, h.y)) * 2.0;
    sum += tap(uv + vec2<f32>(0.0, h.y * 2.0));
    sum += tap(uv + vec2<f32>(h.x, h.y)) * 2.0;
    sum += tap(uv + vec2<f32>(h.x * 2.0, 0.0));
    sum += tap(uv + vec2<f32>(h.x, -h.y)) * 2.0;
    sum += tap(uv + vec2<f32>(0.0, -h.y * 2.0));
    sum += tap(uv + vec2<f32>(-h.x, -h.y)) * 2.0;
    return sum / 12.0;
}

@fragment
fn fs_down(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = position.xy / params.target_size;
    let h = 0.5 / params.source_size * params.offset;
    var sum = tap(uv) * 4.0;
    sum += tap(uv - h);
    sum += tap(uv + h);
    sum += tap(uv + vec2<f32>(h.x, -h.y));
    sum += tap(uv - vec2<f32>(h.x, -h.y));
    return sum / 8.0;
}

@fragment
fn fs_up(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return upsample(position.xy / params.target_size);
}

@fragment
fn fs_blit(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return tap(position.xy / params.target_size);
}

fn rounded_distance(point: vec2<f32>, origin: vec2<f32>, size: vec2<f32>, radii: vec4<f32>) -> f32 {
    let half_size = size * 0.5;
    let center = origin + half_size;
    let p = point - center;
    var radius = select(radii.w, radii.z, p.x > 0.0);
    if (p.y < 0.0) {
        radius = select(radii.x, radii.y, p.x > 0.0);
    }
    let limit = min(half_size.x, half_size.y);
    radius = min(radius, limit);
    var exponent = 2.0;
    if (radius > 0.0 && radius < limit && params.circular == 0.0) {
        let s = saturate((limit - radius) * 2.0 / limit);
        radius = min(radius * mix(1.0, 2.0, s), limit);
        exponent = mix(2.0, 4.0, s);
    }
    let q = abs(p) - half_size + radius;
    let outside = max(q, vec2<f32>(0.0));
    let reach = max(outside.x, outside.y);
    if (exponent <= 2.0 || reach <= 0.0) {
        return length(outside) + min(max(q.x, q.y), 0.0) - radius;
    }
    let unit = max(outside / reach, vec2<f32>(1e-4));
    let sum = pow(unit.x, exponent) + pow(unit.y, exponent);
    let slope = length(pow(unit, vec2<f32>(exponent - 1.0))) / pow(sum, (exponent - 1.0) / exponent);
    return (reach * pow(sum, 1.0 / exponent) - radius) / slope + min(max(q.x, q.y), 0.0);
}

fn coverage_of(position: vec2<f32>) -> f32 {
    return saturate(0.5 - rounded_distance(position, params.bounds.xy, params.bounds.zw, params.radii));
}

// What is drawn additively over the part `coverage` of what lies beneath, already cleared by
// an erase. Scaling every channel mixes in the frame's own encoding, premultiplied or not.
fn finish(color: vec4<f32>, coverage: f32) -> vec4<f32> {
    return color * coverage;
}

fn level_tap(level: i32, raw_uv: vec2<f32>) -> vec4<f32> {
    let uv = clamped(raw_uv, floor(params.target_size / exp2(f32(level))));
    switch level {
        case 1: { return textureSampleLevel(level1, source_sampler, uv, 0.0); }
        case 2: { return textureSampleLevel(level2, source_sampler, uv, 0.0); }
        case 3: { return textureSampleLevel(level3, source_sampler, uv, 0.0); }
        case 4: { return textureSampleLevel(level4, source_sampler, uv, 0.0); }
        case 5: { return textureSampleLevel(level5, source_sampler, uv, 0.0); }
        default: { return textureSampleLevel(level6, source_sampler, uv, 0.0); }
    }
}

// Samples a level with a cubic B-spline, as linear sampling shows its texels when stretched this far.
fn level_cubic(level: i32, uv: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let at = uv * size - 0.5;
    let texel = floor(at);
    let f = at - texel;
    let g = 1.0 - f;
    let w0 = g * g * g / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let near = w0 + w1;
    let far = 1.0 - near;
    let a = (texel - 0.5 + w1 / near) / size;
    let b = (texel + 1.5 + w3 / far) / size;
    return (level_tap(level, a) * near.x + level_tap(level, vec2<f32>(b.x, a.y)) * far.x) * near.y
        + (level_tap(level, vec2<f32>(a.x, b.y)) * near.x + level_tap(level, b) * far.x) * far.y;
}

// Samples a downsampled level, spread as far as the upsampling tent would.
fn level_smooth(level: i32, uv: vec2<f32>) -> vec4<f32> {
    let size = floor(params.target_size / exp2(f32(level)));
    let h = sqrt(max(params.offset * params.offset / 3.0 - 1.0 / 6.0, 0.0)) / size;
    var sum = level_cubic(level, uv - h, size);
    sum += level_cubic(level, uv + h, size);
    sum += level_cubic(level, uv + vec2<f32>(h.x, -h.y), size);
    sum += level_cubic(level, uv - vec2<f32>(h.x, -h.y), size);
    return sum * 0.25;
}

// Ordered dithering by up to half a step, so dark blurs don't show bands.
fn dithered(color: vec4<f32>, position: vec2<f32>) -> vec4<f32> {
    let cell = vec2<u32>(position) & vec2<u32>(3u);
    let z = cell.x ^ cell.y;
    let threshold = ((z & 1u) << 3u) | ((cell.y & 1u) << 2u) | (z & 2u) | ((cell.y & 2u) >> 1u);
    let step = ((f32(threshold) + 0.5) / 16.0 - 0.5) / 255.0;
    return vec4<f32>(color.rgb + step * color.a, color.a);
}

// Blends between downsampled levels so the blur weakens toward the bottom of its bounds, or
// toward the top with a negative fade,
// and fades into what is beneath where it is weaker than the first level.
fn progressive_lod(position: vec2<f32>) -> f32 {
    let bottom = params.bounds.y + params.bounds.w;
    var strength = 1.0;
    if (params.fade > 0.0) {
        strength = saturate((bottom - position.y) / params.fade);
    } else if (params.fade < 0.0) {
        strength = saturate((position.y - params.bounds.y) / -params.fade);
    }
    if (params.fade_left > 0.0) {
        strength *= saturate((position.x - params.bounds.x) / params.fade_left);
    } else if (params.fade_left < 0.0) {
        strength *= saturate((params.bounds.x + params.bounds.z - position.x) / -params.fade_left);
    }
    return strength * params.levels;
}

// Clears what a composite or restore replaces, so drawing it additively after replaces what
// lies beneath, even where that is transparent.
fn erase(amount: f32) -> vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, amount);
}

@fragment
fn fs_erase_composite(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return erase(coverage_of(position.xy));
}

@fragment
fn fs_erase_composite_progressive(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return erase(coverage_of(position.xy) * min(progressive_lod(position.xy), 1.0));
}

@fragment
fn fs_erase_restore(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let inside = coverage_of(position.xy);
    return erase(select(1.0 - inside, inside, params.offset > 0.5));
}

@fragment
fn fs_composite_progressive(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = position.xy / params.target_size;
    let lod = progressive_lod(position.xy);
    var color: vec4<f32>;
    var fade = 1.0;
    if (lod < 1.0) {
        color = level_smooth(1, uv);
        fade = lod;
    } else {
        let low = floor(lod);
        color = level_smooth(i32(low), uv);
        if (lod > low) {
            color = mix(color, level_smooth(i32(low) + 1, uv), lod - low);
        }
    }
    return finish(dithered(color, position.xy), coverage_of(position.xy) * fade);
}

@fragment
fn fs_composite(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return finish(dithered(upsample(position.xy / params.target_size), position.xy), coverage_of(position.xy));
}

// Puts back what a rounded clip kept, wherever it lies outside the clip's rounded rectangle.
@fragment
fn fs_restore(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    // A cutout puts back what lies inside the rectangle; a clip, what lies outside it.
    let inside = coverage_of(position.xy);
    let kept = select(1.0 - inside, inside, params.offset > 0.5);
    return finish(tap((position.xy - params.shift) / params.source_size), kept);
}
