//! # Console
//!
//! One slab of clay with a dial for the angle, balls for the power, a hollow
//! for every weapon and the fire button.

use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button, observe},
};

use super::{
    UNIT, area,
    art::{Art, Sheet, word_frame},
    ink,
    number::{self, Number},
    piece, show_frame, show_tint, visible_if,
};
use crate::{
    AppState,
    controls::{drag_angle, is_human_aiming, set_aim},
    players::Players,
    sculpt::Paint,
    tank::Tank,
    turn::{FireRequest, Turn, start_round},
    weapons::Weapon,
};

/// The point the needle turns around.
const HUB: Vec2 = Vec2::new(150.0, 154.0);
/// The area of the dial that can be dragged.
const DIAL_CORNER: Vec2 = Vec2::new(44.0, 46.0);
const DIAL_SIZE: Vec2 = Vec2::new(212.0, 160.0);
/// Degrees between two needles on the sheet.
const NEEDLE_STEP: f32 = 5.0;
const BALLS: usize = 10;
/// Where the row of balls starts, and how long it is.
const POWER_START: f32 = 295.5;
const POWER_LENGTH: f32 = 270.0;

#[derive(Component)]
struct Console;

#[derive(Component)]
struct Needle;

/// What a number on the console tells.
#[derive(Component, PartialEq)]
enum Readout {
    Angle,
    Power,
}

/// One of the balls that show the power.
#[derive(Component)]
struct PowerBall(usize);

/// The button in the hollow of a weapon.
#[derive(Component)]
struct Slot(Weapon);

/// How many shots of a weapon are left.
#[derive(Component)]
struct Badge(Weapon);

#[derive(Component)]
struct SelectionRing;

#[derive(Component)]
struct WeaponName;

/// A part that is dragged to aim.
#[derive(Component, Clone, Copy)]
enum Handle {
    Angle,
    Power,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Battle), spawn.after(start_round))
        .add_systems(
            Update,
            (show_console, show_aim, show_weapons, press_buttons)
                .run_if(in_state(AppState::Battle)),
        );
}

// Helper functions

fn spawn(mut commands: Commands, art: Res<Art>) {
    let size = Sheet::Console.size();
    let plain = Color::WHITE;
    let mut frame = area((0.0, 0.0), size);
    frame.top = auto();
    frame.left = percent(50);
    frame.margin = UiRect::left(px(-size.x * 0.5 * UNIT));
    // Low enough to leave the foot of the landscape in sight.
    frame.bottom = px(-14);

    commands
        .spawn((
            Console,
            DespawnOnExit(AppState::Battle),
            frame,
            children![piece(&art, Sheet::Console, 0, (0.0, 0.0), plain)],
        ))
        .with_children(|console| {
            let hub = (HUB.x - 90.0, HUB.y - 86.0);
            console.spawn((Needle, piece(&art, Sheet::Needle, 0, hub, plain)));
            console.spawn((
                Readout::Angle,
                Number::new(ink(), 0.5),
                area((HUB.x, 200.0), Vec2::ZERO),
            ));
            console.spawn((
                Readout::Power,
                Number::new(ink(), 1.0),
                area((568.0, 123.0), Vec2::ZERO),
            ));
            for index in 0..BALLS {
                let place = (309.0 + index as f32 * 27.0 - 14.0, 142.0);
                let ball = piece(&art, Sheet::Ball, 0, place, ball_tint(index));
                console.spawn((PowerBall(index), ball));
            }
            console
                .spawn((Handle::Angle, area(DIAL_CORNER.into(), DIAL_SIZE)))
                .observe(start_aiming)
                .observe(keep_aiming);
            console
                .spawn((
                    Handle::Power,
                    area((POWER_START, 128.0), Vec2::new(POWER_LENGTH, 60.0)),
                ))
                .observe(start_aiming)
                .observe(keep_aiming);
            console.spawn((
                SelectionRing,
                piece(&art, Sheet::Ring, 0, slot_place(0, Sheet::Ring), plain),
            ));
            console.spawn((
                WeaponName,
                piece(&art, Sheet::Words, 0, (608.0, 89.0), ink()),
            ));
            for (index, weapon) in Weapon::ALL.into_iter().enumerate() {
                console.spawn(slot(&art, index, weapon));
            }
            console.spawn((
                Button,
                Hovered::default(),
                area((1099.0, 38.0), Sheet::Fire.size()),
                children![piece(&art, Sheet::Fire, 0, (0.0, 0.0), plain)],
                observe(fire),
            ));
        });
}

/// Where a part lies that is centred on the hollow of a weapon.
fn slot_place(index: usize, sheet: Sheet) -> (f32, f32) {
    let size = sheet.size();

    (
        642.0 + index as f32 * 68.0 - size.x * 0.5,
        160.0 - size.y * 0.5,
    )
}

fn slot(art: &Art, index: usize, weapon: Weapon) -> impl Bundle + use<> {
    (
        Slot(weapon),
        Button,
        Hovered::default(),
        area(slot_place(index, Sheet::Shells), Sheet::Shells.size()),
        children![
            piece(art, Sheet::Shells, index, (0.0, 0.0), Color::WHITE),
            (
                Badge(weapon),
                piece(art, Sheet::Badges, 0, (43.0, 48.0), Color::WHITE),
            ),
        ],
        observe(
            move |_: On<Activate>, turn: Res<Turn>, mut players: ResMut<Players>| {
                if is_human_aiming(&turn, &players) {
                    players.0[turn.player].select_weapon(weapon);
                }
            },
        ),
    )
}

fn fire(
    _: On<Activate>,
    turn: Res<Turn>,
    players: Res<Players>,
    mut requests: MessageWriter<FireRequest>,
) {
    if is_human_aiming(&turn, &players) {
        requests.write(FireRequest);
    }
}

fn start_aiming(
    press: On<PointerPress>,
    handles: Query<(&Handle, &ComputedNode, &UiGlobalTransform)>,
    windows: Query<&Window>,
    turn: Res<Turn>,
    players: Res<Players>,
    mut tanks: Query<&mut Tank>,
) {
    let position = physical(press.pointer.position, &windows);
    if let Ok(handle) = handles.get(press.entity) {
        aim_with(handle, position, &turn, &players, &mut tanks);
    }
}

fn keep_aiming(
    drag: On<PointerDrag>,
    handles: Query<(&Handle, &ComputedNode, &UiGlobalTransform)>,
    windows: Query<&Window>,
    turn: Res<Turn>,
    players: Res<Players>,
    mut tanks: Query<&mut Tank>,
) {
    let position = physical(drag.pointer.position, &windows);
    if let Ok(handle) = handles.get(drag.entity) {
        aim_with(handle, position, &turn, &players, &mut tanks);
    }
}

/// Pointers are measured in logical pixels, but nodes in physical ones. The
/// scale factor of a node will not do, because it includes the interface scale.
fn physical(pointer: Vec2, windows: &Query<&Window>) -> Vec2 {
    pointer * windows.single().map_or(1.0, Window::scale_factor)
}

fn aim_with(
    (handle, node, transform): (&Handle, &ComputedNode, &UiGlobalTransform),
    pointer: Vec2,
    turn: &Turn,
    players: &Players,
    tanks: &mut Query<&mut Tank>,
) {
    let tank = tanks.iter_mut().find(|tank| tank.player == turn.player);
    let Some(mut tank) = tank.filter(|_| is_human_aiming(turn, players)) else {
        return;
    };
    let offset = pointer - transform.translation;
    let share = offset / node.size() + Vec2::splat(0.5);
    set_aim(&mut tank, |tank| match handle {
        Handle::Angle => tank.angle = dial_angle(share),
        Handle::Power => tank.power = share.x * 100.0,
    });
}

/// Angle from the hub to a point given as a share of the dial.
fn dial_angle(share: Vec2) -> f32 {
    let from_hub = DIAL_CORNER + share * DIAL_SIZE - HUB;

    drag_angle(Vec2::new(from_hub.x, -from_hub.y))
}

/// From yellow to red.
fn ball_tint(index: usize) -> Color {
    let share = index as f32 / (BALLS - 1) as f32;
    let tint = Paint::Yellow.linear().lerp(Paint::Red.linear(), share);

    Color::linear_rgb(tint.x, tint.y, tint.z)
}

/// The console is only there for a person who can use it.
fn show_console(
    turn: Res<Turn>,
    players: Res<Players>,
    mut consoles: Query<&mut Visibility, With<Console>>,
) {
    for mut visibility in &mut consoles {
        visibility.set_if_neq(visible_if(is_human_aiming(&turn, &players)));
    }
}

fn show_aim(
    turn: Res<Turn>,
    players: Res<Players>,
    tanks: Query<&Tank>,
    mut needles: Query<&mut ImageNode, With<Needle>>,
    mut readouts: Query<(&Readout, &mut Number)>,
    mut balls: Query<(&PowerBall, &mut UiTransform, &mut Visibility)>,
) {
    let tank = tanks.iter().find(|tank| tank.player == turn.player);
    let (Some(tank), Some(player)) = (tank, players.0.get(turn.player)) else {
        return;
    };
    for mut image in &mut needles {
        let frame = (tank.angle / NEEDLE_STEP).round() as usize;
        show_frame(&mut image, Sheet::Needle, frame);
        show_tint(&mut image, player.paint.color());
    }
    for (readout, mut number) in &mut readouts {
        let text = match readout {
            Readout::Angle => format!("{:.0}°", tank.angle),
            Readout::Power => format!("{:.0}%", tank.power),
        };
        number::write(&mut number, text);
    }
    for (ball, mut transform, mut visibility) in &mut balls {
        let share = ball_share(tank.power, ball.0);
        visibility.set_if_neq(visible_if(share > 0.0));
        let full = 0.92 + ball.0 as f32 * 0.036;
        let scale = Vec2::splat(full * (0.4 + 0.6 * share));
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// How much of a ball is there: the last one grows with the power.
fn ball_share(power: f32, index: usize) -> f32 {
    (power / 100.0 * BALLS as f32 - index as f32).clamp(0.0, 1.0)
}

fn show_weapons(
    turn: Res<Turn>,
    players: Res<Players>,
    mut slots: Query<(&Slot, &mut Visibility)>,
    mut badges: Query<(&Badge, &mut ImageNode, &mut Visibility), Without<Slot>>,
    mut rings: Query<(&mut ImageNode, &mut Node), (With<SelectionRing>, Without<Badge>)>,
    mut names: Query<&mut ImageNode, (With<WeaponName>, Without<Badge>, Without<SelectionRing>)>,
) {
    let Some(player) = players.0.get(turn.player) else {
        return;
    };
    for (slot, mut visibility) in &mut slots {
        visibility.set_if_neq(visible_if(player.can_fire(slot.0)));
    }
    for (badge, mut image, mut visibility) in &mut badges {
        let supply = player.supply(badge.0);
        visibility.set_if_neq(visible_if(supply.is_some()));
        let frame = supply.unwrap_or(1).clamp(1, 3) as usize - 1;
        show_frame(&mut image, Sheet::Badges, frame);
    }
    let selected = player.weapon as usize;
    for (mut image, mut node) in &mut rings {
        show_tint(&mut image, player.paint.color());
        let left = px(slot_place(selected, Sheet::Ring).0 * UNIT);
        if node.left != left {
            node.left = left;
        }
    }
    for mut image in &mut names {
        show_frame(
            &mut image,
            Sheet::Words,
            word_frame(player.weapon.name()).unwrap_or(0),
        );
    }
}

/// Buttons are pushed into the clay, and rise a little under the pointer.
fn press_buttons(mut buttons: Query<(&Hovered, Has<Pressed>, &mut UiTransform), With<Button>>) {
    for (hovered, is_pressed, mut transform) in &mut buttons {
        let scale = match (is_pressed, hovered.get()) {
            (true, _) => 0.93,
            (false, true) => 1.04,
            (false, false) => 1.0,
        };
        let scale = Vec2::splat(scale);
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_ball_grows_with_the_power() {
        assert!((ball_share(65.0, 5) - 1.0).abs() < 1e-4);
        assert!((ball_share(65.0, 6) - 0.5).abs() < 1e-4);
        assert!(ball_share(65.0, 7).abs() < 1e-4);
    }

    #[test]
    fn the_dial_points_at_the_pointer() {
        let share = |point: Vec2| (point - DIAL_CORNER) / DIAL_SIZE;

        assert!((dial_angle(share(HUB - Vec2::Y * 50.0)) - 90.0).abs() < 1e-3);
        assert!((dial_angle(share(HUB + Vec2::new(50.0, -50.0))) - 45.0).abs() < 1e-3);
        assert!((dial_angle(share(HUB + Vec2::new(-50.0, 5.0))) - 180.0).abs() < 1e-3);
    }
}
