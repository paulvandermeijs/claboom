//! # Clumps
//!
//! Clay that was cut loose. It falls as a rigid body and is pressed back
//! into the landscape where it comes to rest.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use super::{FLOOR, Terrain};
use crate::{
    clay::ClayMaterials,
    physics,
    sculpt::{ClayMesh, Field, islands, shapes},
    stop_motion::Puppet,
};

/// Seconds a clump may take to come to rest.
const LONGEST_FALL: f32 = 5.0;

/// A falling piece of the landscape.
#[derive(Component)]
pub struct Clump {
    field: Field,
    age: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (break_loose, settle)
            .chain()
            .run_if(resource_exists::<Terrain>)
            .before(super::rebuild_slices),
    );
}

// Helper functions

fn break_loose(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
) {
    if !terrain.may_have_loose_pieces {
        return;
    }
    terrain.may_have_loose_pieces = false;
    for (center, field) in islands::take_loose_pieces(&mut terrain.field, FLOOR * 0.5) {
        let reach = field.dims().x as f32 * field.cell;
        terrain.mark(center.x - reach, center.x + reach);
        let clay = ClayMesh::build(&field);
        let Some(collider) = Collider::convex_hull(&clay.positions) else {
            continue;
        };
        let pose = Transform::from_translation(center);
        let body = commands
            .spawn((
                Clump { field, age: 0.0 },
                RigidBody::Dynamic,
                collider,
                physics::ground_groups(),
                Friction::new(1.0),
                LockedAxes::TRANSLATION_LOCKED_Z
                    | LockedAxes::ROTATION_LOCKED_X
                    | LockedAxes::ROTATION_LOCKED_Y,
                Velocity::default(),
                pose,
            ))
            .id();
        commands.spawn((
            Puppet(body),
            Mesh3d(meshes.add(clay.to_mesh(center))),
            MeshMaterial3d(materials.ground.clone()),
            pose,
        ));
    }
}

fn settle(
    mut commands: Commands,
    time: Res<Time>,
    mut terrain: ResMut<Terrain>,
    mut clumps: Query<(Entity, &mut Clump, &Velocity, &Transform)>,
) {
    for (entity, mut clump, velocity, pose) in &mut clumps {
        clump.age += time.delta_secs();
        let is_resting = velocity.linear.length() < 0.25 && velocity.angular.length() < 0.4;
        if clump.age < 0.4 || (!is_resting && clump.age < LONGEST_FALL) {
            continue;
        }
        press_back(&mut terrain, &clump.field, pose);
        commands.entity(entity).despawn();
    }
}

/// Melts a resting clump into the landscape, whatever way it has turned.
fn press_back(terrain: &mut Terrain, piece: &Field, pose: &Transform) {
    let size = piece.dims().as_vec3() * piece.cell;
    let reach = size.length() * 0.5 + piece.cell;
    let world_to_piece = pose.compute_affine().inverse();
    terrain
        .field
        .edit(pose.translation, reach, |p, distance, paint| {
            let local = world_to_piece.transform_point3(p);
            let clump = piece.sample(local);
            if clump >= distance {
                return (distance, paint);
            }
            let color = piece.paint_at(piece.coord_at(local + Vec3::splat(piece.cell * 0.5)));

            (shapes::smooth_union(distance, clump, 0.2), color)
        });
    terrain.may_have_loose_pieces = true;
    terrain.mark(pose.translation.x - reach, pose.translation.x + reach);
}
