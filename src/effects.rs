//! # Effects
//!
//! Explosions the way an animator makes them: balls of clay that are swapped
//! for bigger and then smaller ones, and crumbs that fly off.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rand::RngExt;

use crate::{
    AppState,
    clay::ClayMaterials,
    lumps::Lumps,
    physics,
    sculpt::Paint,
    stop_motion::{Puppet, on_frame},
};

const CRUMB_LIFETIME: f32 = 3.2;

/// A ball of clay that grows, moves and shrinks again, picture by picture.
#[derive(Component, Clone, Debug)]
pub struct Puff {
    size: f32,
    /// Pictures to wait before it appears.
    delay: i32,
    /// Pictures it lasts; `None` stays until something removes it.
    frames: Option<i32>,
    /// Movement per picture.
    drift: Vec3,
    frame: i32,
}

impl Puff {
    /// A ball that grows to `size` and stays.
    pub fn staying(size: f32) -> Self {
        Self {
            size,
            delay: 0,
            frames: None,
            drift: Vec3::ZERO,
            frame: 0,
        }
    }

    fn scale(&self) -> f32 {
        let frame = self.frame - self.delay;
        if frame < 0 {
            return 0.0;
        }
        let growth = f32::midpoint(frame as f32, 1.0);
        let shrink = self
            .frames
            .map_or(1.0, |frames| (frames - frame) as f32 / frames as f32 * 1.6);

        self.size * growth.min(1.0) * shrink.clamp(0.0, 1.0)
    }

    fn is_over(&self) -> bool {
        self.frames
            .is_some_and(|frames| self.frame - self.delay >= frames)
    }
}

/// A crumb of clay that disappears after a while.
#[derive(Component)]
struct Crumb {
    age: f32,
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, crate::lumps::create_lumps)
            .add_systems(Update, (swap_puffs.run_if(on_frame), sweep_crumbs));
    }
}

/// Spawns the clay that an explosion is made of.
pub struct EffectSpawner<'a> {
    pub lumps: &'a Lumps,
    pub materials: &'a ClayMaterials,
}

impl EffectSpawner<'_> {
    /// A fireball that fills a hole of `radius`, followed by smoke.
    pub fn fireball(&self, commands: &mut Commands, center: Vec3, radius: f32) {
        const FIRE: [Paint; 4] = [Paint::Yellow, Paint::Orange, Paint::Red, Paint::White];
        let mut rng = rand::rng();
        let count = (9.0 + radius * 5.0) as u32;
        for i in 0..count {
            let direction = random_direction(&mut rng);
            let reach = rng.random_range(0.15..0.85) * radius;
            let puff = Puff {
                size: radius * rng.random_range(0.2..0.42),
                delay: rng.random_range(0..3),
                frames: Some(rng.random_range(5..9)),
                drift: direction * radius * 0.05,
                frame: 0,
            };
            let paint = FIRE[i as usize % FIRE.len()];
            self.puff(commands, center + direction * reach, paint, i, puff);
        }
        for i in 0..count / 2 {
            let direction = random_direction(&mut rng);
            let puff = Puff {
                size: radius * rng.random_range(0.16..0.32),
                delay: rng.random_range(3..7),
                frames: Some(rng.random_range(9..15)),
                drift: Vec3::new(direction.x * 0.05, 0.16, 0.0),
                frame: 0,
            };
            let position = center + direction * radius * 0.6;
            self.puff(commands, position, Paint::Smoke, i + 1, puff);
        }
    }

    /// Crumbs that fly out of `center`.
    pub fn crumbs(&self, commands: &mut Commands, center: Vec3, radius: f32, paints: &[Paint]) {
        let mut rng = rand::rng();
        for (i, paint) in paints.iter().enumerate() {
            let direction = random_direction(&mut rng);
            let direction = direction.with_y(direction.y.abs() + 0.5).normalize();
            let size = rng.random_range(0.08..0.22) * radius.sqrt();
            let speed = rng.random_range(3.0..7.5) * radius.sqrt();
            let position = center + direction * radius * 0.7;
            let pose = Transform::from_translation(position);
            let body = commands
                .spawn((
                    Crumb { age: 0.0 },
                    DespawnOnExit(AppState::Battle),
                    RigidBody::Dynamic,
                    Collider::ball(size * 0.9),
                    Friction::new(1.0),
                    Damping {
                        linear_damping: 0.1,
                        angular_damping: 1.5,
                    },
                    Velocity {
                        linear: direction * speed,
                        angular: random_direction(&mut rng) * 9.0,
                    },
                    physics::crumb_groups(),
                    pose,
                ))
                .id();
            commands.spawn((
                Puppet(body),
                Mesh3d(self.lumps.mesh(*paint, i as u32 + 1)),
                MeshMaterial3d(self.materials.piece.clone()),
                pose.with_scale(Vec3::new(size, size * 0.8, size * 1.1)),
            ));
        }
    }

    fn puff(&self, commands: &mut Commands, position: Vec3, paint: Paint, shape: u32, puff: Puff) {
        commands.spawn((
            puff,
            DespawnOnExit(AppState::Battle),
            Mesh3d(self.lumps.mesh(paint, shape)),
            MeshMaterial3d(self.materials.piece.clone()),
            Transform::from_translation(position).with_scale(Vec3::ZERO),
        ));
    }
}

// Helper functions

fn random_direction(rng: &mut impl RngExt) -> Vec3 {
    let mut axis = || rng.random_range(-1.0..1.0_f32);

    Vec3::new(axis(), axis(), axis()).normalize_or(Vec3::Y)
}

fn swap_puffs(mut commands: Commands, mut puffs: Query<(Entity, &mut Puff, &mut Transform)>) {
    for (entity, mut puff, mut pose) in &mut puffs {
        if puff.is_over() {
            commands.entity(entity).despawn();
            continue;
        }
        let is_settled = puff.frames.is_none() && puff.frame > 3;
        if is_settled {
            continue;
        }
        pose.scale = Vec3::splat(puff.scale().max(0.001));
        pose.translation += puff.drift;
        pose.rotate_z(0.35);
        puff.frame += 1;
    }
}

fn sweep_crumbs(
    mut commands: Commands,
    time: Res<Time>,
    mut crumbs: Query<(Entity, &mut Crumb)>,
    mut puppets: Query<(&Puppet, &mut Transform), Without<Crumb>>,
) {
    for (entity, mut crumb) in &mut crumbs {
        crumb.age += time.delta_secs();
        if crumb.age > CRUMB_LIFETIME {
            commands.entity(entity).despawn();
        }
    }
    for (puppet, mut pose) in &mut puppets {
        let Ok((_, crumb)) = crumbs.get(puppet.0) else {
            continue;
        };
        if crumb.age > CRUMB_LIFETIME - 0.4 {
            pose.scale *= 0.93;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puff_grows_then_shrinks_then_ends() {
        let mut puff = Puff {
            size: 1.0,
            delay: 1,
            frames: Some(6),
            drift: Vec3::ZERO,
            frame: 0,
        };
        let mut sizes = Vec::new();
        while !puff.is_over() {
            sizes.push(puff.scale());
            puff.frame += 1;
        }

        assert!(sizes[0].abs() < f32::EPSILON);
        assert!(sizes[1] < sizes[2]);
        assert!(sizes[6] < sizes[3]);
    }

    #[test]
    fn staying_puff_never_ends() {
        let puff = Puff {
            frame: 1000,
            ..Puff::staying(0.5)
        };

        assert!(!puff.is_over());
        assert!((puff.scale() - 0.5).abs() < f32::EPSILON);
    }
}
