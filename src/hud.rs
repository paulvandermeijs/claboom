//! # Heads-up display
//!
//! Players and wind along the top, and a console of clay along the bottom.
//! Everything is a picture of a piece of clay, baked by `tools/clay_ui`.

mod art;
mod console;
mod number;
mod plates;

use bevy::prelude::*;

use crate::sculpt::Paint;
use art::{Art, Sheet};

/// Pieces are placed in units of a screen that is 1084 high, as they were
/// drawn. The interface itself is designed for a height of 720.
const UNIT: f32 = 720.0 / 1084.0;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((art::plugin, number::plugin, plates::plugin, console::plugin));
    }
}

// Helper functions

/// A piece of clay whose top left corner lies at `x`, `y` in its parent.
fn piece(
    art: &Art,
    sheet: Sheet,
    frame: usize,
    place: (f32, f32),
    tint: Color,
) -> impl Bundle + use<> {
    (
        ImageNode {
            image: art.image(sheet),
            rect: Some(sheet.frame(frame)),
            color: tint,
            ..default()
        },
        area(place, sheet.size()),
        Pickable::IGNORE,
    )
}

/// An absolutely placed box, in the units the pieces were drawn in.
fn area((x, y): (f32, f32), size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x * UNIT),
        top: px(y * UNIT),
        width: px(size.x * UNIT),
        height: px(size.y * UNIT),
        ..default()
    }
}

/// Swaps a piece for another one from its sheet.
fn show_frame(image: &mut Mut<ImageNode>, sheet: Sheet, frame: usize) {
    let rect = Some(sheet.frame(frame));
    if image.rect != rect {
        image.rect = rect;
    }
}

fn show_tint(image: &mut Mut<ImageNode>, tint: Color) {
    if image.color != tint {
        image.color = tint;
    }
}

fn visible_if(is_visible: bool) -> Visibility {
    if is_visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The clay of plates that are not a player's own colour.
fn cream() -> Color {
    Paint::Cream.color()
}

fn ink() -> Color {
    Paint::Black.color()
}
