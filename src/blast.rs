//! # Blasts
//!
//! What an explosion does to the clay and to the tanks near it.

use bevy::{platform::collections::HashSet, prelude::*};
use bevy_rapier3d::prelude::*;

use crate::{
    AppState, clay::ClayMaterials, effects::EffectSpawner, lumps::Lumps, physics::BODY_RADIUS,
    players::Players, sculpt::Paint, tank::Tank, terrain::Terrain,
};

/// Falling faster than this hurts.
const SAFE_LANDING: f32 = 5.5;
const FALL_DAMAGE: f32 = 4.0;

pub struct BlastPlugin;

impl Plugin for BlastPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Blast>()
            .add_message::<Hurt>()
            .add_systems(
                FixedUpdate,
                (burst, hurt_by_fall, hurt, break_down)
                    .chain()
                    .after(PhysicsSet::Writeback)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

/// Something goes off at `position`.
#[derive(Message, Clone, Debug)]
pub struct Blast {
    /// The shell that burst. A shell that reports twice still bursts once.
    pub source: Option<Entity>,
    /// The player who gets the credit.
    pub owner: usize,
    pub position: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub paint: Paint,
    /// Adds a heap of clay instead of making a hole.
    pub is_heap: bool,
}

/// Damage to the tank `tank`, caused by a player or by a fall.
#[derive(Message, Clone, Copy, Debug)]
pub struct Hurt {
    pub tank: Entity,
    pub by: Option<usize>,
    pub damage: f32,
}

/// Share of the full damage at a distance from the centre of a blast.
pub fn falloff(distance: f32, radius: f32) -> f32 {
    let from_hull = (distance - BODY_RADIUS).max(0.0);

    (1.0 - from_hull / radius).clamp(0.0, 1.0).sqrt()
}

// Helper functions

fn burst(
    mut commands: Commands,
    mut blasts: MessageReader<Blast>,
    mut hurts: MessageWriter<Hurt>,
    mut terrain: ResMut<Terrain>,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    mut tanks: Query<(Entity, &mut Transform, &mut Velocity), With<Tank>>,
) {
    let effects = EffectSpawner {
        lumps: &lumps,
        materials: &materials,
    };
    let mut done = HashSet::new();
    for blast in blasts.read() {
        let is_repeat = blast.source.is_some_and(|source| !done.insert(source));
        if is_repeat {
            continue;
        }
        if blast.is_heap {
            terrain.press(blast.position, blast.radius, blast.paint);
            effects.crumbs(
                &mut commands,
                blast.position,
                blast.radius,
                &[blast.paint; 6],
            );
            dig_out(&terrain, &mut tanks);
            continue;
        }
        let paints = crumb_paints(&terrain, blast);
        effects.fireball(&mut commands, blast.position, blast.radius);
        effects.crumbs(&mut commands, blast.position, blast.radius, &paints);
        terrain.scoop(blast.position, blast.radius);
        for (tank, pose, mut velocity) in &mut tanks {
            let away = pose.translation - blast.position;
            let share = falloff(away.length(), blast.radius);
            if share <= 0.0 {
                continue;
            }
            let push = away.with_z(0.0).normalize_or(Vec3::Y) + Vec3::Y * 0.6;
            velocity.linear += push * share * (1.0 + blast.radius);
            hurts.write(Hurt {
                tank,
                by: Some(blast.owner),
                damage: blast.damage * share,
            });
        }
    }
}

/// Clay from around the hole, or from the shell when there is none.
fn crumb_paints(terrain: &Terrain, blast: &Blast) -> Vec<Paint> {
    let count = 6 + (blast.radius * 5.0) as usize;
    (0..count)
        .map(|i| {
            let angle = i as f32 * 2.4;
            let reach = blast.radius * (0.3 + 0.6 * (i as f32 * 0.37).fract());
            let offset = Vec3::new(angle.cos(), -angle.sin().abs(), 0.0) * reach;
            let sample = blast.position + offset;
            if terrain.distance(sample) < 0.0 {
                terrain.paint(sample)
            } else {
                blast.paint
            }
        })
        .collect()
}

/// Lifts tanks that got covered to the top of the heap.
fn dig_out(
    terrain: &Terrain,
    tanks: &mut Query<(Entity, &mut Transform, &mut Velocity), With<Tank>>,
) {
    for (_, mut pose, _) in tanks {
        let lowest = terrain.height(pose.translation.x) + BODY_RADIUS;
        if terrain.distance(pose.translation) < BODY_RADIUS * 0.6 {
            pose.translation.y = pose.translation.y.max(lowest);
        }
    }
}

fn hurt_by_fall(
    mut hurts: MessageWriter<Hurt>,
    tanks: Query<(Entity, &Velocity), With<Tank>>,
    mut speeds: Local<Vec<(Entity, f32)>>,
) {
    for (tank, velocity) in &tanks {
        let before = speeds
            .iter()
            .find(|(entity, _)| *entity == tank)
            .map_or(0.0, |(_, speed)| *speed);
        let has_landed = before < -SAFE_LANDING && velocity.linear.y > before * 0.5;
        if has_landed {
            hurts.write(Hurt {
                tank,
                by: None,
                damage: (-before - SAFE_LANDING) * FALL_DAMAGE,
            });
        }
    }
    *speeds = tanks
        .iter()
        .map(|(tank, velocity)| (tank, velocity.linear.y))
        .collect();
}

fn hurt(mut hurts: MessageReader<Hurt>, mut tanks: Query<&mut Tank>, mut players: ResMut<Players>) {
    for hurt in hurts.read() {
        let Ok(mut tank) = tanks.get_mut(hurt.tank) else {
            continue;
        };
        let damage = hurt.damage.min(tank.health);
        tank.health -= damage;
        let Some(by) = hurt.by.filter(|by| *by != tank.player) else {
            continue;
        };
        if let Some(player) = players.0.get_mut(by) {
            player.score += damage.round() as u32;
        }
    }
}

/// A tank without health bursts into pieces of its own clay.
fn break_down(
    mut commands: Commands,
    mut blasts: MessageWriter<Blast>,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    players: Res<Players>,
    tanks: Query<(Entity, &Tank, &Transform)>,
) {
    let effects = EffectSpawner {
        lumps: &lumps,
        materials: &materials,
    };
    for (entity, tank, pose) in &tanks {
        if tank.health > 0.5 {
            continue;
        }
        commands.entity(entity).despawn();
        let paint = players
            .0
            .get(tank.player)
            .map_or(Paint::Smoke, |player| player.paint);
        let mut paints = vec![paint; 14];
        paints.extend([Paint::Black, Paint::Black, Paint::White, Paint::White]);
        effects.crumbs(&mut commands, pose.translation, 1.3, &paints);
        blasts.write(Blast {
            source: None,
            owner: tank.player,
            position: pose.translation,
            radius: 1.5,
            damage: 18.0,
            paint,
            is_heap: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_is_full_on_the_hull_and_gone_at_the_edge() {
        assert!((falloff(0.0, 2.0) - 1.0).abs() < 1e-6);
        assert!(falloff(BODY_RADIUS + 1.0, 2.0) < 1.0);
        assert!(falloff(BODY_RADIUS + 2.0, 2.0) < 1e-6);
    }
}
