//! # Tank model
//!
//! Sculpts the parts of a tank: a hull with a turret, tracks, a barrel and
//! the eyes that make it a character.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{PIVOT, SCALE};
use crate::{
    AppState,
    clay::ClayMaterials,
    noise::value_noise,
    sculpt::{ClayMesh, Field, Paint, shapes},
};

const CELL: f32 = 0.065;

/// Meshes shared by all tanks.
#[derive(Resource)]
pub struct TankModels {
    hulls: HashMap<u8, Handle<Mesh>>,
    barrels: HashMap<u8, Handle<Mesh>>,
    eye: Handle<Mesh>,
    pupil: Handle<Mesh>,
}

/// The visible tank that belongs to the body `body`.
#[derive(Component)]
pub(super) struct Character {
    pub(super) body: Entity,
    pub(super) barrel: Entity,
    pub(super) pupils: [Entity; 2],
    /// Height relative to normal: below 1.0 is squashed.
    pub(super) stretch: f32,
}

pub(super) fn create_models(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let paints = [
        Paint::Red,
        Paint::Blue,
        Paint::Yellow,
        Paint::Violet,
        Paint::Teal,
    ];
    let mut hulls = HashMap::default();
    let mut barrels = HashMap::default();
    for (index, paint) in paints.into_iter().enumerate() {
        let offset = Vec3::splat(index as f32 * 5.3);
        let seed = index as u32;
        hulls.insert(paint as u8, meshes.add(sculpt_hull(paint, seed, offset)));
        barrels.insert(paint as u8, meshes.add(sculpt_barrel(paint, seed, offset)));
    }
    let eye = meshes.add(sculpt_eye());
    let pupil = meshes.add(Sphere::new(0.105).mesh().uv(20, 14));

    commands.insert_resource(TankModels {
        hulls,
        barrels,
        eye,
        pupil,
    });
}

pub(super) fn spawn_character(
    commands: &mut Commands,
    models: &TankModels,
    materials: &ClayMaterials,
    body: Entity,
    paint: Paint,
    position: Vec3,
) {
    let clay = || MeshMaterial3d(materials.piece.clone());
    let barrel = commands
        .spawn((
            Mesh3d(models.barrels[&(paint as u8)].clone()),
            clay(),
            Transform::from_translation(PIVOT / SCALE),
        ))
        .id();
    let eyes = [-1.0_f32, 1.0].map(|side| {
        commands
            .spawn((
                Mesh3d(models.eye.clone()),
                clay(),
                Transform::from_xyz(side * 0.24, 0.62, 0.5)
                    .with_scale(Vec3::splat(1.0 + side * 0.06)),
            ))
            .id()
    });
    let pupils = eyes.map(|eye| {
        commands
            .spawn((
                Mesh3d(models.pupil.clone()),
                MeshMaterial3d(materials.bead.clone()),
                Transform::from_xyz(0.0, 0.0, 0.17),
                ChildOf(eye),
            ))
            .id()
    });
    commands
        .spawn((
            Character {
                body,
                barrel,
                pupils,
                stretch: 1.0,
            },
            DespawnOnExit(AppState::Battle),
            Mesh3d(models.hulls[&(paint as u8)].clone()),
            clay(),
            Transform::from_translation(position).with_scale(Vec3::splat(SCALE)),
        ))
        .add_child(barrel)
        .add_children(&eyes);
}

// Helper functions

fn sculpt_hull(paint: Paint, seed: u32, offset: Vec3) -> Mesh {
    let half = Vec3::new(1.25, 1.2, 1.0);
    let field = Field::sculpt(-half, half, CELL, |p| {
        let lumps = 0.028 * value_noise(p * 2.6, seed);
        let hull = shapes::rounded_box(
            p,
            Vec3::new(0.0, -0.05, 0.0),
            Vec3::new(0.92, 0.3, 0.52),
            0.26,
        );
        let turret = shapes::ellipsoid(p, Vec3::new(0.0, 0.38, 0.0), Vec3::new(0.58, 0.52, 0.5));
        let body = shapes::smooth_union(hull, turret, 0.16) + lumps;
        let tracks = tracks(p) + lumps;
        if tracks < body {
            (tracks, Paint::Black)
        } else {
            (body, paint)
        }
    });

    ClayMesh::build(&field).to_mesh(offset)
}

/// Two tracks, each a loop of clay rolled around three wheels.
fn tracks(p: Vec3) -> f32 {
    let side = Vec3::new(p.x, p.y, p.z.abs());
    let from = Vec3::new(-0.72, -0.34, 0.56);
    let to = Vec3::new(0.72, -0.34, 0.56);
    let nearest_z = side.z.clamp(0.42, 0.68);
    let loop_ = shapes::capsule(side.with_z(0.56), from, to, 0.27);
    let across = (side.z - nearest_z).abs();
    let track = Vec2::new((loop_ + 0.07).max(0.0), across).length() - 0.07;
    // Pads pressed into the track.
    let pads = 0.022 * (side.x * 17.0).sin();

    track - pads
}

fn sculpt_barrel(paint: Paint, seed: u32, offset: Vec3) -> Mesh {
    let min = Vec3::new(-0.4, -0.45, -0.45);
    let max = Vec3::new(1.6, 0.45, 0.45);
    let field = Field::sculpt(min, max, CELL, |p| {
        let lumps = 0.018 * value_noise(p * 3.1, seed + 40);
        let tube = shapes::capsule(p, Vec3::ZERO, Vec3::X * 1.12, 0.15);
        let muzzle = shapes::ring_x(p, Vec3::X * 1.17, 0.12, 0.115);
        let bore = 0.09 - Vec2::new(p.y, p.z).length();
        let bore = bore.min(p.x - 0.95);
        let barrel = shapes::smooth_union(tube, muzzle, 0.06).max(bore) + lumps;
        let color = if p.x > 1.0 { Paint::Black } else { paint };
        (barrel, color)
    });

    ClayMesh::build(&field).to_mesh(offset + Vec3::X * 3.0)
}

fn sculpt_eye() -> Mesh {
    let field = Field::sculpt(Vec3::splat(-0.36), Vec3::splat(0.36), 0.05, |p| {
        (shapes::sphere(p, Vec3::ZERO, 0.225), Paint::White)
    });

    ClayMesh::build(&field).to_mesh(Vec3::splat(11.0))
}
