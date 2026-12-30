//! # Claboom
//!
//! A turn-based artillery game on a table, sculpted in clay.

mod ballistics;
mod blast;
mod camera;
mod capture;
mod clay;
mod computer;
mod controls;
mod effects;
mod hud;
mod lens;
mod lumps;
mod menu;
mod noise;
mod physics;
mod pieces;
mod players;
mod scores;
mod sculpt;
mod shell;
mod sound;
mod stage;
mod stop_motion;
mod tank;
mod terrain;
mod title;
mod trail;
mod turn;
mod weapons;

use bevy::prelude::*;

/// What is on screen.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum AppState {
    /// The parts are still being sculpted.
    #[default]
    Loading,
    Menu,
    Battle,
    Scores,
}

fn main() -> AppExit {
    let window = Window {
        title: "Claboom".to_string(),
        // In a browser the game fills the page and keeps Tab and the arrows.
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    };

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .init_state::<AppState>()
        .add_plugins((
            stop_motion::StopMotionPlugin,
            physics::PhysicsPlugin,
            clay::ClayPlugin,
            lens::LensPlugin,
            camera::CameraPlugin,
            stage::StagePlugin,
            terrain::TerrainPlugin,
        ))
        .add_plugins((
            tank::TankPlugin,
            shell::ShellPlugin,
            trail::TrailPlugin,
            blast::BlastPlugin,
            effects::EffectsPlugin,
            turn::TurnPlugin,
            computer::ComputerPlugin,
        ))
        .add_plugins((
            controls::ControlsPlugin,
            hud::HudPlugin,
            menu::MenuPlugin,
            sound::SoundPlugin,
            pieces::plugin,
            scores::plugin,
            title::plugin,
            capture::plugin,
        ))
        .add_systems(PostStartup, |mut commands: Commands| {
            commands.set_state(AppState::Menu);
        })
        .run()
}
