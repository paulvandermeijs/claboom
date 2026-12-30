//! # Stage
//!
//! The set around the landscape: a sweep of paper, a studio lamp, a camera on
//! a tripod and clouds on invisible threads.

mod clouds;

use bevy::{
    asset::RenderAssetUsages,
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{clay::ClayMaterials, lens::Lens, sculpt::Paint};

const CAMERA: Vec3 = Vec3::new(0.0, 11.0, 46.0);
const TARGET: Vec3 = Vec3::new(0.0, 7.4, 0.0);
/// What must fit on screen, whatever its shape.
const VIEW: Vec2 = Vec2::new(38.0, 21.0);

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(clouds::plugin)
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .insert_resource(GlobalAmbientLight {
                brightness: 0.0,
                ..default()
            })
            .insert_resource(ClearColor(Paint::Cream.color()))
            .add_systems(Startup, build_set)
            .add_systems(Update, frame_set);
    }
}

// Helper functions

fn build_set(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Sample4,
        Tonemapping::KhronosPbrNeutral,
        Exposure { ev100: 9.7 },
        Projection::Perspective(PerspectiveProjection {
            near: 5.0,
            far: 140.0,
            ..default()
        }),
        Lens::default(),
        Transform::from_translation(CAMERA).looking_at(TARGET, Vec3::Y),
    ));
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
            minimum_distance: 20.0,
            maximum_distance: 80.0,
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

/// Widens the lens on a narrow screen, so that both edges stay in view.
fn frame_set(windows: Query<&Window>, mut projections: Query<&mut Projection, With<Camera3d>>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let aspect = window.width() / window.height().max(1.0);
    let height = VIEW.y.max(VIEW.x / aspect);
    let fov = 2.0 * (height * 0.5 / CAMERA.z).atan();
    for mut projection in &mut projections {
        let Projection::Perspective(lens) = projection.bypass_change_detection() else {
            continue;
        };
        if (lens.fov - fov).abs() > 1e-4 {
            lens.fov = fov;
            projection.set_changed();
        }
    }
}

/// A sheet of paper that lies on the table and curves up behind the set.
fn paper_sweep() -> Mesh {
    const COLUMNS: u32 = 48;
    const HALF: f32 = 70.0;
    let mut profile = vec![
        Vec2::new(40.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(-6.0, 0.0),
    ];
    let radius = 12.0;
    profile.extend((1..=24).map(|i| {
        let angle = i as f32 / 24.0 * std::f32::consts::FRAC_PI_2;
        Vec2::new(-6.0 - angle.sin() * radius, radius - angle.cos() * radius)
    }));
    profile.extend((1..=12).map(|i| Vec2::new(-6.0 - radius, radius + i as f32 * 4.0)));

    let rows = profile.len() as u32;
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for point in &profile {
        for column in 0..=COLUMNS {
            let x = (column as f32 / COLUMNS as f32 * 2.0 - 1.0) * HALF;
            let position = Vec3::new(x, point.y, point.x);
            positions.push(position);
            colors.push(pool_of_light(position));
        }
    }
    let uv: Vec<Vec2> = positions.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    let uv_b: Vec<Vec2> = positions.iter().map(|p| Vec2::new(p.z, 1.0)).collect();
    let mut indices = Vec::new();
    for row in 0..rows - 1 {
        for column in 0..COLUMNS {
            let a = row * (COLUMNS + 1) + column;
            let b = a + COLUMNS + 1;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
    .with_computed_smooth_normals()
}

/// The lamp falls off towards the edges of the paper.
fn pool_of_light(p: Vec3) -> [f32; 4] {
    let distance = Vec2::new(p.x / 34.0, (p.y - 9.0) / 26.0).length();
    let light = 1.05 - 0.42 * distance.min(1.4).powf(1.6);
    let color = Paint::Cream.linear() * light;

    color.extend(1.0).to_array()
}
