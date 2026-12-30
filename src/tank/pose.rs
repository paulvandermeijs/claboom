//! # Tank poses
//!
//! Poses the characters for every picture: they lean with the ground, watch
//! the shell, squash when they fire and droop when they are hurt.

use bevy::prelude::*;

use super::{SCALE, Tank, model::Character};
use crate::{
    AppState,
    physics::BODY_RADIUS,
    shell::{Fired, Shell},
    stop_motion::{PoseSystems, on_frame},
    terrain::Terrain,
    turn::Turn,
};

pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (recoil, pose_characters.run_if(on_frame), look)
            .chain()
            .in_set(PoseSystems)
            .before(TransformSystems::Propagate)
            .run_if(in_state(AppState::Battle)),
    );
}

// Helper functions

fn recoil(mut shots: MessageReader<Fired>, mut characters: Query<&mut Character>) {
    for shot in shots.read() {
        for mut character in &mut characters {
            if character.body == shot.0 {
                character.stretch = 0.62;
            }
        }
    }
}

fn pose_characters(
    mut commands: Commands,
    terrain: Res<Terrain>,
    turn: Res<Turn>,
    mut frame: Local<u32>,
    tanks: Query<(&Tank, &Transform), Without<Character>>,
    mut characters: Query<(Entity, &mut Character, &mut Transform)>,
    mut barrels: Query<&mut Transform, (Without<Character>, Without<Tank>)>,
) {
    *frame += 1;
    for (entity, mut character, mut transform) in &mut characters {
        let Ok((tank, body)) = tanks.get(character.body) else {
            commands.entity(entity).despawn();
            continue;
        };
        // Overshoots a little on the way back, like something soft.
        character.stretch = 1.0 + (1.0 - character.stretch) * -0.35;
        let is_waiting = turn.is_aiming(tank.player);
        let breath = if is_waiting {
            0.035 * (*frame as f32 * 0.9).sin()
        } else {
            0.0
        };
        let height = character.stretch + breath - (100.0 - tank.health) * 0.0014;
        let width = height.max(0.3).sqrt().recip();
        let lean = lean(&terrain, body.translation);
        let sink = lean * Vec3::Y * BODY_RADIUS * (height - 1.0);
        transform.translation = body.translation + sink;
        transform.rotation = lean;
        transform.scale = Vec3::new(width, height, width) * SCALE;
        if let Ok(mut barrel) = barrels.get_mut(character.barrel) {
            let aim = Quat::from_rotation_z(tank.angle.to_radians());
            barrel.rotation = lean.inverse() * aim;
        }
    }
}

/// How the ground under a tank tilts it. In the air it stays level.
fn lean(terrain: &Terrain, body: Vec3) -> Quat {
    if terrain.distance(body) > BODY_RADIUS + 0.4 {
        return Quat::IDENTITY;
    }
    let normal = terrain.normal(body - Vec3::Y * BODY_RADIUS);
    let normal = Vec3::new(normal.x.clamp(-0.6, 0.6), normal.y.max(0.4), 0.0);

    Quat::from_rotation_arc(Vec3::Y, normal.normalize())
}

/// Eyes follow the shell; without one, they follow the barrel.
fn look(
    shells: Query<&Transform, With<Shell>>,
    tanks: Query<&Tank>,
    characters: Query<(&Character, &GlobalTransform)>,
    mut pupils: Query<&mut Transform, Without<Shell>>,
) {
    let target = shells.iter().next().map(|shell| shell.translation);
    for (character, pose) in &characters {
        let Ok(tank) = tanks.get(character.body) else {
            continue;
        };
        let direction = target.map_or(tank.direction(), |target| {
            (target - pose.translation()).normalize_or_zero()
        });
        let gaze = Vec3::new(direction.x * 0.75, direction.y * 0.6, 1.0).normalize() * 0.165;
        for pupil in character.pupils {
            if let Ok(mut transform) = pupils.get_mut(pupil) {
                transform.translation = gaze;
            }
        }
    }
}
