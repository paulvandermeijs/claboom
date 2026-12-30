//! # Mesher
//!
//! Turns a [`Field`] into triangles with the surface nets method: one vertex
//! in every cell the surface passes through, joined into quads. The shade in
//! the hollows is measured from the field and baked into the vertices.

use std::{collections::HashMap, ops::Range};

use bevy::{
    asset::RenderAssetUsages,
    math::{IVec3, Vec2, Vec3},
    mesh::{Indices, Mesh, PrimitiveTopology},
    platform::hash::FixedHasher,
};

use super::Field;

/// Distances above the surface at which the shade in a hollow is measured.
const SHADE_STEPS: [f32; 4] = [0.15, 0.4, 0.9, 1.7];

/// A triangle mesh of clay, ready to be drawn or used as a collider.
///
/// The clay shader needs to know where a vertex sits in its own piece, so
/// that finger marks move along with it. That position and the shade travel
/// in the two texture coordinates.
#[derive(Clone, Debug, Default)]
pub struct ClayMesh {
    pub positions: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    shades: Vec<f32>,
}

impl ClayMesh {
    /// Meshes the whole field.
    pub fn build(field: &Field) -> Self {
        Self::build_slice(field, 1..field.dims().x)
    }

    /// Meshes the samples in `columns` along `x`; neighbouring slices join
    /// without a seam.
    pub fn build_slice(field: &Field, columns: Range<i32>) -> Self {
        let mut builder = Builder {
            field,
            mesh: Self::default(),
            vertices: HashMap::default(),
        };
        let dims = field.dims();
        for x in columns.start.max(1)..columns.end.min(dims.x) {
            for z in 1..dims.z {
                for y in 1..dims.y {
                    builder.add_quads(IVec3::new(x, y, z));
                }
            }
        }

        builder.mesh
    }

    /// Converts to a mesh for the clay material. `offset` shifts the finger
    /// marks, so that pieces with the same shape do not look alike.
    pub fn to_mesh(&self, offset: Vec3) -> Mesh {
        let marks = self.positions.iter().map(|p| *p + offset);
        let uv: Vec<Vec2> = marks.clone().map(|p| Vec2::new(p.x, p.y)).collect();
        let uv_b: Vec<Vec2> = marks
            .zip(&self.shades)
            .map(|(p, shade)| Vec2::new(p.z, *shade))
            .collect();
        let indices = self.triangles.iter().flatten().copied().collect();

        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors.clone())
        .with_inserted_indices(Indices::U32(indices))
    }
}

struct Builder<'a> {
    field: &'a Field,
    mesh: ClayMesh,
    vertices: HashMap<IVec3, u32, FixedHasher>,
}

impl Builder<'_> {
    /// Adds a quad for each of the three edges that leave `coord`, if the
    /// surface crosses it.
    fn add_quads(&mut self, coord: IVec3) {
        let inside = self.field.at(coord) < 0.0;
        let axes = [
            (IVec3::X, IVec3::Y, IVec3::Z),
            (IVec3::Y, IVec3::Z, IVec3::X),
            (IVec3::Z, IVec3::X, IVec3::Y),
        ];
        for (axis, u, v) in axes {
            if inside == (self.field.at(coord + axis) < 0.0) {
                continue;
            }
            let corners = [coord - u - v, coord - v, coord, coord - u];
            let [a, b, c, d] = corners.map(|cell| self.vertex(cell));
            let triangles = if inside {
                [[a, b, c], [a, c, d]]
            } else {
                [[a, c, b], [a, d, c]]
            };
            self.mesh.triangles.extend(triangles);
        }
    }

    fn vertex(&mut self, cell: IVec3) -> u32 {
        if let Some(index) = self.vertices.get(&cell) {
            return *index;
        }
        let position = surface_point(self.field, cell);
        let normal = self.field.normal(position);
        let index = self.mesh.positions.len() as u32;
        self.mesh.positions.push(position);
        self.mesh.normals.push(normal);
        self.mesh.colors.push(blend_paint(self.field, cell));
        self.mesh.shades.push(shade(self.field, position, normal));
        self.vertices.insert(cell, index);

        index
    }
}

// Helper functions

fn corners(cell: IVec3) -> impl Iterator<Item = IVec3> {
    (0..8).map(move |i| cell + IVec3::new(i & 1, i >> 1 & 1, i >> 2 & 1))
}

/// Average of the points where the surface crosses the edges of `cell`.
fn surface_point(field: &Field, cell: IVec3) -> Vec3 {
    let mut sum = Vec3::ZERO;
    let mut count = 0.0;
    for from in corners(cell) {
        for axis in [IVec3::X, IVec3::Y, IVec3::Z] {
            let to = from + axis;
            if (to - cell).max_element() > 1 {
                continue;
            }
            let (near, far) = (field.at(from), field.at(to));
            if (near < 0.0) == (far < 0.0) {
                continue;
            }
            let t = near / (near - far);
            sum += field.position(from).lerp(field.position(to), t);
            count += 1.0;
        }
    }
    if count == 0.0 {
        return field.position(cell);
    }

    sum / count
}

fn blend_paint(field: &Field, cell: IVec3) -> [f32; 4] {
    let sum = corners(cell)
        .map(|corner| field.paint_at(corner).linear())
        .sum::<Vec3>();

    (sum / 8.0).extend(1.0).to_array()
}

/// How much open sky a point sees: 1.0 in the open, towards 0.0 in a hollow.
fn shade(field: &Field, position: Vec3, normal: Vec3) -> f32 {
    let mut blocked = 0.0;
    let mut total = 0.0;
    for (i, step) in SHADE_STEPS.into_iter().enumerate() {
        let weight = 0.7_f32.powi(i as i32);
        let found = field.sample(position + normal * step);
        blocked += weight * (1.0 - found / step).clamp(0.0, 1.0);
        total += weight;
    }

    1.0 - blocked / total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sculpt::{Paint, shapes};

    fn ball() -> Field {
        Field::sculpt(Vec3::splat(-1.5), Vec3::splat(1.5), 0.15, |p| {
            (shapes::sphere(p, Vec3::ZERO, 1.0), Paint::Red)
        })
    }

    #[test]
    fn vertices_lie_on_the_surface() {
        let mesh = ClayMesh::build(&ball());

        assert!(mesh.triangles.len() > 100);
        for position in &mesh.positions {
            assert!((position.length() - 1.0).abs() < 0.05);
        }
    }

    #[test]
    fn triangles_face_outwards() {
        let mesh = ClayMesh::build(&ball());

        for triangle in &mesh.triangles {
            let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
            let normal = (b - a).cross(c - a);
            assert!(normal.dot(a + b + c) >= -1e-6);
        }
    }

    #[test]
    fn slices_add_up_to_the_whole() {
        let field = ball();
        let whole = ClayMesh::build(&field);
        let left = ClayMesh::build_slice(&field, 1..9);
        let right = ClayMesh::build_slice(&field, 9..field.dims().x);

        let sliced = left.triangles.len() + right.triangles.len();
        assert_eq!(sliced, whole.triangles.len());
    }
}
