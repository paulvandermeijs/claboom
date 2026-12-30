// The clay surface: finger smudges, thumb presses, nicks and fingerprints as
// a bump map, uneven colour, and a waxy light at the edges.
//
// The marks and the wax follow the clay material of fournarin/claymation
// (MIT, https://github.com/fournarin/claymation), rewritten for Bevy.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Clay {
    // Depth of the marks, share of places without a fingerprint, marks per unit, uneven tint.
    marks: vec4<f32>,
    // Wax, grime in the hollows, stop-motion seed, strength of the boil.
    finish: vec4<f32>,
    sky: vec4<f32>,
    ground: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> clay: Clay;

fn hash(p: vec3<f32>) -> f32 {
    let q = fract(p * 0.3183099 + vec3(0.71, 0.113, 0.419)) * 17.0;
    return fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let t = fract(p);
    let f = t * t * (3.0 - 2.0 * t);
    let near = mix(
        mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), f.x),
        mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), f.x),
        f.y,
    );
    let far = mix(
        mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), f.x),
        mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), f.x),
        f.y,
    );
    return mix(near, far, f.z) * 2.0 - 1.0;
}

fn fbm(p: vec3<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.03 + 7.1) * 0.28 + noise(p * 4.11 + 3.7) * 0.17;
}

// Here and there a fingertip: a shallow oval dent with soft ridges that loop
// around its core. The ridges fade out before they are too fine for the
// screen, where they would look like scratches; the dent stays.
const RIDGES: f32 = 52.0;

fn fingerprints(p: vec3<f32>, pixel: f32) -> f32 {
    if clay.marks.y <= 0.0 {
        return 0.0;
    }
    let base = floor(p - 0.5);
    var nearest = 9.0;
    var id = vec3(0.0);
    var delta = vec3(0.0);
    for (var i = 0; i < 8; i++) {
        let cell = base + vec3(f32(i & 1), f32((i >> 1) & 1), f32((i >> 2) & 1));
        let center = vec3(hash(cell), hash(cell + 31.7), hash(cell + 57.3));
        let d = cell + center - p;
        let distance = dot(d, d);
        if distance < nearest {
            nearest = distance;
            id = cell;
            delta = d;
        }
    }
    if nearest >= 0.1764 || hash(id + 11.3) < clay.marks.y {
        return 0.0;
    }
    let angle = hash(id + 5.1) * 6.2831;
    let across = vec3(cos(angle), sin(angle), 0.0);
    let oval = length(delta + across * dot(delta, across) * 0.45);
    let pad = 1.0 - smoothstep(0.12, 0.4, oval);
    // The loops lean over a little, as on a real finger.
    let whorl = length(delta + across * (0.7 * dot(delta, across) + 0.05)) + 0.035 * noise(p * 3.5);
    let per_pixel = pixel * RIDGES / 6.2831;
    let ridges = sin(whorl * RIDGES) * (1.0 - smoothstep(0.07, 0.2, per_pixel));
    let pressure = smoothstep(-0.7, 0.3, noise(p * 3.0 + 2.0));
    return pad * (ridges * 0.13 * pressure - 0.28);
}

// Height of the marks at a point of the piece. The finest layer is only
// added where it is larger than a pixel.
fn marks(p: vec3<f32>, pixel: f32) -> f32 {
    let q = p * clay.marks.z;
    let drift = noise(q * 0.45 + 41.0);
    let smudge = fbm(vec3(q.x + 0.3 * drift, (q.y + 0.4 * drift) * 1.35, q.z));
    let press = smoothstep(0.1, 0.7, noise(q * 0.9 + 17.0)) * -0.75;
    let ragged = noise(q * 6.0) + 0.2 * noise(q * 19.0);
    let nicks = smoothstep(0.45, 0.95, ragged) * -0.1 * (1.0 - smoothstep(0.05, 0.2, pixel));
    let prints = fingerprints(q * 0.9, pixel * 0.9);
    // Every stop-motion frame the clay looks touched again.
    let touched = noise(q * 1.7 + clay.finish.z * vec3(3.17, 1.91, 2.53)) * clay.finish.w;
    return smudge + press + nicks + prints + touched;
}

// Tilts the normal along the slope of `height`, which is in world units.
fn bump(world: vec3<f32>, normal: vec3<f32>, height: f32) -> vec3<f32> {
    let dx = dpdx(world);
    let dy = dpdy(world);
    let r1 = cross(dy, normal);
    let r2 = cross(normal, dx);
    let det = dot(dx, r1);
    if abs(det) < 1e-10 {
        return normal;
    }
    var slope = sign(det) * (dpdx(height) * r1 + dpdy(height) * r2);
    // A sliver of surface seen edge on is not a cliff.
    slope /= max(1.0, length(slope) / (abs(det) * 0.7));
    return normalize(abs(det) * normal - slope);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let local = vec3(in.uv, in.uv_b.x);
    let shade = in.uv_b.y;
    let q = local * clay.marks.z;
    let pixel = length(fwidth(q));
    let height = marks(local, pixel);

    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.N = bump(in.world_position.xyz, pbr.N, height * clay.marks.x);
    pbr.clearcoat_N = pbr.N;

    let tint = 0.13 * fbm(q * 0.6 + 4.0) - 0.04 * smoothstep(0.3, 0.9, noise(q * 3.0));
    let grime = 1.0 - clay.finish.y * (1.0 - smoothstep(-1.0, 0.9, height));
    var albedo = pbr.material.base_color.rgb * (1.0 + clay.marks.w * tint) * grime;
    // Light that bounces around inside a hollow takes on the colour of the clay.
    albedo *= mix(albedo * 0.9 + 0.1, vec3(1.0), smoothstep(0.0, 0.8, shade));
    pbr.material.base_color = vec4(albedo, 1.0);
    let roughness = pbr.material.perceptual_roughness + 0.14 * fbm(q * 0.7 + 1.3);
    pbr.material.perceptual_roughness = clamp(roughness, 0.1, 1.0);
    pbr.diffuse_occlusion = vec3(shade);

    var color = apply_pbr_lighting(pbr).rgb;
    // The key light is dimmed a little in hollows its shadow map cannot see.
    color *= mix(0.55, 1.0, smoothstep(0.1, 0.75, shade));
    let dome = mix(clay.ground.rgb, clay.sky.rgb, pbr.N.y * 0.5 + 0.5);
    color += albedo * dome * shade;
    // A cool lamp from behind separates the hills from the paper. It is not a
    // real light, because WebGL 2 supports only one with a direction.
    let back = saturate(dot(pbr.N, normalize(vec3(2.0, 3.0, -4.0))));
    color += albedo * vec3(0.17, 0.18, 0.2) * back * shade;

    // Wax: shade in clay is a deeper colour instead of grey, and the edges
    // glow faintly with it.
    let light = dot(color, vec3(0.2126, 0.7152, 0.0722));
    let dark = 1.0 - smoothstep(0.02, 0.55, light);
    color = max(mix(vec3(light), color, 1.0 + 0.35 * clay.finish.x * dark), vec3(0.0));
    let rim = 1.0 - saturate(dot(pbr.N, pbr.V));
    color += clay.finish.x * 0.22 * albedo * rim * rim * (0.4 + light) * shade;

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, vec4(color, 1.0));
    return out;
}
