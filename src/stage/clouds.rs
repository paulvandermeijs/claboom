//! # Clouds
//!
//! Clouds on invisible threads that drift with the wind.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    clay::ClayMaterials,
    noise::value_noise,
    sculpt::{ClayMesh, Field, Paint, shapes},
    shell::Wind,
    stop_motion::{FRAMES_PER_SECOND, on_frame},
};

/// Where a cloud leaves the set and comes back on the other side.
const EDGE: f32 = 42.0;
const CLOUDS: [(f32, f32, f32); 7] = [
    (-34.0, 21.6, 1.35),
    (-21.0, 23.4, 1.0),
    (-9.0, 21.0, 1.5),
    (3.0, 22.8, 1.15),
    (14.0, 21.4, 1.4),
    (25.0, 23.2, 1.05),
    (36.0, 21.8, 1.4),
];

#[derive(Component)]
struct Cloud;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, hang_clouds)
        .add_systems(Update, drift.run_if(on_frame));
}

// Helper functions

fn hang_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
) {
    for (index, (x, y, size)) in CLOUDS.into_iter().enumerate() {
        commands.spawn((
            Cloud,
            // On the paper behind them, their shadows look like darker clouds.
            NotShadowCaster,
            Mesh3d(meshes.add(sculpt_cloud(index as u32))),
            MeshMaterial3d(materials.piece.clone()),
            Transform::from_xyz(x, y, -5.0 - (index % 2) as f32 * 1.5)
                .with_scale(Vec3::splat(size)),
        ));
    }
}

fn drift(wind: Res<Wind>, mut clouds: Query<&mut Transform, With<Cloud>>) {
    let step = wind.0 * 0.45 / FRAMES_PER_SECOND;
    for mut pose in &mut clouds {
        pose.translation.x += step;
        if pose.translation.x.abs() > EDGE {
            pose.translation.x = -EDGE * pose.translation.x.signum();
        }
    }
}

fn sculpt_cloud(seed: u32) -> Mesh {
    let half = Vec3::new(3.2, 1.7, 1.3);
    let field = Field::sculpt(-half, half, 0.13, |p| {
        let balls = (0..6).map(|i| {
            let along = i as f32 / 5.0 * 2.0 - 1.0;
            let jitter = value_noise(Vec3::splat(i as f32 * 1.7 + 0.5), seed);
            let center = Vec3::new(along * 1.75, 0.2 * jitter, 0.15 * jitter);
            let radius = 0.95 - 0.45 * along * along + 0.2 * jitter;
            shapes::sphere(p, center, radius)
        });
        let body = balls.fold(10.0, |a, b| shapes::smooth_union(a, b, 0.25));
        // Clouds have a flat bottom.
        let body = shapes::smooth_intersection(body, -0.45 - p.y, 0.25);

        (body + 0.03 * value_noise(p * 2.0, seed), Paint::White)
    });

    ClayMesh::build(&field).to_mesh(Vec3::splat(seed as f32 * 4.1))
}
