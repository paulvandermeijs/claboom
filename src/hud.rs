//! # Heads-up display
//!
//! Players and wind along the top, and a console of cardboard along the bottom.

mod console;
mod plates;

use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((plates::plugin, console::plugin));
    }
}
