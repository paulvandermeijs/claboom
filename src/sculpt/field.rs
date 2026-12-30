//! # Field
//!
//! The grid of distances and paint that holds one sculpted piece.

use bevy::math::{FloatExt, IVec3, Vec3};

use super::{Paint, shapes};
use crate::noise::value_noise;

/// A signed distance field with a colour in every cell.
///
/// The outermost layer of samples must stay in the air, so that the surface
/// is always closed.
#[derive(Clone, Debug)]
pub struct Field {
    pub origin: Vec3,
    pub cell: f32,
    dims: IVec3,
    distance: Vec<f32>,
    paint: Vec<Paint>,
}

impl Field {
    /// Samples `sculpt` on a grid that covers `min` to `max`.
    ///
    /// `sculpt` returns the signed distance to the surface and the paint.
    pub fn sculpt(min: Vec3, max: Vec3, cell: f32, sculpt: impl Fn(Vec3) -> (f32, Paint)) -> Self {
        let dims = ((max - min) / cell).ceil().as_ivec3() + IVec3::ONE;
        let mut field = Self::solid(min, cell, dims);
        for index in 0..field.distance.len() {
            let (distance, paint) = sculpt(field.position(field.coord(index)));
            field.distance[index] = distance;
            field.paint[index] = paint;
        }
        field.seal();

        field
    }

    /// A grid of air, to be filled in with [`Field::set`].
    pub fn empty(origin: Vec3, cell: f32, dims: IVec3) -> Self {
        let mut field = Self::solid(origin, cell, dims);
        field.distance.fill(cell);

        field
    }

    pub fn dims(&self) -> IVec3 {
        self.dims
    }

    /// World position of a grid sample.
    pub fn position(&self, coord: IVec3) -> Vec3 {
        self.origin + coord.as_vec3() * self.cell
    }

    /// The grid sample at or just below `p`, which may lie outside the grid.
    pub fn coord_at(&self, p: Vec3) -> IVec3 {
        ((p - self.origin) / self.cell).floor().as_ivec3()
    }

    /// Distance stored at `coord`; anything outside the grid is air.
    pub fn at(&self, coord: IVec3) -> f32 {
        self.index(coord)
            .map_or(self.cell, |index| self.distance[index])
    }

    pub fn paint_at(&self, coord: IVec3) -> Paint {
        self.index(coord)
            .map_or(Paint::default(), |index| self.paint[index])
    }

    pub fn set(&mut self, coord: IVec3, distance: f32, paint: Paint) {
        let Some(index) = self.index(coord) else {
            return;
        };
        self.distance[index] = distance;
        self.paint[index] = paint;
    }

    /// Distance at any point, blended between the surrounding samples.
    pub fn sample(&self, p: Vec3) -> f32 {
        let grid = (p - self.origin) / self.cell;
        let base = grid.floor();
        let t = grid - base;
        let base = base.as_ivec3();
        let row = |dy: i32, dz: i32| {
            let near = self.at(base + IVec3::new(0, dy, dz));
            let far = self.at(base + IVec3::new(1, dy, dz));
            near.lerp(far, t.x)
        };
        let front = row(0, 0).lerp(row(1, 0), t.y);
        let back = row(0, 1).lerp(row(1, 1), t.y);

        front.lerp(back, t.z)
    }

    /// Direction in which the distance grows fastest: out of the clay.
    pub fn normal(&self, p: Vec3) -> Vec3 {
        let step = self.cell * 0.75;
        let slope = |axis: Vec3| self.sample(p + axis * step) - self.sample(p - axis * step);

        Vec3::new(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z)).normalize_or(Vec3::Y)
    }

    /// Height of the highest clay surface at `x`, `z`.
    pub fn surface(&self, x: f32, z: f32) -> Option<f32> {
        let top = self.position(self.dims - IVec3::ONE).y;
        let steps = self.dims.y * 2;
        let step = self.cell * 0.5;
        (0..steps)
            .map(|i| top - i as f32 * step)
            .find(|y| self.sample(Vec3::new(x, *y, z)) < 0.0)
    }

    /// Scoops a ball out of the clay and pushes a soft rim up around it.
    pub fn scoop(&mut self, center: Vec3, radius: f32, floor: f32) {
        let rim = radius * 0.22;
        self.edit(center, radius + rim * 3.0, |p, distance, paint| {
            if p.y < floor {
                return (distance, paint);
            }
            let from_center = p.distance(center);
            let swell = ((from_center - radius - rim * 0.6) / rim).powi(2);
            let distance = distance - rim * 0.45 * (-swell).exp();
            let hole = radius - from_center;
            // The hole fades out towards the floor instead of ending in a cut.
            let hole = hole.min((p.y - floor) * 1.5);

            (
                shapes::smooth_intersection(distance, hole, radius * 0.12),
                paint,
            )
        });
    }

    /// Presses a flattened, lumpy ball of clay onto whatever is there.
    pub fn press(&mut self, center: Vec3, radius: f32, color: Paint) {
        self.edit(center, radius * 1.6, |p, distance, paint| {
            let lumps = 0.14 * radius * value_noise(p * 1.6 / radius, color as u32);
            let radii = Vec3::new(1.15, 0.85, 1.0) * radius;
            let ball = shapes::ellipsoid(p, center, radii) + lumps;
            let paint = if ball < distance { color } else { paint };

            (shapes::smooth_union(distance, ball, radius * 0.4), paint)
        });
    }

    /// Runs `change` on every sample within `reach` of `center`.
    pub fn edit(
        &mut self,
        center: Vec3,
        reach: f32,
        change: impl Fn(Vec3, f32, Paint) -> (f32, Paint),
    ) {
        let low = self.coord_at(center - Vec3::splat(reach)).max(IVec3::ONE);
        let high = self
            .coord_at(center + Vec3::splat(reach))
            .min(self.dims - IVec3::splat(2));
        for z in low.z..=high.z {
            for y in low.y..=high.y {
                for x in low.x..=high.x {
                    let coord = IVec3::new(x, y, z);
                    let p = self.position(coord);
                    let (distance, paint) = change(p, self.at(coord), self.paint_at(coord));
                    self.set(coord, distance, paint);
                }
            }
        }
    }

    pub(super) fn index(&self, coord: IVec3) -> Option<usize> {
        let inside = coord.cmpge(IVec3::ZERO).all() && coord.cmplt(self.dims).all();

        inside.then(|| (coord.x + self.dims.x * (coord.y + self.dims.y * coord.z)) as usize)
    }

    pub(super) fn coord(&self, index: usize) -> IVec3 {
        let index = index as i32;
        let layer = self.dims.x * self.dims.y;

        IVec3::new(
            index % self.dims.x,
            index % layer / self.dims.x,
            index / layer,
        )
    }

    pub(super) fn distances(&self) -> &[f32] {
        &self.distance
    }

    fn solid(origin: Vec3, cell: f32, dims: IVec3) -> Self {
        let size = (dims.x * dims.y * dims.z) as usize;
        let distance = vec![-cell; size];
        let paint = vec![Paint::default(); size];

        Self {
            origin,
            cell,
            dims,
            distance,
            paint,
        }
    }

    fn seal(&mut self) {
        for index in 0..self.distance.len() {
            let coord = self.coord(index);
            let edge = coord.cmpeq(IVec3::ZERO).any() || coord.cmpeq(self.dims - 1).any();
            if edge {
                self.distance[index] = self.distance[index].max(self.cell * 0.5);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> Field {
        Field::sculpt(Vec3::splat(-3.0), Vec3::splat(3.0), 0.2, |p| {
            let half = Vec3::new(2.5, 1.0, 2.5);
            (shapes::rounded_box(p, Vec3::ZERO, half, 0.1), Paint::Grass)
        })
    }

    #[test]
    fn scoop_lowers_the_surface_and_leaves_the_floor() {
        let mut field = block();
        let before = field.surface(0.0, 0.0).expect("clay at the centre");

        field.scoop(Vec3::Y, 4.0, -0.5);

        let after = field.surface(0.0, 0.0).expect("the floor stays");
        assert!(after < before - 1.0);
        assert!(after >= -0.8);
    }

    #[test]
    fn press_raises_the_surface_in_the_new_paint() {
        let mut field = block();
        let before = field.surface(0.0, 0.0).expect("clay at the centre");

        field.press(Vec3::Y, 0.8, Paint::Red);

        let after = field.surface(0.0, 0.0).expect("clay at the centre");
        assert!(after > before + 0.5);
        let coord = field.coord_at(Vec3::Y * 1.4);
        assert_eq!(field.paint_at(coord), Paint::Red);
    }

    #[test]
    fn normal_points_out_of_the_clay() {
        let normal = block().normal(Vec3::Y);

        assert!(normal.y > 0.95);
    }

    #[test]
    fn everything_outside_the_grid_is_air() {
        let field = block();

        assert!(field.sample(Vec3::splat(50.0)) > 0.0);
        assert!(field.surface(50.0, 0.0).is_none());
    }
}
