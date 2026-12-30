//! # Heads-up display
//!
//! Players and wind along the top, aim and weapon along the bottom.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    AppState,
    controls::is_human_aiming,
    players::Players,
    shell::Wind,
    tank::Tank,
    turn::{FireRequest, Round, Turn},
    ui::{self, ButtonStyle, INK},
};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            (spawn_top, spawn_controls).after(crate::turn::start_round),
        )
        .add_systems(
            Update,
            (show_health, show_wind, show_aim, show_weapon, show_controls)
                .run_if(in_state(AppState::Battle)),
        );
    }
}

/// The bar that shows the health of a player.
#[derive(Component)]
struct HealthBar(usize);

/// The card of a player.
#[derive(Component)]
struct PlayerCard(usize);

/// A text that is kept up to date.
#[derive(Component, PartialEq)]
enum Readout {
    Wind,
    Angle,
    Power,
    Weapon,
}

#[derive(Component)]
struct PowerBar;

#[derive(Component)]
struct ControlBar;

// Helper functions

fn spawn_top(mut commands: Commands, players: Res<Players>, round: Res<Round>) {
    commands
        .spawn((
            DespawnOnExit(AppState::Battle),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                width: percent(100),
                justify_content: JustifyContent::Center,
                column_gap: px(12),
                ..default()
            },
        ))
        .with_children(|bar| {
            for (index, player) in players.0.iter().enumerate() {
                let (mut node, background, shadow) = ui::card();
                node.flex_direction = FlexDirection::Column;
                node.row_gap = px(5);
                node.border = UiRect::all(px(4));
                bar.spawn((
                    PlayerCard(index),
                    node,
                    background,
                    shadow,
                    BorderColor::all(ui::PAPER),
                    children![
                        ui::label(player.name.clone(), 20.0),
                        (
                            Node {
                                width: px(96),
                                height: px(10),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.88, 0.83, 0.76)),
                            children![(
                                HealthBar(index),
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    border_radius: BorderRadius::MAX,
                                    ..default()
                                },
                                BackgroundColor(player.paint.color()),
                            )],
                        ),
                    ],
                ));
            }
            let (mut node, background, shadow) = ui::card();
            node.flex_direction = FlexDirection::Column;
            bar.spawn((
                node,
                background,
                shadow,
                children![
                    ui::label(format!("Round {}", round.number), 16.0),
                    (Readout::Wind, ui::label("", 20.0)),
                ],
            ));
        });
}

fn spawn_controls(mut commands: Commands) {
    let cycle = |step: isize| {
        observe(
            move |_: On<Activate>, turn: Res<Turn>, mut players: ResMut<Players>| {
                if is_human_aiming(&turn, &players) {
                    players.0[turn.player].cycle_weapon(step);
                }
            },
        )
    };
    let (mut weapon, background, shadow) = ui::card();
    weapon.padding = UiRect::axes(px(8), px(6));
    commands.spawn((
        ControlBar,
        DespawnOnExit(AppState::Battle),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(20),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(14),
            ..default()
        },
        children![
            (
                ui::card(),
                children![
                    (Readout::Angle, ui::label("", 24.0)),
                    (
                        Node {
                            width: px(130),
                            height: px(16),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.88, 0.83, 0.76)),
                        children![(
                            PowerBar,
                            Node {
                                height: percent(100),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(INK),
                        )],
                    ),
                    (Readout::Power, ui::label("", 24.0)),
                ],
            ),
            (
                weapon,
                background,
                shadow,
                children![
                    (ui::button("<", 22.0, ButtonStyle::Quiet), cycle(-1)),
                    (
                        Node {
                            width: px(170),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        children![(Readout::Weapon, ui::label("", 24.0))],
                    ),
                    (ui::button(">", 22.0, ButtonStyle::Quiet), cycle(1)),
                ],
            ),
            (
                ui::button("Fire!", 30.0, ButtonStyle::Action),
                observe(
                    |_: On<Activate>,
                     turn: Res<Turn>,
                     players: Res<Players>,
                     mut requests: MessageWriter<FireRequest>| {
                        if is_human_aiming(&turn, &players) {
                            requests.write(FireRequest);
                        }
                    },
                ),
            ),
        ],
    ));
}

fn show_health(
    turn: Res<Turn>,
    players: Res<Players>,
    tanks: Query<&Tank>,
    mut bars: Query<(&HealthBar, &mut Node)>,
    mut cards: Query<(&PlayerCard, &mut BorderColor)>,
) {
    for (bar, mut node) in &mut bars {
        let tank = tanks.iter().find(|tank| tank.player == bar.0);
        let width = percent(tank.map_or(0.0, |tank| tank.health));
        if node.width != width {
            node.width = width;
        }
    }
    for (card, mut border) in &mut cards {
        let color = if card.0 == turn.player {
            players.0[card.0].paint.color()
        } else {
            ui::PAPER
        };
        border.set_if_neq(BorderColor::all(color));
    }
}

fn show_wind(wind: Res<Wind>, mut texts: Query<(&Readout, &mut Text)>) {
    let strength = (wind.0.abs() * 10.0).round();
    let text = match wind.0 {
        _ if strength < 1.0 => "No wind".to_string(),
        wind if wind < 0.0 => format!("< Wind {strength}"),
        _ => format!("Wind {strength} >"),
    };
    write_readout(&mut texts, &Readout::Wind, text);
}

fn show_aim(
    turn: Res<Turn>,
    tanks: Query<&Tank>,
    mut texts: Query<(&Readout, &mut Text)>,
    mut bars: Query<&mut Node, With<PowerBar>>,
) {
    let Some(tank) = tanks.iter().find(|tank| tank.player == turn.player) else {
        return;
    };
    let angle = format!("{:.0}°", tank.angle);
    let power = format!("{:.0}%", tank.power);
    write_readout(&mut texts, &Readout::Angle, angle);
    write_readout(&mut texts, &Readout::Power, power);
    for mut bar in &mut bars {
        bar.width = percent(tank.power);
    }
}

fn show_weapon(turn: Res<Turn>, players: Res<Players>, mut texts: Query<(&Readout, &mut Text)>) {
    let Some(player) = players.0.get(turn.player) else {
        return;
    };
    let name = player.weapon.name();
    let text = match player.supply(player.weapon) {
        Some(left) => format!("{name} ×{left}"),
        None => name.to_string(),
    };
    write_readout(&mut texts, &Readout::Weapon, text);
}

/// The controls are only there for a person who can use them.
fn show_controls(
    turn: Res<Turn>,
    players: Res<Players>,
    mut bars: Query<&mut Visibility, With<ControlBar>>,
) {
    let visibility = if is_human_aiming(&turn, &players) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut current in &mut bars {
        current.set_if_neq(visibility);
    }
}

fn write_readout(texts: &mut Query<(&Readout, &mut Text)>, readout: &Readout, value: String) {
    let value = Text::new(value);
    for (kind, mut text) in texts {
        if kind == readout {
            text.set_if_neq(value.clone());
        }
    }
}
