//! # Plates
//!
//! A plate for every player, with their head and their health, and one for
//! the round and the wind.

use bevy::prelude::*;

use super::{
    area,
    art::{Art, Sheet, word_frame},
    cream, ink,
    number::{self, Number},
    piece, show_frame, show_tint, visible_if,
};
use crate::{
    AppState,
    players::Players,
    sculpt::Paint,
    shell::Wind,
    tank::Tank,
    turn::{Round, Turn, start_round},
};

/// Distance between the left edges of two plates.
const PITCH: f32 = 244.0;
/// Steps in which a roll of health gets shorter.
const HEALTH_STEPS: f32 = 20.0;

/// The parts of the plate of a player.
#[derive(Component)]
struct PlatePart {
    player: usize,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plate,
    /// A light disc behind the head, for on a plate of the same colour.
    Disc,
    Health,
    Head,
    Face,
    Name,
}

#[derive(Component)]
struct WindArrow;

#[derive(Component)]
struct WindStrength;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(AppState::Battle),
        (spawn_players, spawn_info).after(start_round),
    )
    .add_systems(
        Update,
        (show_players, show_wind).run_if(in_state(AppState::Battle)),
    );
}

// Helper functions

fn spawn_players(mut commands: Commands, art: Res<Art>, players: Res<Players>) {
    for (index, player) in players.0.iter().enumerate() {
        let place = (8.0 + index as f32 * PITCH, -8.0);
        let part = |kind| PlatePart {
            player: index,
            kind,
        };
        let sprite = |sheet, place| piece(&art, sheet, 0, place, Color::WHITE);
        let (word, number) = name_parts(&player.name);
        commands
            .spawn((
                DespawnOnExit(AppState::Battle),
                Pickable::IGNORE,
                area(place, Sheet::Plate.size()),
            ))
            .with_children(|plate| {
                plate.spawn((part(Kind::Plate), sprite(Sheet::Plate, (0.0, 0.0))));
                plate.spawn((part(Kind::Disc), sprite(Sheet::Disc, (7.0, 23.0))));
                plate.spawn((part(Kind::Health), sprite(Sheet::Health, (93.0, 70.0))));
                plate.spawn((part(Kind::Head), sprite(Sheet::Heads, (8.0, 2.0))));
                plate.spawn((part(Kind::Face), sprite(Sheet::Faces, (8.0, 2.0))));
                plate.spawn((
                    part(Kind::Name),
                    piece(&art, Sheet::Words, word, (94.0, 35.0), ink()),
                ));
                if let Some(number) = number {
                    let mut digits = Number::new(ink(), 0.0);
                    digits.set(number);
                    plate.spawn((part(Kind::Name), digits, area((178.0, 65.0), Vec2::ZERO)));
                }
            });
    }
}

/// The word on the sheet for a name, and the number behind it.
fn name_parts(name: &str) -> (usize, Option<String>) {
    let (word, number) = match name.split_once(' ') {
        Some((word, number)) => (word, Some(number.to_string())),
        None => (name, None),
    };

    (word_frame(word).unwrap_or_default(), number)
}

fn spawn_info(mut commands: Commands, art: Res<Art>, round: Res<Round>) {
    let mut number = Number::new(Paint::Plum.color(), 0.5);
    number.set(round.number.to_string());
    let size = Sheet::Info.size();
    commands.spawn((
        DespawnOnExit(AppState::Battle),
        Pickable::IGNORE,
        Node {
            left: auto(),
            right: px(0),
            ..area((0.0, -8.0), size)
        },
        children![
            piece(&art, Sheet::Info, 0, (0.0, 0.0), Color::WHITE),
            (number, area((72.0, 95.0), Vec2::ZERO)),
            (
                WindStrength,
                Number::new(ink(), 0.0),
                area((138.0, 95.0), Vec2::ZERO),
            ),
            (
                WindArrow,
                piece(&art, Sheet::Arrow, 0, (186.0, 33.0), Color::WHITE),
            ),
        ],
    ));
}

fn show_players(
    turn: Res<Turn>,
    players: Res<Players>,
    tanks: Query<&Tank>,
    mut parts: Query<(&PlatePart, &mut ImageNode, &mut Visibility)>,
    mut numbers: Query<(&PlatePart, &mut Number)>,
) {
    for (part, mut image, mut visibility) in &mut parts {
        let Some(player) = players.0.get(part.player) else {
            continue;
        };
        let tank = tanks.iter().find(|tank| tank.player == part.player);
        let health = tank.map_or(0.0, |tank| tank.health);
        let is_current = part.player == turn.player;
        let paint = player.paint.color();
        match part.kind {
            Kind::Plate => show_tint(&mut image, if is_current { paint } else { cream() }),
            Kind::Disc => {
                show_tint(&mut image, cream());
                visibility.set_if_neq(visible_if(is_current));
            }
            Kind::Health => {
                show_tint(&mut image, if is_current { cream() } else { paint });
                let steps = health_steps(health);
                visibility.set_if_neq(visible_if(steps > 0));
                show_frame(&mut image, Sheet::Health, steps.saturating_sub(1));
            }
            Kind::Head => {
                show_tint(&mut image, paint);
                show_frame(&mut image, Sheet::Heads, mood(health));
            }
            Kind::Face => show_frame(&mut image, Sheet::Faces, mood(health)),
            Kind::Name => show_tint(&mut image, name_tint(is_current)),
        }
    }
    for (part, mut number) in &mut numbers {
        number::paint(&mut number, name_tint(part.player == turn.player));
    }
}

fn name_tint(is_current: bool) -> Color {
    if is_current { Color::WHITE } else { ink() }
}

/// Length of the roll of health; the last bit does not disappear too early.
fn health_steps(health: f32) -> usize {
    (health.clamp(0.0, 100.0) / 100.0 * HEALTH_STEPS).ceil() as usize
}

/// Which head fits: fine, grumpy or knocked out.
fn mood(health: f32) -> usize {
    match health {
        health if health <= 0.0 => 2,
        health if health < 70.0 => 1,
        _ => 0,
    }
}

fn show_wind(
    wind: Res<Wind>,
    mut strengths: Query<&mut Number, With<WindStrength>>,
    mut arrows: Query<(&mut ImageNode, &mut UiTransform, &mut Visibility), With<WindArrow>>,
) {
    let strength = (wind.0.abs() * 10.0).round();
    for mut number in &mut strengths {
        number::write(&mut number, strength.to_string());
    }
    for (mut image, mut transform, mut visibility) in &mut arrows {
        show_frame(&mut image, Sheet::Arrow, usize::from(wind.0 < 0.0));
        visibility.set_if_neq(visible_if(strength >= 1.0));
        let scale = Vec2::splat(0.6 + 0.4 * (strength / 40.0).min(1.0));
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_only_runs_out_with_the_tank() {
        assert_eq!(health_steps(100.0), 20);
        assert_eq!(health_steps(0.5), 1);
        assert_eq!(health_steps(0.0), 0);
        assert_eq!(health_steps(-3.0), 0);
    }

    #[test]
    fn names_are_split_into_a_word_and_a_number() {
        assert_eq!(name_parts("Mustard"), (2, None));
        assert_eq!(name_parts("Player 2"), (5, Some("2".to_string())));
    }

    #[test]
    fn heads_show_how_a_tank_is_doing() {
        assert_eq!([100.0, 40.0, 0.0].map(mood), [0, 1, 2]);
    }
}
