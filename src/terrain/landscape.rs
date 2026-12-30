//! # Landscape
//!
//! Generates the hills and the layers of clay they are rolled from.

use bevy::math::Vec3;

use super::HALF_WIDTH;
use crate::{
    noise::{fractal_noise, value_noise},
    sculpt::{Field, Paint, shapes},
};

const CELL: f32 = 0.17;
/// Front, back and top of the block of clay.
const FRONT: f32 = 1.7;
const BACK: f32 = -3.0;
const TOP: f32 = 18.0;
/// The clay sags outwards below this height, by at most this much.
const FOOT_HEIGHT: f32 = 3.4;
const FOOT: f32 = 2.6;
/// The highest and lowest ground a landscape starts with.
const HILLS: std::ops::RangeInclusive<f32> = 2.2..=12.5;

/// A set of clay colours for the landscape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Meadow,
    Canyon,
    Winter,
}

impl Theme {
    pub fn next(self) -> Self {
        match self {
            Self::Meadow => Self::Canyon,
            Self::Canyon => Self::Winter,
            Self::Winter => Self::Meadow,
        }
    }

    /// Layers of clay from the surface down.
    pub fn layers(self) -> [Paint; 5] {
        use Paint::{Cream, Grass, Ochre, Orange, Plum, Slate, Teal, Terracotta, White};
        match self {
            Self::Meadow => [Grass, Terracotta, Ochre, Plum, Slate],
            Self::Canyon => [Orange, Cream, Terracotta, Teal, Plum],
            Self::Winter => [White, Slate, Teal, Cream, Plum],
        }
    }
}

pub fn sculpt(theme: Theme, seed: u32) -> Field {
    let heights = Heights::new(seed);
    let min = Vec3::new(-HALF_WIDTH - 2.0, -0.6, BACK - 0.6);
    let max = Vec3::new(HALF_WIDTH + 2.0, TOP, FRONT + FOOT + 0.6);

    Field::sculpt(min, max, CELL, |p| {
        let height = heights.at(p.x) + 0.25 * value_noise(p * 0.6, seed + 9);
        let depth = height - p.y;
        // Dividing by the length of the gradient turns a height into a distance.
        let hills = -depth / (1.0 + heights.slope(p.x).powi(2)).sqrt();
        let lumps = 0.2 * value_noise(p * 0.7, seed + 5) + 0.05 * value_noise(p * 1.9, seed + 6);
        let block = block(sag(p, seed)) + lumps;
        let distance = shapes::smooth_intersection(hills, block, 0.9);

        (distance, layer(theme, p, depth, seed))
    })
}

// Helper functions

struct Heights {
    seed: u32,
    low: f32,
    high: f32,
}

impl Heights {
    fn new(seed: u32) -> Self {
        let mut heights = Self {
            seed,
            low: 0.0,
            high: 1.0,
        };
        let raw = || (-54..=54).map(|x| heights.raw(x as f32 / 54.0 * HALF_WIDTH));
        let low = raw().fold(f32::MAX, f32::min);
        let high = raw().fold(f32::MIN, f32::max);
        heights.low = low;
        heights.high = high;

        heights
    }

    /// Hills stretched so that every landscape uses the full range.
    fn at(&self, x: f32) -> f32 {
        let t = (self.raw(x) - self.low) / (self.high - self.low);

        HILLS.start() + (HILLS.end() - HILLS.start()) * t
    }

    fn slope(&self, x: f32) -> f32 {
        (self.at(x + 0.1) - self.at(x - 0.1)) / 0.2
    }

    fn raw(&self, x: f32) -> f32 {
        let hills = value_noise(Vec3::new(x * 0.13, 0.0, 0.5), self.seed);
        let bumps = value_noise(Vec3::new(x * 0.33, 4.0, 0.5), self.seed);

        hills + bumps * 0.32
    }
}

/// Pulls a point back to where it was before the clay sagged under its own
/// weight. It bulges unevenly at the front and a little at the sides.
fn sag(p: Vec3, seed: u32) -> Vec3 {
    let low = (1.0 - p.y / FOOT_HEIGHT).clamp(0.0, 1.0);
    // The very edge curls back in, like dough that does not stick.
    let curl = (1.0 - p.y / 0.55).clamp(0.0, 1.0).powi(2) * 0.4;
    let folds = value_noise(Vec3::new(p.x * 0.42, 0.0, 1.5), seed + 31);
    let toes = value_noise(Vec3::new(p.x * 1.15, 0.0, 7.5), seed + 32);
    let bulge = low * low * (1.35 + 0.75 * folds + 0.35 * toes) - curl;
    let to_front = (p.z / FRONT).clamp(0.0, 1.0);
    let to_side = ((p.x.abs() - HALF_WIDTH + 3.0) / 3.0).clamp(0.0, 1.0);

    Vec3::new(
        p.x - p.x.signum() * to_side * bulge.min(1.0) * 0.6,
        p.y,
        p.z - to_front * bulge,
    )
}

fn block(p: Vec3) -> f32 {
    let center = Vec3::new(0.0, TOP * 0.5 - 1.5, f32::midpoint(FRONT, BACK));
    let half = Vec3::new(HALF_WIDTH, TOP * 0.5 + 1.1, (FRONT - BACK) * 0.5);

    shapes::rounded_box(p, center, half, 1.0)
}

fn layer(theme: Theme, p: Vec3, depth: f32, seed: u32) -> Paint {
    let layers = theme.layers();
    let wobble = 0.3 * fractal_noise(Vec3::new(p.x * 0.35, p.y * 0.2, p.z * 0.35), seed + 21);
    let depth = depth + wobble;
    if depth < 0.6 {
        return layers[0];
    }
    // Rolled out sheets differ in thickness.
    let sheet = ((depth - 0.6) / 1.05 + 0.25 * wobble) as usize;

    layers[1 + sheet % (layers.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_spans_the_table_between_floor_and_ceiling() {
        let field = sculpt(Theme::Meadow, 3);

        for x in -25..=25 {
            let height = field.surface(x as f32, 0.0).expect("clay everywhere");
            assert!((1.0..16.0).contains(&height));
        }
    }

    #[test]
    fn clay_sags_outwards_near_the_table() {
        let field = sculpt(Theme::Meadow, 3);
        let front = |x: f32, y: f32| {
            (0..60)
                .map(|step| 5.0 - step as f32 * 0.1)
                .find(|z| field.sample(Vec3::new(x, y, *z)) < 0.0)
                .expect("clay behind the front")
        };
        let bulges = (-20..=20).filter(|x| front(*x as f32, 0.7) > front(*x as f32, 2.0));

        assert!(bulges.count() > 30);
    }

    #[test]
    fn seeds_give_different_landscapes() {
        let heights = |seed| sculpt(Theme::Canyon, seed).surface(0.0, 0.0);

        assert_ne!(heights(1), heights(2));
    }
}
