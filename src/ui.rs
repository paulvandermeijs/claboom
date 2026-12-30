//! # Interface parts
//!
//! The look shared by the menu, the scores and the controls: dark letters on
//! rounded cards of paper.

use bevy::{picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button};

use crate::sculpt::Paint;

pub const INK: Color = Color::srgb(0.17, 0.14, 0.13);
pub const PAPER: Color = Color::srgb(1.0, 0.98, 0.94);
const PAPER_HOVERED: Color = Color::srgb(1.0, 0.93, 0.8);
const ACTION: Color = Color::srgb(0.85, 0.25, 0.18);
const ACTION_HOVERED: Color = Color::srgb(0.93, 0.34, 0.24);

/// The height the interface is designed for, in pixels.
const DESIGN_HEIGHT: f32 = 720.0;
const DESIGN_WIDTH: f32 = 1000.0;

/// How a button is coloured.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum ButtonStyle {
    Quiet,
    Action,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, install_font)
        .add_systems(Update, (scale_to_window, color_buttons));
}

/// A paper card that lays its children out in a row.
pub fn card() -> (Node, BackgroundColor, BoxShadow) {
    (
        Node {
            padding: UiRect::axes(px(18), px(10)),
            column_gap: px(12),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(20)),
            ..default()
        },
        BackgroundColor(PAPER),
        BoxShadow::new(
            Color::srgba(0.2, 0.1, 0.05, 0.22),
            px(0),
            px(4),
            px(0),
            px(10),
        ),
    )
}

pub fn label(text: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(INK),
        Pickable::IGNORE,
    )
}

/// A round dot in the clay of a player.
pub fn dot(paint: Paint, size: f32) -> impl Bundle {
    (
        Node {
            width: px(size),
            height: px(size),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(paint.color()),
        Pickable::IGNORE,
    )
}

/// A button; attach `observe` with an `Activate` event to react to it.
pub fn button(text: &str, size: f32, style: ButtonStyle) -> impl Bundle {
    let color = if style == ButtonStyle::Action {
        PAPER
    } else {
        INK
    };
    let (mut node, background, shadow) = card();
    node.min_width = px(size * 2.2);
    node.min_height = px(size * 2.0);

    (
        Button,
        style,
        Hovered::default(),
        node,
        background,
        shadow,
        children![(
            Text::new(text),
            TextFont::from_font_size(size),
            TextColor(color),
            Pickable::IGNORE,
        )],
    )
}

// Helper functions

/// Makes the rounded typeface the default for all text.
fn install_font(mut fonts: ResMut<Assets<Font>>) {
    let bytes = include_bytes!("../assets/fonts/BagelFatOne-Regular.ttf");
    let font = Font::from_bytes(bytes.to_vec());
    if let Err(err) = fonts.insert(AssetId::default(), font) {
        warn!("the typeface could not be installed: {err}");
    }
}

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

fn color_buttons(
    mut buttons: Query<(
        &ButtonStyle,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
        &mut UiTransform,
    )>,
) {
    for (style, hovered, is_pressed, mut background, mut transform) in &mut buttons {
        let color = match (style, hovered.get()) {
            (ButtonStyle::Quiet, false) => PAPER,
            (ButtonStyle::Quiet, true) => PAPER_HOVERED,
            (ButtonStyle::Action, false) => ACTION,
            (ButtonStyle::Action, true) => ACTION_HOVERED,
        };
        background.set_if_neq(BackgroundColor(color));
        let scale = if is_pressed { 0.93 } else { 1.0 };
        if (transform.scale.x - scale).abs() > 0.001 {
            transform.scale = Vec2::splat(scale);
        }
    }
}
