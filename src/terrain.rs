//! # Terrain
//!
//! The landscape on the table: one block of clay that can be scooped,
//! tunnelled and added to. What loses its footing comes down.

mod clumps;
mod foot;
mod landscape;

use std::ops::Range;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

pub use clumps::Clump;
pub use landscape::Theme;

use crate::{
    clay::ClayMaterials,
    physics,
    sculpt::{ClayMesh, Field, Paint},
};

/// The world runs from `-HALF_WIDTH` to `HALF_WIDTH` along `x`.
pub const HALF_WIDTH: f32 = 27.0;
/// Clay below this height cannot be removed, so there is always a landscape.
pub const FLOOR: f32 = 0.7;

/// Grid columns in one separately meshed slice of the landscape.
const SLICE: i32 = 16;
/// How far a change reaches beyond its own edge: shade and smooth joins.
const MARGIN: f32 = 2.0;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((clumps::plugin, foot::plugin)).add_systems(
            FixedUpdate,
            rebuild_slices
                .run_if(resource_exists::<Terrain>)
                .before(PhysicsSet::SyncBackend),
        );
    }
}

/// The clay landscape and the slices of it that must be meshed again.
#[derive(Resource)]
pub struct Terrain {
    pub theme: Theme,
    seed: u32,
    /// Whether the table around it has been laid out.
    is_dressed: bool,
    field: Field,
    stale: Vec<bool>,
    may_have_loose_pieces: bool,
}

impl Terrain {
    pub fn new(theme: Theme, seed: u32) -> Self {
        let field = landscape::sculpt(theme, seed);
        let slices = (field.dims().x / SLICE + 1) as usize;
        let stale = vec![true; slices];

        Self {
            theme,
            seed,
            is_dressed: false,
            field,
            stale,
            may_have_loose_pieces: false,
        }
    }

    /// Distance to the clay: negative below the surface.
    pub fn distance(&self, p: Vec3) -> f32 {
        self.field.sample(p)
    }

    pub fn normal(&self, p: Vec3) -> Vec3 {
        self.field.normal(p)
    }

    /// Height of the surface on the line where the tanks stand.
    pub fn height(&self, x: f32) -> f32 {
        self.field.surface(x, 0.0).unwrap_or(0.0)
    }

    /// The clay at a point, for debris in matching colours.
    pub fn paint(&self, p: Vec3) -> Paint {
        self.field.paint_at(self.field.coord_at(p))
    }

    pub fn scoop(&mut self, center: Vec3, radius: f32) {
        self.field.scoop(center, radius, FLOOR);
        self.may_have_loose_pieces = true;
        self.mark(center.x - radius, center.x + radius);
    }

    pub fn press(&mut self, center: Vec3, radius: f32, paint: Paint) {
        self.field.press(center, radius, paint);
        self.mark(center.x - radius, center.x + radius);
    }

    fn mark(&mut self, from: f32, to: f32) {
        let slice = |x: f32| self.field.coord_at(Vec3::X * x).x / SLICE;
        let first = slice(from - MARGIN).max(0) as usize;
        let last = slice(to + MARGIN).max(0) as usize;
        for stale in self.stale.iter_mut().take(last + 1).skip(first) {
            *stale = true;
        }
    }
}

/// One slice of the landscape: a mesh and a collider.
#[derive(Component)]
struct Slice(usize);

// Helper functions

fn rebuild_slices(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
    slices: Query<(Entity, &Slice)>,
) {
    let stale: Vec<usize> = (0..terrain.stale.len())
        .filter(|index| terrain.stale[*index])
        .collect();
    for index in stale {
        terrain.stale[index] = false;
        let clay = ClayMesh::build_slice(&terrain.field, columns(index));
        let old = slices.iter().find(|(_, slice)| slice.0 == index);
        if let Some((entity, _)) = old {
            commands.entity(entity).despawn();
        }
        let mesh = clay.to_mesh(Vec3::ZERO);
        let Ok(collider) = Collider::trimesh(clay.positions, clay.triangles) else {
            continue;
        };
        commands.spawn((
            Slice(index),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.ground.clone()),
            collider,
            physics::ground_groups(),
            Friction::new(1.0),
        ));
    }
}

fn columns(slice: usize) -> Range<i32> {
    let start = slice as i32 * SLICE;

    start..start + SLICE
}
