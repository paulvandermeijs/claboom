//! # Shapes
//!
//! Signed distance functions for the basic lumps, and the smooth joins that
//! make two lumps look pressed together.

use bevy::math::{FloatExt, Vec2, Vec3};

pub fn sphere(p: Vec3, center: Vec3, radius: f32) -> f32 {
    p.distance(center) - radius
}

pub fn ellipsoid(p: Vec3, center: Vec3, radii: Vec3) -> f32 {
    let p = p - center;
    let scaled = (p / radii).length();
    let gradient = (p / (radii * radii)).length();
    if gradient < 1e-5 {
        return -radii.min_element();
    }

    scaled * (scaled - 1.0) / gradient
}

pub fn capsule(p: Vec3, from: Vec3, to: Vec3, radius: f32) -> f32 {
    let axis = to - from;
    let t = ((p - from).dot(axis) / axis.length_squared().max(1e-6)).clamp(0.0, 1.0);

    p.distance(from + axis * t) - radius
}

/// A box whose corners are rounded by `round`, which counts towards `half`.
pub fn rounded_box(p: Vec3, center: Vec3, half: Vec3, round: f32) -> f32 {
    let q = (p - center).abs() - (half - Vec3::splat(round));

    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
}

/// A ring around the `x` axis.
pub fn ring_x(p: Vec3, center: Vec3, radius: f32, thickness: f32) -> f32 {
    let p = p - center;
    let across = Vec2::new(p.y, p.z).length() - radius;

    Vec2::new(across, p.x).length() - thickness
}

/// Union of two shapes that melts together over a distance of `blend`.
pub fn smooth_union(a: f32, b: f32, blend: f32) -> f32 {
    let t = (0.5 + 0.5 * (b - a) / blend).clamp(0.0, 1.0);

    b.lerp(a, t) - blend * t * (1.0 - t)
}

/// Intersection of two shapes with an edge rounded over `blend`.
pub fn smooth_intersection(a: f32, b: f32, blend: f32) -> f32 {
    -smooth_union(-a, -b, blend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_negative_inside_and_positive_outside() {
        let far = Vec3::splat(5.0);
        let shapes: [fn(Vec3) -> f32; 4] = [
            |p| sphere(p, Vec3::ZERO, 1.0),
            |p| ellipsoid(p, Vec3::ZERO, Vec3::new(1.0, 2.0, 0.5)),
            |p| capsule(p, Vec3::NEG_X, Vec3::X, 0.5),
            |p| rounded_box(p, Vec3::ZERO, Vec3::ONE, 0.2),
        ];

        for shape in shapes {
            assert!(shape(Vec3::ZERO) < 0.0);
            assert!(shape(far) > 0.0);
        }
    }

    #[test]
    fn smooth_union_is_never_smaller_than_a_hard_union() {
        assert!(smooth_union(0.1, 0.1, 0.5) < 0.1);
        assert!((smooth_union(-3.0, 4.0, 0.5) + 3.0).abs() < 1e-5);
    }
}
