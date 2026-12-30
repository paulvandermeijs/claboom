//! # Foot of the landscape
//!
//! Where the clay meets the table: leftover balls that rolled down, and a
//! soft shadow that keeps the landscape from floating.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rand::{RngExt, SeedableRng, rngs::StdRng, seq::IndexedRandom};

use super::{HALF_WIDTH, Terrain};
use crate::{clay::ClayMaterials, lumps::Lumps};

const LEFTOVERS: usize = 46;
/// The part of the table that can catch the shadow.
const SHADOW_HALF: Vec2 = Vec2::new(HALF_WIDTH + 6.0, 8.0);
const SHADOW_CELL: f32 = 0.35;
/// Darkness right at the clay, and how far it reaches.
const SHADOW_DEPTH: f32 = 0.5;
const SHADOW_REACH: f32 = 0.75;

/// Something that belongs to one landscape and goes when it goes.
#[derive(Component)]
pub struct Dressing;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, dress.run_if(resource_exists::<Terrain>));
}

// Helper functions

fn dress(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standards: ResMut<Assets<StandardMaterial>>,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    old: Query<Entity, With<Dressing>>,
) {
    if terrain.is_dressed {
        return;
    }
    terrain.is_dressed = true;
    for entity in &old {
        commands.entity(entity).despawn();
    }

    commands.spawn((
        Dressing,
        NotShadowCaster,
        Mesh3d(meshes.add(contact_shadow(&terrain))),
        MeshMaterial3d(standards.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Multiply,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.03, 0.0),
    ));
    let mut rng = StdRng::seed_from_u64(u64::from(terrain.seed));
    for index in 0..LEFTOVERS {
        let pose = leftover(&terrain, &mut rng);
        let paint = terrain.theme.layers().choose(&mut rng).copied();
        commands.spawn((
            Dressing,
            Mesh3d(lumps.mesh(paint.unwrap_or_default(), index as u32)),
            MeshMaterial3d(materials.piece.clone()),
            pose,
        ));
    }
}

/// A squashed ball on the table, close to the clay it came from.
fn leftover(terrain: &Terrain, rng: &mut impl RngExt) -> Transform {
    let x = rng.random_range(-HALF_WIDTH..HALF_WIDTH);
    // Many small ones, a few big ones.
    let size = 0.13 + 0.42 * rng.random_range(0.0..1.0_f32).powi(3);
    let gap = size * 0.6 + 1.6 * rng.random_range(0.0..1.0_f32).powi(2);
    let z = front(terrain, x) + gap;
    let turn = Quat::from_rotation_y(rng.random_range(0.0..std::f32::consts::TAU));

    Transform::from_xyz(x, size * 0.62, z)
        .with_rotation(turn)
        .with_scale(Vec3::new(size * 1.1, size * 0.78, size))
}

/// Where the clay ends in front, just above the table.
fn front(terrain: &Terrain, x: f32) -> f32 {
    (0..60)
        .map(|step| 6.0 - step as f32 * 0.1)
        .find(|z| terrain.distance(Vec3::new(x, 0.3, *z)) < 0.0)
        .unwrap_or(0.0)
}

/// A sheet over the table that darkens it around the clay.
fn contact_shadow(terrain: &Terrain) -> Mesh {
    let cells = (SHADOW_HALF * 2.0 / SHADOW_CELL).as_uvec2();
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for row in 0..=cells.y {
        for column in 0..=cells.x {
            let at = Vec2::new(column as f32, row as f32) * SHADOW_CELL - SHADOW_HALF;
            let edge = SHADOW_HALF - at.abs();
            // The sheet itself must not have a visible edge.
            let fade = (edge.min_element() / 1.5).clamp(0.0, 1.0);
            let light = 1.0 - (1.0 - light_near(terrain, at)) * fade;
            positions.push(Vec3::new(at.x, 0.0, at.y));
            // Light that is left in the shade bounced off warm clay.
            colors.push([light, light.powf(1.12), light.powf(1.25), 1.0]);
        }
    }
    let mut indices = Vec::new();
    for row in 0..cells.y {
        for column in 0..cells.x {
            let a = row * (cells.x + 1) + column;
            let b = a + cells.x + 1;
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    let normals = vec![Vec3::Y; positions.len()];

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Share of the light that reaches a spot on the table.
fn light_near(terrain: &Terrain, at: Vec2) -> f32 {
    // Outside the grid the distance is unknown, but so far away it is light.
    let samples = (0..12).map(|step| {
        let reach = step as f32 * 0.2;
        let is_clay = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
            .into_iter()
            .any(|way| {
                let point = at + way * reach;
                terrain.distance(Vec3::new(point.x, 0.4, point.y)) < 0.0
            });
        (reach, is_clay)
    });
    let nearest = samples
        .filter(|(_, is_clay)| *is_clay)
        .map(|(reach, _)| reach)
        .next();

    nearest.map_or(1.0, |reach| {
        1.0 - SHADOW_DEPTH * (-(reach / SHADOW_REACH).powi(2)).exp()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Theme;

    #[test]
    fn leftovers_lie_in_front_of_the_clay() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let mut rng = StdRng::seed_from_u64(1);

        for _ in 0..50 {
            let pose = leftover(&terrain, &mut rng);
            assert!(pose.translation.z > 1.0);
            assert!(pose.translation.y < 0.6);
        }
    }

    #[test]
    fn table_is_darkest_next_to_the_clay() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let edge = front(&terrain, 0.0);

        let near = light_near(&terrain, Vec2::new(0.0, edge + 0.1));
        let further = light_near(&terrain, Vec2::new(0.0, edge + 1.2));
        let away = light_near(&terrain, Vec2::new(0.0, edge + 4.0));

        assert!(near < further && further <= away);
        assert!((away - 1.0).abs() < 1e-6);
    }
}
