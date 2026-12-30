//! # Turns
//!
//! Sets up a round and hands the turn from tank to tank until one is left.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rand::{RngExt, seq::SliceRandom};

use crate::{
    AppState,
    ballistics::Range,
    blast::Blast,
    camera::{self, Director},
    clay::ClayMaterials,
    lumps::Lumps,
    players::Players,
    shell::{Fired, Shell, ShellSpawner, TrailDot, Wind},
    tank::{self, Tank, TankModels},
    terrain::{Clump, HALF_WIDTH, Terrain, Theme},
};

const STRONGEST_WIND: f32 = 4.0;
/// Seconds of calm before the next turn, or before the scores.
const PAUSE: f32 = 0.9;
/// A shot that keeps things moving longer than this no longer holds up play.
const LONGEST_SHOT: f32 = 15.0;

pub struct TurnPlugin;

impl Plugin for TurnPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Turn>()
            .init_resource::<Round>()
            .init_resource::<Players>()
            .add_message::<FireRequest>()
            .add_systems(OnEnter(AppState::Battle), start_round)
            .add_systems(
                FixedUpdate,
                (take_request, fire, wait_for_calm)
                    .chain()
                    .after(PhysicsSet::Writeback)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

/// Asks the current player's tank to fire.
#[derive(Message)]
pub struct FireRequest;

/// Counts the rounds of a game and remembers who won the last one.
#[derive(Resource, Default)]
pub struct Round {
    pub number: u32,
    pub winner: Option<usize>,
}

#[derive(Resource, Default)]
pub struct Turn {
    pub player: usize,
    phase: Phase,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// The current player is aiming.
    #[default]
    Aim,
    /// The barrel is set. Holds the seconds until it fires.
    Ready(f32),
    /// A shot is on its way. Holds the seconds of the shot and of calm.
    Shot { elapsed: f32, calm: f32 },
}

impl Turn {
    /// Whether `player` is choosing a shot right now.
    pub fn is_aiming(&self, player: usize) -> bool {
        self.phase == Phase::Aim && self.player == player
    }

    pub fn is_shot(&self) -> bool {
        self.phase != Phase::Aim
    }
}

// Helper functions

pub fn start_round(
    mut commands: Commands,
    mut players: ResMut<Players>,
    mut round: ResMut<Round>,
    mut turn: ResMut<Turn>,
    mut wind: ResMut<Wind>,
    terrain: Option<Res<Terrain>>,
    models: Res<TankModels>,
    materials: Res<ClayMaterials>,
) {
    let mut rng = rand::rng();
    round.number += 1;
    players.restock();
    let is_first = round.number == 1;
    let theme = match terrain {
        // The first round is played on the landscape behind the menu.
        Some(terrain) if is_first => terrain.theme,
        Some(terrain) => terrain.theme.next(),
        None => Theme::default(),
    };
    let landscape = Terrain::new(theme, rng.random_range(0..100_000));
    let places = places(players.0.len(), &mut rng);
    for (player, x) in places.into_iter().enumerate() {
        let ground = Vec3::new(x, landscape.height(x), 0.0);
        let paint = players.0[player].paint;
        let tank = Tank::new(player, x);
        tank::spawn_tank(&mut commands, &models, &materials, tank, paint, ground);
    }
    commands.insert_resource(landscape);
    wind.0 = rng.random_range(-STRONGEST_WIND..STRONGEST_WIND);
    // Everyone gets to start a round in turn.
    turn.player = (round.number as usize - 1) % players.0.len().max(1);
    turn.phase = Phase::Aim;
}

/// Spreads tanks over the landscape in a random order.
fn places(count: usize, rng: &mut impl RngExt) -> Vec<f32> {
    let width = (HALF_WIDTH - 2.5) * 2.0;
    let room = width / count as f32;
    let mut places: Vec<f32> = (0..count)
        .map(|i| {
            let shift = rng.random_range(-0.25..0.25);
            (i as f32 + 0.5 + shift) * room - width * 0.5
        })
        .collect();
    places.shuffle(rng);

    places
}

/// Fires at once, unless the camera wants to see this one from up close.
fn take_request(
    mut requests: MessageReader<FireRequest>,
    mut turn: ResMut<Turn>,
    mut director: ResMut<Director>,
    players: Res<Players>,
    wind: Res<Wind>,
    terrain: Res<Terrain>,
    tanks: Query<(Entity, &Tank, &Transform)>,
) {
    if requests.read().count() == 0 || turn.is_shot() {
        return;
    }
    let current = tanks.iter().find(|(_, tank, _)| tank.player == turn.player);
    let Some((shooter, tank, pose)) = current else {
        return;
    };
    let others = tanks.iter().filter(|(entity, ..)| *entity != shooter);
    let range = Range {
        wind: wind.0,
        terrain: &terrain,
        tanks: others
            .map(|(entity, _, pose)| (entity, pose.translation))
            .collect(),
    };
    let weapon = players.0[turn.player].weapon;
    let hit = range.direct_hit(weapon, tank.muzzle(pose.translation));
    turn.phase = Phase::Ready(0.0);
    let target = hit.and_then(|hit| Some((hit, tanks.get(hit.tank).ok()?)));
    if let Some((hit, (_, _, target))) = target {
        let places = (pose.translation, target.translation);
        director.cue(&terrain, hit, places);
        turn.phase = Phase::Ready(camera::CUE);
    }
}

fn fire(
    time: Res<Time>,
    mut commands: Commands,
    mut shots: MessageWriter<Fired>,
    mut players: ResMut<Players>,
    mut turn: ResMut<Turn>,
    lumps: Res<Lumps>,
    materials: Res<ClayMaterials>,
    tanks: Query<(Entity, &Tank, &Transform)>,
    dots: Query<(Entity, &TrailDot)>,
) {
    let Phase::Ready(wait) = turn.phase else {
        return;
    };
    if wait > 0.0 {
        turn.phase = Phase::Ready(wait - time.delta_secs());
        return;
    }
    let current = tanks.iter().find(|(_, tank, _)| tank.player == turn.player);
    let Some((entity, tank, pose)) = current else {
        return;
    };
    for (dot, _) in dots.iter().filter(|(_, dot)| dot.0 == turn.player) {
        commands.entity(dot).despawn();
    }
    let weapon = players.0[turn.player].use_weapon();
    let spawner = ShellSpawner {
        lumps: &lumps,
        materials: &materials,
    };
    let muzzle = tank.muzzle(pose.translation);
    let behaviour = weapon.behaviour();
    spawner.spawn(&mut commands, weapon, behaviour, turn.player, muzzle);
    shots.write(Fired(entity));
    turn.phase = Phase::Shot {
        elapsed: 0.0,
        calm: 0.0,
    };
}

/// Passes the turn on once everything has come to rest.
fn wait_for_calm(
    time: Res<Time>,
    mut turn: ResMut<Turn>,
    mut round: ResMut<Round>,
    mut wind: ResMut<Wind>,
    mut blasts: MessageReader<Blast>,
    mut next_state: ResMut<NextState<AppState>>,
    director: Res<Director>,
    moving: Query<(), Or<(With<Shell>, With<Clump>)>>,
    tanks: Query<(&Tank, &Velocity)>,
) {
    let has_blast = blasts.read().count() > 0;
    let Phase::Shot { elapsed, calm } = turn.phase else {
        return;
    };
    let is_moving = has_blast
        || director.is_busy()
        || !moving.is_empty()
        || tanks.iter().any(|(_, body)| body.linear.length() > 0.3);
    let elapsed = elapsed + time.delta_secs();
    let is_calm = !is_moving || elapsed > LONGEST_SHOT;
    let calm = if is_calm {
        calm + time.delta_secs()
    } else {
        0.0
    };
    turn.phase = Phase::Shot { elapsed, calm };
    if calm < PAUSE {
        return;
    }

    let alive: Vec<usize> = tanks.iter().map(|(tank, _)| tank.player).collect();
    if alive.len() <= 1 {
        round.winner = alive.first().copied();
        next_state.set(AppState::Scores);
        return;
    }
    turn.player = next_player(turn.player, &alive);
    turn.phase = Phase::Aim;
    let change = rand::rng().random_range(-1.2..1.2);
    wind.0 = (wind.0 + change).clamp(-STRONGEST_WIND, STRONGEST_WIND);
}

/// The first player after `current` who is still in the game.
fn next_player(current: usize, alive: &[usize]) -> usize {
    let later = alive.iter().filter(|player| **player > current).min();

    later.or(alive.iter().min()).copied().unwrap_or(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_skips_players_who_are_out_and_wraps_around() {
        assert_eq!(next_player(0, &[3, 0, 2]), 2);
        assert_eq!(next_player(3, &[3, 0, 2]), 0);
        assert_eq!(next_player(1, &[0]), 0);
    }

    #[test]
    fn places_leave_room_between_tanks() {
        let mut places = places(5, &mut rand::rng());
        places.sort_by(f32::total_cmp);

        for pair in places.windows(2) {
            assert!(pair[1] - pair[0] > 2.5);
        }
        assert!(places[0] > -HALF_WIDTH + 1.5);
        assert!(places[4] < HALF_WIDTH - 1.5);
    }
}
