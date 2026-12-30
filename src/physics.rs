//! # Physics
//!
//! Sets up Rapier and decides what can bump into what.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::terrain::HALF_WIDTH;

/// Radius of the ball a tank is to the physics.
pub const BODY_RADIUS: f32 = 0.8;
pub const GRAVITY: f32 = 9.81;
pub const TIME_STEP: f32 = 1.0 / 60.0;

const GROUND: Group = Group::GROUP_1;
const TANK: Group = Group::GROUP_2;
const SHELL: Group = Group::GROUP_3;
const CRUMB: Group = Group::GROUP_4;
const FENCE: Group = Group::GROUP_5;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_seconds(f64::from(TIME_STEP)))
            .insert_resource(TimestepMode::Fixed {
                dt: TIME_STEP,
                substeps: 1,
            })
            .add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
            .add_systems(Startup, build_table);
    }
}

pub fn ground_groups() -> CollisionGroups {
    CollisionGroups::new(GROUND, GROUND | TANK | SHELL | CRUMB)
}

pub fn tank_groups() -> CollisionGroups {
    CollisionGroups::new(TANK, GROUND | TANK | SHELL | FENCE)
}

pub fn shell_groups() -> CollisionGroups {
    CollisionGroups::new(SHELL, GROUND | TANK)
}

/// Crumbs only touch the ground, so they never push a tank around.
pub fn crumb_groups() -> CollisionGroups {
    CollisionGroups::new(CRUMB, GROUND)
}

// Helper functions

fn build_table(mut commands: Commands) {
    commands.spawn((
        Collider::cuboid(80.0, 1.0, 40.0),
        ground_groups(),
        Transform::from_xyz(0.0, -1.0, 0.0),
    ));
    // Invisible fences keep tanks from sliding off the landscape.
    for side in [-1.0, 1.0] {
        commands.spawn((
            Collider::cuboid(1.0, 60.0, 10.0),
            CollisionGroups::new(FENCE, TANK),
            Transform::from_xyz(side * HALF_WIDTH, 30.0, 0.0),
        ));
    }
}
