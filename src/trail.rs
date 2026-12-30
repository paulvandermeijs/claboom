//! # Trails
//!
//! Dots in the air that show where the last shot of a player went. When that
//! is old news, the wind picks them up.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    AppState,
    clay::ClayMaterials,
    effects::Puff,
    lumps::Lumps,
    sculpt::Paint,
    shell::Wind,
    stop_motion::{FRAMES_PER_SECOND, on_frame},
    tank::Tank,
};

/// Seconds of flight between two dots.
pub const INTERVAL: f32 = 0.09;

const DOT_SIZE: f32 = 0.1;
/// Pictures it takes a loose dot to disappear.
const FADE: i32 = 34;
/// Pictures between the first dot to come loose and one a second further on.
const STAGGER: f32 = 9.0;

pub struct TrailPlugin;

impl Plugin for TrailPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (forget_the_fallen, blow_away)
                .chain()
                .run_if(in_state(AppState::Battle).and_then(on_frame)),
        );
    }
}

/// A dot in the trail of a player.
#[derive(Component)]
pub struct TrailDot {
    pub player: usize,
    /// Seconds the shell had been flying when it left this dot.
    pub age: f32,
}

/// A dot that is taken by the wind.
#[derive(Component)]
pub struct Loose {
    /// Counts up; the dot holds on until it reaches zero.
    frame: i32,
    /// Makes every dot flutter in its own way.
    phase: f32,
}

impl Loose {
    fn new(dot: &TrailDot) -> Self {
        Self {
            frame: -((dot.age * STAGGER) as i32),
            phase: dot.age * 11.0,
        }
    }

    /// Movement for the next picture.
    fn step(&self, wind: f32) -> Vec3 {
        let speed = (self.frame.max(0) as f32 / 10.0).min(1.0) / FRAMES_PER_SECOND;
        let flutter = (self.frame as f32 * 0.55 + self.phase).sin();
        // Even on a calm day there is a little draught in the studio.
        let draught = if wind < 0.0 { -0.6 } else { 0.6 };

        Vec3::new(wind * 1.1 + draught, 0.5 + flutter * 0.9, 0.0) * speed
    }

    /// Size compared to a dot that stays, from one down to zero.
    fn scale(&self) -> f32 {
        1.0 - (self.frame.max(0) as f32 / FADE as f32).min(1.0)
    }
}

pub fn spawn_dot(
    commands: &mut Commands,
    lumps: &Lumps,
    materials: &ClayMaterials,
    dot: TrailDot,
    position: Vec3,
) {
    commands.spawn((
        dot,
        DespawnOnExit(AppState::Battle),
        Puff::staying(DOT_SIZE),
        // A trail is a drawing in the air, not something on the set.
        NotShadowCaster,
        Mesh3d(lumps.mesh(Paint::White, 1)),
        MeshMaterial3d(materials.piece.clone()),
        Transform::from_translation(position).with_scale(Vec3::ZERO),
    ));
}

/// Hands the trail of `player` to the wind.
pub fn release<'a>(
    commands: &mut Commands,
    dots: impl Iterator<Item = (Entity, &'a TrailDot)>,
    player: usize,
) {
    for (entity, dot) in dots.filter(|(_, dot)| dot.player == player) {
        commands
            .entity(entity)
            .remove::<Puff>()
            .insert(Loose::new(dot));
    }
}

// Helper functions

/// A player who is out has no use for a trail.
fn forget_the_fallen(
    mut commands: Commands,
    tanks: Query<&Tank>,
    dots: Query<(Entity, &TrailDot), Without<Loose>>,
) {
    let is_out = |dot: &TrailDot| tanks.iter().all(|tank| tank.player != dot.player);
    for (entity, dot) in dots.iter().filter(|(_, dot)| is_out(dot)) {
        commands
            .entity(entity)
            .remove::<Puff>()
            .insert(Loose::new(dot));
    }
}

fn blow_away(
    mut commands: Commands,
    wind: Res<Wind>,
    mut dots: Query<(Entity, &mut Loose, &mut Transform)>,
) {
    for (entity, mut dot, mut pose) in &mut dots {
        dot.frame += 1;
        pose.translation += dot.step(wind.0);
        pose.scale = Vec3::splat(DOT_SIZE * dot.scale().max(0.001));
        if dot.frame >= FADE {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loose(age: f32) -> Loose {
        Loose::new(&TrailDot { player: 0, age })
    }

    /// How far a dot drifts sideways before it is gone.
    fn drift(wind: f32) -> f32 {
        let mut dot = loose(0.0);
        let mut x = 0.0;
        while dot.frame < FADE {
            dot.frame += 1;
            x += dot.step(wind).x;
        }

        x
    }

    #[test]
    fn loose_dots_drift_with_the_wind() {
        assert!(drift(4.0) > 5.0);
        assert!(drift(-4.0) < -5.0);
        assert!(drift(0.0).abs() < 3.0);
    }

    #[test]
    fn trail_comes_loose_from_its_start() {
        let (first, last) = (loose(0.1), loose(2.0));

        assert!(first.frame > last.frame);
        assert!(last.step(4.0).length() < f32::EPSILON);
        assert!((last.scale() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn loose_dots_shrink_until_they_are_gone() {
        let mut dot = loose(0.0);
        dot.frame = FADE / 2;
        assert!((0.3..0.7).contains(&dot.scale()));

        dot.frame = FADE;
        assert!(dot.scale() < f32::EPSILON);
    }
}
