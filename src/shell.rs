//! # Shells
//!
//! Flies shells through the wind and carries out what each weapon does until
//! it bursts.

use bevy::{light::NotShadowCaster, prelude::*};
use bevy_rapier3d::prelude::*;

use crate::{
    AppState,
    blast::Blast,
    clay::ClayMaterials,
    effects::Puff,
    lumps::Lumps,
    physics::{self, TIME_STEP},
    sculpt::Paint,
    stop_motion::Puppet,
    tank::Tank,
    terrain::{HALF_WIDTH, Terrain},
    weapons::{Behaviour, Weapon},
};

/// Seconds between the dots a shell leaves behind.
const TRAIL_INTERVAL: f32 = 0.07;
const ROLLING_TIME: f32 = 4.0;
const DIG_SPEED: f32 = 6.5;
const DIG_TIME: f32 = 0.75;

pub struct ShellPlugin;

impl Plugin for ShellPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wind>()
            .add_message::<Fired>()
            .add_systems(
                FixedUpdate,
                (land, fly, split, roll, dig, leave_trail)
                    .chain()
                    .before(PhysicsSet::SyncBackend)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

/// Sideways acceleration of everything in the air; negative blows left.
#[derive(Resource, Default, Clone, Copy)]
pub struct Wind(pub f32);

/// Sent when the tank `0` fires.
#[derive(Message, Clone, Copy)]
pub struct Fired(pub Entity);

#[derive(Component)]
pub struct Shell {
    weapon: Weapon,
    behaviour: Behaviour,
    owner: usize,
    /// Seconds since it was fired, or since it started to roll or dig.
    age: f32,
    phase: Phase,
}

/// A dot in the air that shows where the last shot of a player went.
#[derive(Component)]
pub struct TrailDot(pub usize);

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Flying,
    Rolling,
    Digging(Vec3),
}

/// Everything needed to put a shell in the air.
pub struct ShellSpawner<'a> {
    pub lumps: &'a Lumps,
    pub materials: &'a ClayMaterials,
}

impl ShellSpawner<'_> {
    pub fn spawn(
        &self,
        commands: &mut Commands,
        weapon: Weapon,
        behaviour: Behaviour,
        owner: usize,
        (position, velocity): (Vec3, Vec3),
    ) {
        let radius = weapon.shell_radius();
        let pose = Transform::from_translation(position);
        let body = commands
            .spawn((
                Shell {
                    weapon,
                    behaviour,
                    owner,
                    age: 0.0,
                    phase: Phase::Flying,
                },
                DespawnOnExit(AppState::Battle),
                RigidBody::Dynamic,
                Collider::ball(radius),
                Ccd::enabled(),
                Friction::new(0.9),
                Restitution::new(0.0),
                ActiveEvents::COLLISION_EVENTS,
                LockedAxes::TRANSLATION_LOCKED_Z,
                Velocity {
                    linear: velocity,
                    angular: Vec3::new(3.0, 1.0, -velocity.x * 0.4),
                },
                physics::shell_groups(),
                pose,
            ))
            .id();
        commands.spawn((
            Puppet(body),
            Mesh3d(self.lumps.mesh(weapon.paint(), 0)),
            MeshMaterial3d(self.materials.piece.clone()),
            pose.with_scale(Vec3::splat(radius)),
        ));
    }
}

/// The parts of a shell that falls apart into `count` pieces.
pub fn fan(count: u32, position: Vec3, velocity: Vec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let middle = (count as f32 - 1.0) * 0.5;

    (0..count).map(move |i| {
        let side = Vec3::X * (i as f32 - middle);
        (position + side * 0.55, velocity + side * 1.3)
    })
}

// Helper functions

fn fly(wind: Res<Wind>, mut shells: Query<(&mut Shell, &mut Velocity)>) {
    for (mut shell, mut velocity) in &mut shells {
        shell.age += TIME_STEP;
        if shell.phase == Phase::Flying {
            velocity.linear.x += wind.0 * TIME_STEP;
        }
    }
}

/// Reacts to the first thing a shell touches.
fn land(
    mut commands: Commands,
    mut collisions: MessageReader<CollisionEvent>,
    mut blasts: MessageWriter<Blast>,
    tanks: Query<(), With<Tank>>,
    mut shells: Query<(&mut Shell, &Transform, &Velocity)>,
) {
    for collision in collisions.read() {
        let CollisionEvent::Started(a, b, _) = *collision else {
            continue;
        };
        for (entity, other) in [(a, b), (b, a)] {
            let Ok((mut shell, pose, velocity)) = shells.get_mut(entity) else {
                continue;
            };
            let hit_tank = tanks.contains(other);
            match shell.behaviour {
                Behaviour::Roll if !hit_tank => {
                    if shell.phase == Phase::Flying {
                        shell.phase = Phase::Rolling;
                        shell.age = 0.0;
                    }
                }
                Behaviour::Dig if !hit_tank => {
                    let is_above_table = pose.translation.y > 0.9;
                    if shell.phase == Phase::Flying && is_above_table {
                        let direction = velocity.linear.normalize_or(Vec3::NEG_Y);
                        shell.phase = Phase::Digging(direction);
                        shell.age = 0.0;
                        commands.entity(entity).insert(RigidBodyDisabled);
                    }
                }
                _ => burst(&mut commands, &mut blasts, entity, &shell, pose),
            }
        }
    }
}

fn split(
    mut commands: Commands,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    shells: Query<(Entity, &Shell, &Transform, &Velocity)>,
) {
    let spawner = ShellSpawner {
        lumps: &lumps,
        materials: &materials,
    };
    for (entity, shell, pose, velocity) in &shells {
        let Behaviour::Split(count) = shell.behaviour else {
            continue;
        };
        if velocity.linear.y > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        for part in fan(count, pose.translation, velocity.linear) {
            spawner.spawn(
                &mut commands,
                shell.weapon,
                Behaviour::Burst,
                shell.owner,
                part,
            );
        }
    }
}

fn roll(
    mut commands: Commands,
    mut blasts: MessageWriter<Blast>,
    shells: Query<(Entity, &Shell, &Transform, &Velocity)>,
) {
    for (entity, shell, pose, velocity) in &shells {
        if shell.phase != Phase::Rolling {
            continue;
        }
        let has_stopped = shell.age > 0.5 && velocity.linear.length() < 0.35;
        if has_stopped || shell.age > ROLLING_TIME {
            burst(&mut commands, &mut blasts, entity, shell, pose);
        }
    }
}

fn dig(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    mut blasts: MessageWriter<Blast>,
    mut shells: Query<(Entity, &Shell, &mut Transform)>,
) {
    for (entity, shell, mut pose) in &mut shells {
        let Phase::Digging(direction) = shell.phase else {
            continue;
        };
        let before = pose.translation;
        pose.translation += direction * DIG_SPEED * TIME_STEP;
        pose.rotate_z(0.5);
        // One scoop per radius of travel keeps the tunnel smooth and cheap.
        let step = |age: f32| (age * DIG_SPEED / 0.45) as u32;
        if step(shell.age) != step(shell.age - TIME_STEP) {
            terrain.scoop(before, 0.62);
        }
        if shell.age > DIG_TIME || pose.translation.y < 1.0 {
            burst(&mut commands, &mut blasts, entity, shell, &pose);
        }
    }
}

fn leave_trail(
    mut commands: Commands,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    shells: Query<(Entity, &Shell, &Transform)>,
) {
    for (entity, shell, pose) in &shells {
        let position = pose.translation;
        if position.x.abs() > HALF_WIDTH * 2.2 || position.y < -2.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let dot = |age: f32| (age / TRAIL_INTERVAL) as u32;
        let is_due = dot(shell.age) != dot(shell.age - TIME_STEP);
        if shell.phase != Phase::Flying || !is_due {
            continue;
        }
        commands.spawn((
            TrailDot(shell.owner),
            DespawnOnExit(AppState::Battle),
            Puff::staying(0.11),
            // A trail is a drawing in the air, not something on the set.
            NotShadowCaster,
            Mesh3d(lumps.mesh(Paint::White, 1)),
            MeshMaterial3d(materials.piece.clone()),
            pose.with_scale(Vec3::ZERO),
        ));
    }
}

fn burst(
    commands: &mut Commands,
    blasts: &mut MessageWriter<Blast>,
    entity: Entity,
    shell: &Shell,
    pose: &Transform,
) {
    // A shell can touch two things in one step but must only burst once.
    commands.entity(entity).try_despawn();
    blasts.write(Blast {
        source: Some(entity),
        owner: shell.owner,
        position: pose.translation,
        radius: shell.weapon.blast_radius(),
        damage: shell.weapon.damage(),
        paint: shell.weapon.paint(),
        is_heap: shell.behaviour == Behaviour::Heap,
    });
}
