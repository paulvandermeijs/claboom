//! # Pieces
//!
//! The interface is put together from pictures of cardboard, with the heads and
//! shells of clay on it, baked by `tools/ui_art`.

mod art;
pub mod number;

use bevy::{picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button};

use crate::sculpt::Paint;
pub use art::{Art, BARE, PAINT, Sheet, headline_frame, word_frame};
pub use number::Number;

/// Pieces are placed in units of a screen that is 1084 high, as they were
/// drawn. The interface itself is designed for a height of 720.
pub const UNIT: f32 = DESIGN_HEIGHT / 1084.0;
const DESIGN_HEIGHT: f32 = 720.0;
const DESIGN_WIDTH: f32 = 1000.0;

pub fn plugin(app: &mut App) {
    app.add_plugins((art::plugin, number::plugin))
        .add_systems(Update, (scale_to_window, press_buttons));
}

/// A piece whose top left corner lies at `x`, `y` in its parent.
pub fn piece(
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
pub fn area((x, y): (f32, f32), size: Vec2) -> Node {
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
pub fn show_frame(image: &mut Mut<ImageNode>, sheet: Sheet, frame: usize) {
    let rect = Some(sheet.frame(frame));
    if image.rect != rect {
        image.rect = rect;
    }
}

pub fn show_tint(image: &mut Mut<ImageNode>, tint: Color) {
    if image.color != tint {
        image.color = tint;
    }
}

pub fn visible_if(is_visible: bool) -> Visibility {
    if is_visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The colour of paper on a painted plate.
pub fn cream() -> Color {
    Paint::Cream.color()
}

pub fn ink() -> Color {
    Paint::Black.color()
}

/// A piece that can be pressed; attach `observe` with an `Activate` event.
pub fn button(art: &Art, sheet: Sheet, frame: usize, place: (f32, f32)) -> impl Bundle + use<> {
    (
        Button,
        Hovered::default(),
        area(place, sheet.size()),
        children![piece(art, sheet, frame, (0.0, 0.0), Color::WHITE)],
    )
}

/// The word on the sheet for a name, and the number behind it.
pub fn name_parts(name: &str) -> (usize, Option<String>) {
    let (word, number) = match name.split_once(' ') {
        Some((word, number)) => (word, Some(number.to_string())),
        None => (name, None),
    };

    (word_frame(word).unwrap_or_default(), number)
}

// Helper functions

fn scale_to_window(windows: Query<&Window>, mut scale: ResMut<UiScale>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let height = window.height() / DESIGN_HEIGHT;
    let width = window.width() / DESIGN_WIDTH;
    let wanted = height.min(width).clamp(0.45, 2.5);
    if (scale.0 - wanted).abs() > 0.001 {
        scale.0 = wanted;
    }
}

/// Buttons are pushed down, and rise a little under the pointer.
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
    fn names_are_split_into_a_word_and_a_number() {
        assert_eq!(name_parts("Mustard"), (2, None));
        assert_eq!(name_parts("Player 2"), (5, Some("2".to_string())));
    }
}
