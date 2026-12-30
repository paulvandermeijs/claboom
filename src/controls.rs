//! # Controls
//!
//! How a person aims and fires: with the keyboard, or by dragging from the
//! tank with a mouse or a finger.

use bevy::prelude::*;

use crate::{
    AppState,
    players::{Brain, Players},
    tank::Tank,
    turn::{FireRequest, Turn},
};

/// Degrees, or percent, per second while a key is held.
const SPEED: f32 = 34.0;
/// With shift held, for the last few degrees.
const FINE_SPEED: f32 = 6.0;
/// Length of a drag at full power, as a share of the height of the window.
const FULL_DRAG: f32 = 0.55;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Battle), spawn_pad)
            .add_systems(Update, use_keyboard.run_if(in_state(AppState::Battle)));
    }
}

/// Whether a person has to choose a shot now.
pub fn is_human_aiming(turn: &Turn, players: &Players) -> bool {
    let is_human = players
        .0
        .get(turn.player)
        .is_some_and(|player| player.brain == Brain::Human);

    is_human && turn.is_aiming(turn.player)
}

pub fn set_aim(tank: &mut Tank, change: impl Fn(&mut Tank)) {
    change(tank);
    tank.angle = tank.angle.clamp(0.0, 180.0);
    tank.power = tank.power.clamp(5.0, 100.0);
}

/// Angle of a drag; below the horizon it sticks to the nearest side.
pub fn drag_angle(pull: Vec2) -> f32 {
    let angle = pull.to_angle().to_degrees();
    match angle {
        angle if angle < -90.0 => 180.0,
        angle => angle.max(0.0),
    }
}

// Helper functions

fn use_keyboard(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    turn: Res<Turn>,
    mut players: ResMut<Players>,
    mut tanks: Query<&mut Tank>,
    mut requests: MessageWriter<FireRequest>,
) {
    if !is_human_aiming(&turn, &players) {
        return;
    }
    if let Some(mut tank) = tanks.iter_mut().find(|tank| tank.player == turn.player) {
        let is_fine = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let speed = if is_fine { FINE_SPEED } else { SPEED };
        let step = speed * time.delta_secs();
        let axis = |plus: [KeyCode; 2], minus: [KeyCode; 2]| {
            f32::from(i8::from(keys.any_pressed(plus)) - i8::from(keys.any_pressed(minus)))
        };
        let turn_by = axis(
            [KeyCode::ArrowLeft, KeyCode::KeyA],
            [KeyCode::ArrowRight, KeyCode::KeyD],
        );
        let power_by = axis(
            [KeyCode::ArrowUp, KeyCode::KeyW],
            [KeyCode::ArrowDown, KeyCode::KeyS],
        );
        set_aim(&mut tank, |tank| {
            tank.angle += turn_by * step;
            tank.power += power_by * step;
        });
    }
    if keys.any_just_pressed([KeyCode::Tab, KeyCode::KeyE]) {
        players.0[turn.player].cycle_weapon(1);
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        players.0[turn.player].cycle_weapon(-1);
    }
    if keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]) {
        requests.write(FireRequest);
    }
}

/// A layer under the buttons that catches drags.
fn spawn_pad(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .observe(aim_at_pointer);
}

fn aim_at_pointer(
    drag: On<PointerDrag>,
    turn: Res<Turn>,
    players: Res<Players>,
    windows: Query<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut tanks: Query<(&mut Tank, &Transform)>,
) {
    let current = tanks
        .iter_mut()
        .find(|(tank, _)| tank.player == turn.player);
    let (Some((mut tank, body)), Ok(window)) = (current, windows.single()) else {
        return;
    };
    let (camera, view) = *camera;
    let Ok(origin) = camera.world_to_viewport(view, body.translation) else {
        return;
    };
    let pull = drag.pointer.position - origin;
    let pull = Vec2::new(pull.x, -pull.y);
    if !is_human_aiming(&turn, &players) || pull.length() < 20.0 {
        return;
    }
    set_aim(&mut tank, |tank| {
        tank.angle = drag_angle(pull);
        tank.power = pull.length() / (window.height() * FULL_DRAG) * 100.0;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_below_the_horizon_sticks_to_the_nearest_side() {
        assert!((drag_angle(Vec2::new(-5.0, -1.0)) - 180.0).abs() < 1e-3);
        assert!(drag_angle(Vec2::new(5.0, -1.0)).abs() < 1e-3);
        assert!((drag_angle(Vec2::new(0.0, 5.0)) - 90.0).abs() < 1e-3);
    }
}
