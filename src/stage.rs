//! # Stage
//!
//! The set around the landscape: a sweep of paper, a studio lamp and clouds
//! on invisible threads.

mod clouds;

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{clay::ClayMaterials, sculpt::Paint};

/// Where the paper starts to curve up, at the back, sides and front.
const BACK: f32 = -6.0;
const SIDE: f32 = 62.0;
const FRONT: f32 = 60.0;
/// Radius of the curve from the table to the wall.
const CURVE: f32 = 14.0;
/// Radius of the corners, seen from above.
const CORNER: f32 = 26.0;

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(clouds::plugin)
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .insert_resource(GlobalAmbientLight {
                brightness: 0.0,
                ..default()
            })
            .insert_resource(ClearColor(Paint::Cream.color()))
            .add_systems(Startup, build_set);
    }
}

// Helper functions

fn build_set(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
) {
    commands.spawn((
        DirectionalLight {
            color: Color::srgb_u8(0xff, 0xf1, 0xe2),
            illuminance: 3500.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.06,
            shadow_normal_bias: 3.0,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 40.0,
            maximum_distance: 102.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-2.8, 3.7, 4.4).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(paper_sweep())),
        MeshMaterial3d(materials.backdrop.clone()),
    ));
}

/// Paper that lies on the table and curves up behind the set and beside it,
/// so that a camera between the hills never sees where it ends.
fn paper_sweep() -> Mesh {
    let footprint = footprint();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut rows = 0;
    let mut add_row = |height: f32, outward: f32, slope: f32| {
        for (point, direction) in &footprint {
            let ground = *point + *direction * outward;
            positions.push(Vec3::new(ground.x, height, ground.y));
            let lean = -*direction * slope.sin();
            normals.push(Vec3::new(lean.x, slope.cos(), lean.y));
        }
        rows += 1;
    };
    for step in 0..=24 {
        let angle = step as f32 / 24.0 * FRAC_PI_2;
        let height = CURVE * (1.0 - angle.cos());
        add_row(height, CURVE * angle.sin(), angle);
    }
    for step in 1..=16 {
        add_row(CURVE + step as f32 * 4.0, CURVE, FRAC_PI_2);
    }
    let columns = footprint.len() as u32;
    for row in 0..rows - 1 {
        for column in 0..columns - 1 {
            let a = row * columns + column;
            let b = a + columns;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }

    // The table: strips from the middle of the footprint to its edge.
    let first = positions.len() as u32;
    let strips = 24;
    let middle = Vec2::new(0.0, 20.0);
    for strip in 0..=strips {
        let reach = strip as f32 / strips as f32;
        for (point, _) in &footprint {
            let ground = middle.lerp(*point, reach);
            positions.push(Vec3::new(ground.x, 0.0, ground.y));
            normals.push(Vec3::Y);
        }
    }
    for strip in 0..strips {
        for column in 0..columns - 1 {
            let a = first + strip * columns + column;
            let b = a + columns;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }

    let colors: Vec<[f32; 4]> = positions.iter().map(|p| pool_of_light(*p)).collect();
    let uv: Vec<Vec2> = positions.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    let uv_b: Vec<Vec2> = positions.iter().map(|p| Vec2::new(p.z, 1.0)).collect();

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// The line on the table where the paper starts to curve, from the front
/// left around the back to the front right, with the way out at each point.
fn footprint() -> Vec<(Vec2, Vec2)> {
    let corner = |center: Vec2, start: f32| {
        (0..=16).map(move |step| {
            let direction = Vec2::from_angle(start + step as f32 / 16.0 * FRAC_PI_2);
            (center + direction * CORNER, direction)
        })
    };
    let side = |x: f32, z: f32| (Vec2::new(x * SIDE, z), Vec2::new(x, 0.0));
    let center = |x: f32| Vec2::new(x * (SIDE - CORNER), BACK + CORNER);

    let mut points = vec![side(-1.0, FRONT), side(-1.0, FRONT * 0.6)];
    points.extend(corner(center(-1.0), PI));
    // Enough points along the back for the light to fall off smoothly.
    points.extend((-7..=7).map(|step| {
        let x = step as f32 / 8.0 * (SIDE - CORNER);
        (Vec2::new(x, BACK), Vec2::NEG_Y)
    }));
    points.extend(corner(center(1.0), PI + FRAC_PI_2));
    points.extend([side(1.0, FRONT * 0.6), side(1.0, FRONT)]);

    points
}

/// The lamp falls off towards the edges of the paper.
fn pool_of_light(p: Vec3) -> [f32; 4] {
    let distance = Vec2::new(p.x / 51.0, (p.y - 13.5) / 39.0).length();
    let light = 1.05 - 0.42 * distance.min(1.3).powf(1.6);
    let color = Paint::Cream.linear() * light;

    color.extend(1.0).to_array()
}
