//! # Scores
//!
//! The screen between two rounds: who won, and the score of every player.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    AppState,
    pieces::{
        Art, BARE, Number, PAINT, Sheet, area, button, headline_frame, ink, name_parts, piece,
    },
    players::{Player, Players},
    turn::Round,
};

/// Width of the screen that the pieces are centred in.
const WIDTH: f32 = 800.0;
/// Where the first plate lies, and the distance to the next.
const FIRST_PLATE: f32 = 116.0;
const PITCH: f32 = 90.0;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Scores), open)
        .add_systems(
            Update,
            continue_with_keyboard.run_if(in_state(AppState::Scores)),
        );
}

// Helper functions

fn open(mut commands: Commands, art: Res<Art>, players: Res<Players>, round: Res<Round>) {
    let winner = round.winner.and_then(|index| players.0.get(index));
    let headline = headline_frame(winner.map(|winner| winner.name.as_str()));
    let mut ranking: Vec<(usize, &Player)> = players.0.iter().enumerate().collect();
    ranking.sort_by_key(|(_, player)| std::cmp::Reverse(player.score));
    let buttons = FIRST_PLATE + ranking.len() as f32 * PITCH + 24.0;
    let height = buttons + Sheet::Next.size().y;

    let screen = Node {
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let pieces = Node {
        position_type: PositionType::Relative,
        ..area((0.0, 0.0), Vec2::new(WIDTH, height))
    };
    let screen = commands
        .spawn((DespawnOnExit(AppState::Scores), screen))
        .id();
    commands
        .spawn((ChildOf(screen), pieces))
        .with_children(|parent| {
            parent.spawn(piece(&art, Sheet::Banner, 0, (0.0, 0.0), Color::WHITE));
            parent.spawn(piece(&art, Sheet::Headlines, headline, (80.0, 36.0), ink()));
            for (row, (index, player)) in ranking.into_iter().enumerate() {
                let top = FIRST_PLATE + row as f32 * PITCH;
                let is_winner = round.winner == Some(index);
                parent
                    .spawn(area((165.0, top), Sheet::Score.size()))
                    .with_children(|plate| fill_plate(plate, &art, player, is_winner));
            }
            parent.spawn((
                button(&art, Sheet::Back, 0, (112.0, buttons)),
                observe(|_: On<Activate>, mut commands: Commands| {
                    commands.set_state(AppState::Menu);
                }),
            ));
            parent.spawn((
                button(&art, Sheet::Next, 0, (328.0, buttons)),
                observe(|_: On<Activate>, mut commands: Commands| {
                    commands.set_state(AppState::Battle);
                }),
            ));
        });
}

/// A plate like the ones above the battle: the winner's is painted, and everyone else is still knocked out.
fn fill_plate(plate: &mut ChildSpawnerCommands, art: &Art, player: &Player, is_winner: bool) {
    let paint = player.paint.color();
    let letters = if is_winner { Color::WHITE } else { ink() };
    let head = if is_winner { 0 } else { 2 };
    let (word, number) = name_parts(&player.name);

    plate.spawn(piece(art, Sheet::Score, BARE, (0.0, 0.0), Color::WHITE));
    if is_winner {
        plate.spawn(piece(art, Sheet::Score, PAINT, (0.0, 0.0), paint));
        plate.spawn(piece(art, Sheet::Disc, 0, (12.0, 16.0), Color::WHITE));
    }
    plate.spawn(piece(art, Sheet::Heads, head, (13.0, -7.0), paint));
    plate.spawn(piece(art, Sheet::Faces, head, (13.0, -7.0), Color::WHITE));
    plate.spawn(piece(art, Sheet::Words, word, (112.0, 43.0), letters));
    if let Some(number) = number {
        let mut digits = Number::new(letters, 0.0);
        digits.set(number);
        plate.spawn((digits, area((200.0, 74.0), Vec2::ZERO)));
    }
    let mut score = Number::new(letters, 1.0);
    score.set(player.score.to_string());
    plate.spawn((score, area((412.0, 74.0), Vec2::ZERO)));
}

fn continue_with_keyboard(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Enter) {
        commands.set_state(AppState::Battle);
    }
}
