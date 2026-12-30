//! # Capture
//!
//! Takes pictures without anyone at the keyboard, to check how the game looks.
//!
//! Set `CLABOOM_CAPTURE` to a comma separated script of `wait:<seconds>`,
//! `key:<name>`, `shot:<path>` and `quit`.

use std::{collections::VecDeque, str::FromStr};

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

#[derive(Resource)]
struct Script {
    steps: VecDeque<Step>,
    waited: f32,
}

enum Step {
    Wait(f32),
    Key(KeyCode),
    Shot(String),
    Quit,
}

impl FromStr for Step {
    type Err = String;

    fn from_str(step: &str) -> Result<Self, Self::Err> {
        let (name, value) = step.split_once(':').unwrap_or((step, ""));
        match (name, value) {
            ("wait", seconds) => seconds.parse().map(Self::Wait).map_err(|e| e.to_string()),
            ("key", "enter") => Ok(Self::Key(KeyCode::Enter)),
            ("key", "space") => Ok(Self::Key(KeyCode::Space)),
            ("key", "weapon") => Ok(Self::Key(KeyCode::KeyE)),
            ("shot", path) => Ok(Self::Shot(path.to_string())),
            ("quit", _) => Ok(Self::Quit),
            _ => Err(format!("unknown step: {step}")),
        }
    }
}

pub fn plugin(app: &mut App) {
    let Ok(script) = std::env::var("CLABOOM_CAPTURE") else {
        return;
    };
    let steps: Result<VecDeque<Step>, String> = script.split(',').map(str::parse).collect();
    match steps {
        Ok(steps) => {
            app.insert_resource(Script { steps, waited: 0.0 })
                .add_systems(PreUpdate, run.after(bevy::input::InputSystems));
        }
        Err(err) => warn!("CLABOOM_CAPTURE is ignored: {err}"),
    }
}

// Helper functions

fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut script: ResMut<Script>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    script.waited += time.delta_secs();
    keys.release_all();
    let Some(step) = script.steps.front() else {
        return;
    };
    match step {
        Step::Wait(seconds) if script.waited < *seconds => return,
        Step::Wait(_) => {}
        Step::Key(key) => keys.press(*key),
        Step::Shot(path) => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()));
        }
        Step::Quit => {
            exit.write(AppExit::Success);
        }
    }
    script.waited = 0.0;
    script.steps.pop_front();
}
