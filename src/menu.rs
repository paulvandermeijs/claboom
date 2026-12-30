//! # Menu
//!
//! The screen before a game: one sheet of cardboard to choose who plays.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    AppState,
    pieces::{Art, Number, Sheet, UNIT, area, button, ink, number, piece},
    players::{MAX_PLAYERS, Players},
    terrain::{Terrain, Theme},
    turn::Round,
};

/// Middle of the row of buttons on the sheet.
const ROW: f32 = 145.0;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Setup>()
            .add_systems(OnEnter(AppState::Menu), (lay_landscape, open_menu))
            .add_systems(
                Update,
                (show_counts, start_with_keyboard).run_if(in_state(AppState::Menu)),
            );
    }
}

/// Who will play, as chosen in the menu.
#[derive(Resource, Clone, Copy)]
struct Setup {
    humans: usize,
    computers: usize,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            humans: 1,
            computers: 2,
        }
    }
}

impl Setup {
    /// Changes one of the counts, as long as at least two and at most
    /// [`MAX_PLAYERS`] can play.
    fn change(&mut self, group: Group, step: isize) {
        let mut changed = *self;
        let count = match group {
            Group::Humans => &mut changed.humans,
            Group::Computers => &mut changed.computers,
        };
        let Some(new_count) = count.checked_add_signed(step) else {
            return;
        };
        *count = new_count;
        let total = changed.humans + changed.computers;
        if (2..=MAX_PLAYERS).contains(&total) {
            *self = changed;
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Group {
    Humans,
    Computers,
}

// Helper functions

fn lay_landscape(mut commands: Commands, mut round: ResMut<Round>) {
    round.number = 0;
    commands.insert_resource(Terrain::new(Theme::default(), 3));
}

fn open_menu(mut commands: Commands, art: Res<Art>) {
    let size = Sheet::Menu.size();
    let board = piece(&art, Sheet::Menu, 0, (0.0, 0.0), Color::WHITE);
    commands
        .spawn((
            DespawnOnExit(AppState::Menu),
            Pickable::IGNORE,
            Node {
                top: auto(),
                left: percent(50),
                bottom: px(-8),
                margin: UiRect::left(px(-size.x * 0.5 * UNIT)),
                ..area((0.0, 0.0), size)
            },
            children![board],
        ))
        .with_children(|board| {
            for (group, x) in [(Group::Humans, 206.0), (Group::Computers, 592.0)] {
                let gap = if group == Group::Humans { 104.0 } else { 108.0 };
                board.spawn(step_button(&art, group, -1, x));
                board.spawn(step_button(&art, group, 1, x + gap));
                let place = area((x + gap * 0.5, ROW + 10.0), Vec2::ZERO);
                board.spawn((group, Number::new(ink(), 0.5), place));
            }
            board.spawn((
                button(&art, Sheet::Play, 0, (799.0, 34.0)),
                observe(start_game),
            ));
        });
}

fn step_button(art: &Art, group: Group, step: isize, x: f32) -> impl Bundle + use<> {
    let half = Sheet::Steps.size() * 0.5;
    let frame = usize::from(step > 0);

    (
        button(art, Sheet::Steps, frame, (x - half.x, ROW - half.y)),
        observe(move |_: On<Activate>, mut setup: ResMut<Setup>| setup.change(group, step)),
    )
}

fn show_counts(setup: Res<Setup>, mut counts: Query<(&Group, &mut Number)>) {
    for (group, mut number) in &mut counts {
        let count = match group {
            Group::Humans => setup.humans,
            Group::Computers => setup.computers,
        };
        number::write(&mut number, count.to_string());
    }
}

fn start_game(_: On<Activate>, mut commands: Commands, setup: Res<Setup>) {
    start(&mut commands, *setup);
}

fn start_with_keyboard(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, setup: Res<Setup>) {
    if keys.just_pressed(KeyCode::Enter) {
        start(&mut commands, *setup);
    }
}

fn start(commands: &mut Commands, setup: Setup) {
    commands.insert_resource(Players::new(setup.humans, setup.computers));
    commands.set_state(AppState::Battle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_keeps_between_two_and_the_maximum_number_of_players() {
        let mut setup = Setup {
            humans: 1,
            computers: 1,
        };
        setup.change(Group::Computers, -1);
        assert_eq!(setup.computers, 1);

        for _ in 0..10 {
            setup.change(Group::Humans, 1);
        }
        assert_eq!(setup.humans + setup.computers, MAX_PLAYERS);
    }
}
