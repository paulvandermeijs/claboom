//! # Lumps
//!
//! Small balls of clay in every colour, for shells, smoke, crumbs and dots.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    noise::value_noise,
    sculpt::{ClayMesh, Field, Paint, shapes},
};

const SHAPES: u32 = 3;
const PAINTS: [Paint; 15] = [
    Paint::Grass,
    Paint::Terracotta,
    Paint::Ochre,
    Paint::Plum,
    Paint::Slate,
    Paint::Red,
    Paint::Blue,
    Paint::Yellow,
    Paint::Violet,
    Paint::Teal,
    Paint::White,
    Paint::Black,
    Paint::Orange,
    Paint::Smoke,
    Paint::Cream,
];

/// Lumps with a radius of one unit, to be scaled when they are used.
#[derive(Resource)]
pub struct Lumps(HashMap<(u8, u32), Handle<Mesh>>);

impl Lumps {
    /// A lump in the given clay; any `variant` is valid.
    pub fn mesh(&self, paint: Paint, variant: u32) -> Handle<Mesh> {
        self.0[&(paint as u8, variant % SHAPES)].clone()
    }
}

pub fn create_lumps(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let mut lumps = HashMap::default();
    for paint in PAINTS {
        for variant in 0..SHAPES {
            let mesh = sculpt_lump(paint, variant);
            lumps.insert((paint as u8, variant), meshes.add(mesh));
        }
    }
    commands.insert_resource(Lumps(lumps));
}

// Helper functions

fn sculpt_lump(paint: Paint, variant: u32) -> Mesh {
    let field = Field::sculpt(Vec3::splat(-1.45), Vec3::splat(1.45), 0.16, |p| {
        // The first shape is a neat ball, the others are pinched off.
        let roughness = 0.05 + 0.11 * variant as f32;
        let lumps = roughness * value_noise(p * 1.5, variant + 3);
        (shapes::sphere(p, Vec3::ZERO, 1.0) + lumps, paint)
    });

    ClayMesh::build(&field).to_mesh(Vec3::splat(variant as f32 * 7.0))
}
