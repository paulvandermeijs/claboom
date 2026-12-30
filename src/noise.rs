//! # Noise
//!
//! Seeded value noise, used wherever clay should look pressed by hand rather
//! than machined.

use bevy::math::{FloatExt, Vec3};

/// Smooth noise in `-1.0..=1.0` that varies over roughly one unit of `p`.
pub fn value_noise(p: Vec3, seed: u32) -> f32 {
    let base = p.floor();
    let t = p - base;
    let t = t * t * (3.0 - 2.0 * t);
    let (x, y, z) = (base.x as i32, base.y as i32, base.z as i32);
    let edge = |dy: i32, dz: i32| {
        let near = hash(x, y + dy, z + dz, seed);
        let far = hash(x + 1, y + dy, z + dz, seed);
        near.lerp(far, t.x)
    };
    let front = edge(0, 0).lerp(edge(1, 0), t.y);
    let back = edge(0, 1).lerp(edge(1, 1), t.y);

    front.lerp(back, t.z) * 2.0 - 1.0
}

/// Three octaves of [`value_noise`], in roughly `-1.0..=1.0`.
pub fn fractal_noise(p: Vec3, seed: u32) -> f32 {
    value_noise(p, seed) * 0.57
        + value_noise(p * 2.03, seed.wrapping_add(1)) * 0.28
        + value_noise(p * 4.11, seed.wrapping_add(2)) * 0.15
}

// Helper functions

fn hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mixed = x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ z.wrapping_mul(2_147_483_647)
        ^ (seed as i32).wrapping_mul(1_442_695_041);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    let mixed = (mixed ^ (mixed >> 16)) as u32;

    (mixed & 0x00ff_ffff) as f32 / 0x00ff_ffff as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_noise_stays_in_range_and_repeats_for_a_seed() {
        for i in 0..500 {
            let p = Vec3::new(i as f32 * 0.37, i as f32 * -0.21, i as f32 * 0.11);
            let value = value_noise(p, 7);

            assert!((-1.0..=1.0).contains(&value));
            assert_eq!(value.to_bits(), value_noise(p, 7).to_bits());
        }
    }

    #[test]
    fn value_noise_depends_on_the_seed() {
        let p = Vec3::new(0.4, 1.7, -2.2);

        assert_ne!(value_noise(p, 1).to_bits(), value_noise(p, 2).to_bits());
    }
}
