//! # Title
//!
//! The name of the game, rolled from sausages of clay.

use bevy::prelude::*;

use crate::{
    AppState,
    clay::ClayMaterials,
    noise::value_noise,
    sculpt::{ClayMesh, Field, Paint, shapes},
    stop_motion::on_frame,
};

const THICKNESS: f32 = 0.36;
const SPACING: f32 = 3.05;
const HEIGHT: f32 = 12.6;
/// In front of the landscape, so that the letters cast a shadow on it.
const DEPTH: f32 = 3.0;

const LETTERS: [(char, Paint); 7] = [
    ('C', Paint::Red),
    ('L', Paint::Yellow),
    ('A', Paint::Teal),
    ('B', Paint::Blue),
    ('O', Paint::Orange),
    ('O', Paint::Violet),
    ('M', Paint::Red),
];

/// A letter that wobbles in place.
#[derive(Component)]
struct Letter(f32);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Menu), spawn_letters)
        .add_systems(
            Update,
            wobble.run_if(in_state(AppState::Menu).and_then(on_frame)),
        );
}

// Helper functions

fn spawn_letters(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<ClayMaterials>,
) {
    let middle = (LETTERS.len() as f32 - 1.0) * 0.5;
    for (index, (letter, paint)) in LETTERS.into_iter().enumerate() {
        let place = index as f32 - middle;
        let mesh = sculpt_letter(letter, paint, index as u32);
        commands.spawn((
            Letter(place),
            DespawnOnExit(AppState::Menu),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.piece.clone()),
            rest_pose(place),
        ));
    }
}

fn rest_pose(place: f32) -> Transform {
    // The letters stand on a gentle arch.
    let y = HEIGHT - place * place * 0.13;

    Transform::from_xyz(place * SPACING, y, DEPTH)
        .with_rotation(Quat::from_rotation_z(-place * 0.045))
        .with_scale(Vec3::splat(1.18))
}

fn wobble(time: Res<Time>, mut letters: Query<(&Letter, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (letter, mut pose) in &mut letters {
        let rest = rest_pose(letter.0);
        let phase = t * 2.2 + letter.0 * 1.1;
        pose.translation.y = rest.translation.y + 0.13 * phase.sin();
        pose.rotation = rest.rotation * Quat::from_rotation_z(0.05 * (phase * 0.8).cos());
    }
}

fn sculpt_letter(letter: char, paint: Paint, seed: u32) -> Mesh {
    let half = Vec3::new(1.75, 1.95, 0.8);
    let strokes = strokes(letter);
    let field = Field::sculpt(-half, half, 0.085, |p| {
        // Flattening the depth presses the sausages onto the table.
        let flat = p * Vec3::new(1.0, 1.0, 1.15);
        let distance = strokes
            .windows(2)
            .filter(|ends| ends[0].x < PEN_UP && ends[1].x < PEN_UP)
            .map(|ends| shapes::capsule(flat, ends[0].extend(0.0), ends[1].extend(0.0), THICKNESS))
            .fold(f32::MAX, |a, b| shapes::smooth_union(a.min(10.0), b, 0.14));
        let lumps = 0.055 * value_noise(p * 1.7, seed) + 0.02 * value_noise(p * 4.0, seed);

        (distance + lumps, paint)
    });

    ClayMesh::build(&field).to_mesh(Vec3::splat(seed as f32 * 3.7))
}

/// Coordinates from here on are not points but lift the pen.
const PEN_UP: f32 = 50.0;
const LIFT: Vec2 = Vec2::splat(PEN_UP);

/// The path of a letter in a box of about 2 by 2.6 units.
fn strokes(letter: char) -> Vec<Vec2> {
    let arc = |center: Vec2, radii: Vec2, from: f32, to: f32| {
        (0..=14).map(move |i| {
            let angle = (from + (to - from) * i as f32 / 14.0).to_radians();
            center + radii * Vec2::from_angle(angle)
        })
    };
    let line = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|(x, y)| Vec2::new(*x, *y)).collect()
    };
    match letter {
        'C' => arc(Vec2::ZERO, Vec2::new(1.0, 1.25), 48.0, 312.0).collect(),
        'O' => arc(Vec2::ZERO, Vec2::new(1.02, 1.25), 0.0, 360.0).collect(),
        'L' => line(&[(-0.7, 1.25), (-0.7, -1.2), (0.85, -1.2)]),
        'A' => {
            let mut path = line(&[(-1.0, -1.25), (0.0, 1.25), (1.0, -1.25)]);
            path.push(LIFT);
            path.extend(line(&[(-0.55, -0.4), (0.55, -0.4)]));
            path
        }
        'B' => {
            let mut path = line(&[(-0.75, -1.25), (-0.75, 1.25), (0.0, 1.25)]);
            path.extend(arc(
                Vec2::new(0.05, 0.65),
                Vec2::new(0.68, 0.6),
                90.0,
                -90.0,
            ));
            path.push(Vec2::new(-0.6, 0.05));
            path.push(LIFT);
            path.extend(arc(
                Vec2::new(0.05, -0.6),
                Vec2::new(0.85, 0.65),
                90.0,
                -90.0,
            ));
            path.push(Vec2::new(-0.75, -1.25));
            path
        }
        _ => line(&[
            (-1.1, -1.25),
            (-0.85, 1.2),
            (0.0, -0.35),
            (0.85, 1.2),
            (1.1, -1.25),
        ]),
    }
}
