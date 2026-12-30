//! # Stop motion
//!
//! The physics runs smoothly, but the camera only takes twelve pictures per
//! second. Everything visible is a [`Puppet`]: a separate entity that is
//! posed after an invisible physics body whenever a picture is taken.

use bevy::prelude::*;

/// Pictures per second. Twelve is what animators call "on twos".
pub const FRAMES_PER_SECOND: f32 = 12.0;

/// Sent when a new picture is taken, with the number of that picture.
#[derive(Clone, Copy, Debug, Message)]
pub struct FrameTick(pub u32);

/// The visible part of the physics body `0`. It disappears with the body.
#[derive(Component)]
pub struct Puppet(pub Entity);

/// Systems that pose what the next picture shows.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, SystemSet)]
pub struct PoseSystems;

pub struct StopMotionPlugin;

impl Plugin for StopMotionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<FrameTick>()
            .add_systems(PreUpdate, tick)
            .add_systems(
                PostUpdate,
                pose_puppets
                    .in_set(PoseSystems)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Run condition: a new picture is taken in this update.
pub fn on_frame(mut ticks: MessageReader<FrameTick>) -> bool {
    ticks.read().count() > 0
}

// Helper functions

fn tick(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut frame: Local<u32>,
    mut ticks: MessageWriter<FrameTick>,
) {
    let interval = 1.0 / FRAMES_PER_SECOND;
    *elapsed += time.delta_secs();
    if *elapsed < interval {
        return;
    }
    *elapsed %= interval;
    *frame += 1;
    ticks.write(FrameTick(*frame));
}

fn pose_puppets(
    mut commands: Commands,
    mut ticks: MessageReader<FrameTick>,
    bodies: Query<&Transform, Without<Puppet>>,
    mut puppets: Query<(Entity, &Puppet, &mut Transform, Ref<Puppet>)>,
) {
    let is_frame = ticks.read().count() > 0;
    for (entity, Puppet(body), mut transform, added) in &mut puppets {
        let Ok(pose) = bodies.get(*body) else {
            commands.entity(entity).despawn();
            continue;
        };
        if is_frame || added.is_added() {
            transform.translation = pose.translation;
            transform.rotation = pose.rotation;
        }
    }
}
