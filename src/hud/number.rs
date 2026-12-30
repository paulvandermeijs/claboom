//! # Numbers
//!
//! Numbers put together from digits of clay.

use bevy::prelude::*;

use super::{
    art::{Art, Sheet},
    piece,
};

/// The digits in the order of their sheet, with the width of each.
const DIGITS: [(char, f32); 12] = [
    ('0', 18.6),
    ('1', 14.0),
    ('2', 18.6),
    ('3', 18.1),
    ('4', 20.8),
    ('5', 18.2),
    ('6', 17.7),
    ('7', 18.1),
    ('8', 19.2),
    ('9', 17.7),
    ('°', 12.2),
    ('%', 23.8),
];
/// Where a digit starts within its frame.
const BEARING: f32 = 6.0;
/// Height of the line the digits stand on within their frame.
const BASELINE: f32 = 33.0;

/// A number that is kept up to date by changing its text.
#[derive(Component)]
pub struct Number {
    text: String,
    tint: Color,
    align: f32,
}

impl Number {
    /// `align` is the share of the number that lies left of its place.
    pub fn new(tint: Color, align: f32) -> Self {
        Self {
            text: String::new(),
            tint,
            align,
        }
    }

    pub fn set(&mut self, text: String) {
        self.text = text;
    }
}

/// Writes a number, but only touches it when it changes.
pub fn write(number: &mut Mut<Number>, text: String) {
    if number.text != text {
        number.text = text;
    }
}

/// Changes the clay of a number, but only touches it when it changes.
pub fn paint(number: &mut Mut<Number>, tint: Color) {
    if number.tint != tint {
        number.tint = tint;
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, build.before(bevy::ui::UiSystems::Layout));
}

// Helper functions

fn build(
    mut commands: Commands,
    art: Res<Art>,
    numbers: Query<(Entity, &Number), Changed<Number>>,
) {
    for (entity, number) in &numbers {
        commands.entity(entity).despawn_children();
        let start = -width(&number.text) * number.align - BEARING;
        let digits = number.text.chars().filter_map(digit);
        commands.entity(entity).with_children(|parent| {
            let mut x = start;
            for (index, width) in digits {
                let place = (x, -BASELINE);
                parent.spawn(piece(&art, Sheet::Digits, index, place, number.tint));
                x += width;
            }
        });
    }
}

fn digit(character: char) -> Option<(usize, f32)> {
    let index = DIGITS.iter().position(|(digit, _)| *digit == character)?;

    Some((index, DIGITS[index].1))
}

fn width(text: &str) -> f32 {
    text.chars().filter_map(digit).map(|(_, width)| width).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_adds_up_digits_and_skips_the_rest() {
        assert!((width("11") - 28.0).abs() < 1e-4);
        assert!((width("1 1") - 28.0).abs() < 1e-4);
        assert!(width("").abs() < 1e-4);
    }
}
