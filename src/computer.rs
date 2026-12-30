//! # Computer players
//!
//! A computer player tries out shots in its head, picks a good one and aims
//! with an unsteady hand that gets steadier with every turn.

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    AppState,
    physics::{BODY_RADIUS, GRAVITY, TIME_STEP},
    players::{Brain, Players},
    shell::Wind,
    tank::Tank,
    terrain::{HALF_WIDTH, Terrain},
    turn::{FireRequest, Turn},
    weapons::Weapon,
};

const TRIES: u32 = 140;
/// Aiming error of the first shot in a round, in degrees.
const FIRST_ERROR: f32 = 7.0;
/// How fast the barrel swings, in degrees per second.
const SWING: f32 = 55.0;

pub struct ComputerPlugin;

impl Plugin for ComputerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Plan>()
            .add_systems(OnEnter(AppState::Battle), |mut plan: ResMut<Plan>| {
                *plan = Plan::default();
            })
            .add_systems(
                Update,
                (think, aim).chain().run_if(in_state(AppState::Battle)),
            );
    }
}

/// The shot the current computer player has decided on.
#[derive(Resource, Default)]
struct Plan {
    shot: Option<Aim>,
    /// Seconds spent aiming.
    elapsed: f32,
    shots_fired: u32,
}

#[derive(Clone, Copy, Debug)]
struct Aim {
    angle: f32,
    power: f32,
}

// Helper functions

fn think(
    mut plan: ResMut<Plan>,
    mut players: ResMut<Players>,
    turn: Res<Turn>,
    wind: Res<Wind>,
    terrain: Res<Terrain>,
    tanks: Query<(&Tank, &Transform)>,
) {
    let is_computer = players
        .0
        .get(turn.player)
        .is_some_and(|player| player.brain == Brain::Computer);
    if plan.shot.is_some() || !is_computer || !turn.is_aiming(turn.player) {
        return;
    }
    let find = |player| tanks.iter().find(|(tank, _)| tank.player == player);
    let Some((tank, body)) = find(turn.player) else {
        return;
    };
    let target = tanks
        .iter()
        .filter(|(other, _)| other.player != turn.player)
        .min_by(|(_, a), (_, b)| {
            let distance = |pose: &Transform| pose.translation.distance(body.translation);
            distance(a).total_cmp(&distance(b))
        });
    let Some((_, target)) = target else {
        return;
    };

    let mut rng = rand::rng();
    let mut best = (
        f32::MAX,
        Aim {
            angle: 90.0,
            power: 60.0,
        },
    );
    for _ in 0..TRIES {
        let aim = Aim {
            angle: rng.random_range(12.0..168.0),
            power: rng.random_range(35.0..100.0),
        };
        let shot = Tank {
            angle: aim.angle,
            power: aim.power,
            ..tank.clone()
        };
        let landing = fly(shot.muzzle(body.translation), wind.0, &terrain);
        let miss = landing.distance(target.translation);
        let is_suicide = landing.distance(body.translation) < 3.0;
        let miss = if is_suicide { miss + 50.0 } else { miss };
        if miss < best.0 {
            best = (miss, aim);
        }
    }
    let (miss, aim) = best;
    let error = FIRST_ERROR / (1.0 + plan.shots_fired as f32 * 0.35);
    plan.shot = Some(Aim {
        angle: aim.angle + rng.random_range(-error..error),
        power: (aim.power + rng.random_range(-error..error) * 0.6).clamp(10.0, 100.0),
    });
    plan.elapsed = 0.0;

    let weapon = choose_weapon(miss, plan.shots_fired, &mut rng);
    let player = &mut players.0[turn.player];
    if player.can_fire(weapon) {
        player.weapon = weapon;
    }
}

/// Saves the good clay for shots that are likely to land.
fn choose_weapon(miss: f32, shots_fired: u32, rng: &mut impl RngExt) -> Weapon {
    if miss > 2.5 {
        return if rng.random_bool(0.5) {
            Weapon::Digger
        } else {
            Weapon::Pellet
        };
    }
    match rng.random_range(0..10) {
        // Nobody wants to be flattened before their first turn.
        0 if shots_fired > 2 => Weapon::Claboom,
        1..=3 => Weapon::Lump,
        4 | 5 => Weapon::Splitter,
        6 => Weapon::Roller,
        _ => Weapon::Pellet,
    }
}

/// Follows a shell until it touches the ground.
fn fly((mut position, mut velocity): (Vec3, Vec3), wind: f32, terrain: &Terrain) -> Vec3 {
    let step = TIME_STEP * 2.0;
    for _ in 0..400 {
        velocity += Vec3::new(wind, -GRAVITY, 0.0) * step;
        position += velocity * step;
        let is_outside = position.x.abs() > HALF_WIDTH + 1.0 || position.y < 0.0;
        if is_outside || terrain.distance(position) < BODY_RADIUS * 0.3 {
            break;
        }
    }

    position
}

/// Swings the barrel to the planned angle and fires when it gets there.
fn aim(
    time: Res<Time>,
    mut plan: ResMut<Plan>,
    turn: Res<Turn>,
    mut tanks: Query<&mut Tank>,
    mut requests: MessageWriter<FireRequest>,
) {
    let Some(shot) = plan.shot else {
        return;
    };
    let tank = tanks.iter_mut().find(|tank| tank.player == turn.player);
    let Some(mut tank) = tank.filter(|_| turn.is_aiming(turn.player)) else {
        plan.shot = None;
        return;
    };
    plan.elapsed += time.delta_secs();
    let step = SWING * time.delta_secs();
    tank.angle += (shot.angle - tank.angle).clamp(-step, step);
    tank.power += (shot.power - tank.power).clamp(-step, step);
    let is_ready = (tank.angle - shot.angle).abs() < 0.1 && (tank.power - shot.power).abs() < 0.1;
    if is_ready && plan.elapsed > 1.0 {
        requests.write(FireRequest);
        plan.shot = None;
        plan.shots_fired += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imagined_shell_drifts_with_the_wind() {
        let terrain = Terrain::new(crate::terrain::Theme::Meadow, 1);
        let start = (Vec3::new(0.0, 12.0, 0.0), Vec3::Y * 5.0);

        let left = fly(start, -4.0, &terrain);
        let right = fly(start, 4.0, &terrain);

        assert!(left.x < -1.0);
        assert!(right.x > 1.0);
    }
}
