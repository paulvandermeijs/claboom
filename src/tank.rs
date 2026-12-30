//! # Tanks
//!
//! A tank is a ball to the physics, so that it slides and settles smoothly,
//! and a small sculpted character to the player.

mod model;
mod pose;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

pub use model::TankModels;

use crate::{
    AppState,
    clay::ClayMaterials,
    physics::{self, BODY_RADIUS},
    sculpt::Paint,
};

/// Size of the character, compared to how it is sculpted.
const SCALE: f32 = BODY_RADIUS / 0.62;
/// Distance from the pivot of the barrel to where a shell leaves it.
const BARREL: f32 = 1.35 * SCALE;
/// The pivot of the barrel, above the centre of the body.
const PIVOT: Vec3 = Vec3::new(0.0, 0.5 * SCALE, 0.0);
/// Speed of a shell at full power.
const MUZZLE_SPEED: f32 = 23.0;

pub struct TankPlugin;

impl Plugin for TankPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(pose::plugin)
            .add_systems(PreStartup, model::create_models);
    }
}

/// The body of a tank and everything the player controls about it.
#[derive(Component, Clone, Debug)]
pub struct Tank {
    /// Index in [`crate::players::Players`].
    pub player: usize,
    pub health: f32,
    /// Degrees anticlockwise from pointing right, 0.0 to 180.0.
    pub angle: f32,
    /// Percentage of the full muzzle speed.
    pub power: f32,
}

impl Tank {
    pub fn new(player: usize, x: f32) -> Self {
        // Everyone starts aiming towards the middle.
        let angle = if x > 0.0 { 125.0 } else { 55.0 };

        Self {
            player,
            health: 100.0,
            angle,
            power: 60.0,
        }
    }

    pub fn direction(&self) -> Vec3 {
        let angle = self.angle.to_radians();

        Vec3::new(angle.cos(), angle.sin(), 0.0)
    }

    /// Where a shell leaves the barrel of a tank at `body`, and its velocity.
    pub fn muzzle(&self, body: Vec3) -> (Vec3, Vec3) {
        let direction = self.direction();
        let speed = MUZZLE_SPEED * self.power / 100.0;

        (body + PIVOT + direction * BARREL, direction * speed)
    }
}

pub fn spawn_tank(
    commands: &mut Commands,
    models: &TankModels,
    materials: &ClayMaterials,
    tank: Tank,
    paint: Paint,
    ground: Vec3,
) {
    let position = ground + Vec3::Y * (BODY_RADIUS + 0.05);
    let body = commands
        .spawn((
            tank,
            DespawnOnExit(AppState::Battle),
            RigidBody::Dynamic,
            Collider::ball(BODY_RADIUS),
            ColliderMassProperties::Mass(8.0),
            Friction::new(1.4),
            LockedAxes::ROTATION_LOCKED | LockedAxes::TRANSLATION_LOCKED_Z,
            Velocity::default(),
            Damping {
                linear_damping: 0.4,
                angular_damping: 0.0,
            },
            Sleeping::disabled(),
            physics::tank_groups(),
            Transform::from_translation(position),
        ))
        .id();
    model::spawn_character(commands, models, materials, body, paint, position);
}
