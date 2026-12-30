// The camera: a macro lens that keeps a band in focus, with a vignette and
// film grain that changes on every stop-motion frame.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Lens {
    focus: f32,
    band: f32,
    blur: f32,
    vignette: f32,
    grain: f32,
    seed: f32,
    padding_a: f32,
    padding_b: f32,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> lens: Lens;

const TAPS: i32 = 22;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(screen));
    let outside = max(abs(in.uv.y - lens.focus) - lens.band, 0.0);
    let radius = saturate(outside * 3.5) * lens.blur * size.y / 720.0;

    var color = textureSampleLevel(screen, screen_sampler, in.uv, 0.0).rgb;
    if radius > 0.4 {
        // A golden angle spiral covers the disc evenly.
        var sum = color;
        for (var i = 1; i < TAPS; i++) {
            let angle = f32(i) * 2.39996;
            let reach = sqrt(f32(i) / f32(TAPS)) * radius;
            let offset = vec2(cos(angle), sin(angle)) * reach / size;
            sum += textureSampleLevel(screen, screen_sampler, in.uv + offset, 0.0).rgb;
        }
        color = sum / f32(TAPS);
    }

    var from_center = in.uv - 0.5;
    from_center.x *= min(size.x / size.y, 1.8);
    color *= 1.0 - lens.vignette * smoothstep(0.4, 1.1, length(from_center));

    let pixel = floor(in.uv * size);
    let grain = fract(sin(dot(pixel, vec2(12.9898, 78.233)) + lens.seed) * 43758.5453) - 0.5;
    color *= 1.0 + grain * lens.grain;

    return vec4(color, 1.0);
}
