//! # Paint
//!
//! The box of modelling clay: every colour a piece can be made of.

use bevy::{
    color::{Color, ColorToComponents, LinearRgba, Srgba},
    math::Vec3,
};

/// One stick of clay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Paint {
    #[default]
    Grass,
    Terracotta,
    Ochre,
    Plum,
    Slate,
    Red,
    Blue,
    Yellow,
    Violet,
    Teal,
    White,
    Black,
    Orange,
    Smoke,
    Cream,
}

impl Paint {
    /// The colour in linear space, as the shader expects it.
    pub fn linear(self) -> Vec3 {
        LinearRgba::from(self.srgba()).to_vec3()
    }

    /// The colour for user interface elements.
    pub fn color(self) -> Color {
        self.srgba().into()
    }

    const fn srgba(self) -> Srgba {
        match self {
            Self::Grass => rgb(0x7c, 0xa0, 0x4c),
            Self::Terracotta => rgb(0xbf, 0x6b, 0x4a),
            Self::Ochre => rgb(0xdb, 0xab, 0x5c),
            Self::Plum => rgb(0x86, 0x50, 0x63),
            Self::Slate => rgb(0x57, 0x68, 0x80),
            Self::Red => rgb(0xd9, 0x3a, 0x2b),
            Self::Blue => rgb(0x2f, 0x78, 0xcc),
            Self::Yellow => rgb(0xf2, 0xb7, 0x1f),
            Self::Violet => rgb(0x8a, 0x4f, 0xb8),
            Self::Teal => rgb(0x1f, 0x9e, 0x92),
            Self::White => rgb(0xf6, 0xf0, 0xe4),
            Self::Black => rgb(0x2b, 0x26, 0x24),
            Self::Orange => rgb(0xee, 0x7a, 0x22),
            Self::Smoke => rgb(0xb9, 0xae, 0xa2),
            Self::Cream => rgb(0xe8, 0xda, 0xc8),
        }
    }
}

// Helper functions

const fn rgb(red: u8, green: u8, blue: u8) -> Srgba {
    Srgba::new(
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
        1.0,
    )
}
