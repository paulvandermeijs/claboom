//! # Menu and scores
//!
//! The screens before and between the rounds.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    AppState,
    players::{MAX_PLAYERS, Players},
    terrain::{Terrain, Theme},
    turn::Round,
    ui::{self, ButtonStyle},
};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Setup>()
            .add_systems(OnEnter(AppState::Menu), (lay_landscape, open_menu))
            .add_systems(OnEnter(AppState::Scores), open_scores)
            .add_systems(
                Update,
                (
                    show_counts.run_if(in_state(AppState::Menu)),
                    start_with_keyboard
                        .run_if(in_state(AppState::Menu).or_else(in_state(AppState::Scores))),
                ),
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

fn open_menu(mut commands: Commands) {
    commands.spawn((
        screen(AppState::Menu, JustifyContent::FlexEnd),
        children![
            (
                Node {
                    column_gap: px(14),
                    ..default()
                },
                children![
                    counter("Players", Group::Humans),
                    counter("Computers", Group::Computers),
                ],
            ),
            (
                ui::button("Play", 40.0, ButtonStyle::Action),
                observe(start_game),
            ),
        ],
    ));
}

fn counter(name: &str, group: Group) -> impl Bundle {
    let step = move |step: isize| {
        observe(move |_: On<Activate>, mut setup: ResMut<Setup>| setup.change(group, step))
    };

    (
        ui::card(),
        children![
            ui::label(name, 24.0),
            (ui::button("-", 24.0, ButtonStyle::Quiet), step(-1)),
            (group, ui::label("0", 28.0)),
            (ui::button("+", 24.0, ButtonStyle::Quiet), step(1)),
        ],
    )
}

fn show_counts(setup: Res<Setup>, mut counts: Query<(&Group, &mut Text)>) {
    for (group, mut text) in &mut counts {
        let count = match group {
            Group::Humans => setup.humans,
            Group::Computers => setup.computers,
        };
        text.set_if_neq(Text::new(count.to_string()));
    }
}

fn start_game(_: On<Activate>, mut commands: Commands, setup: Res<Setup>) {
    commands.insert_resource(Players::new(setup.humans, setup.computers));
    commands.set_state(AppState::Battle);
}

fn open_scores(mut commands: Commands, players: Res<Players>, round: Res<Round>) {
    let winner = round.winner.and_then(|index| players.0.get(index));
    let headline = match winner {
        Some(winner) if winner.name == "You" => "You win the round!".to_string(),
        Some(winner) => format!("{} wins the round!", winner.name),
        None => "Nobody is left!".to_string(),
    };
    let mut ranking: Vec<_> = players.0.iter().collect();
    ranking.sort_by_key(|player| std::cmp::Reverse(player.score));
    let (mut node, background, shadow) = ui::card();
    node.flex_direction = FlexDirection::Column;
    node.row_gap = px(10);
    node.padding = UiRect::axes(px(44), px(26));

    commands
        .spawn(screen(AppState::Scores, JustifyContent::Center))
        .with_children(|screen| {
            screen
                .spawn((node, background, shadow))
                .with_children(|card| {
                    card.spawn(ui::label(headline, 44.0));
                    for player in ranking {
                        card.spawn((
                            Node {
                                width: px(330),
                                column_gap: px(14),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            children![
                                ui::dot(player.paint, 24.0),
                                ui::label(player.name.clone(), 28.0),
                                Node {
                                    flex_grow: 1.0,
                                    ..default()
                                },
                                ui::label(player.score.to_string(), 28.0),
                            ],
                        ));
                    }
                });
            screen.spawn((
                Node {
                    column_gap: px(14),
                    ..default()
                },
                children![
                    (
                        ui::button("Menu", 30.0, ButtonStyle::Quiet),
                        observe(|_: On<Activate>, mut commands: Commands| {
                            commands.set_state(AppState::Menu);
                        }),
                    ),
                    (
                        ui::button("Next round", 30.0, ButtonStyle::Action),
                        observe(|_: On<Activate>, mut commands: Commands| {
                            commands.set_state(AppState::Battle);
                        }),
                    ),
                ],
            ));
        });
}

fn screen(state: AppState, justify_content: JustifyContent) -> impl Bundle {
    (
        DespawnOnExit(state),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(18),
            padding: UiRect::bottom(px(34)),
            align_items: AlignItems::Center,
            justify_content,
            ..default()
        },
    )
}

fn start_with_keyboard(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    setup: Res<Setup>,
) {
    if !keys.just_pressed(KeyCode::Enter) {
        return;
    }
    if *state.get() == AppState::Menu {
        commands.insert_resource(Players::new(setup.humans, setup.computers));
    }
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
