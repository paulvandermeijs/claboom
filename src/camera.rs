//! # Camera
//!
//! A camera on a tripod that sees the whole set, and a director who moves it
//! closer for a shot that is going to be a direct hit.

mod scene;
mod view;

use bevy::{
    camera::{CameraUpdateSystems, Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    light::CascadeShadowConfig,
    prelude::*,
};
use rand::seq::IndexedRandom;

use crate::{
    AppState,
    ballistics::DirectHit,
    lens::Lens,
    shell::Shell,
    stop_motion::{PoseSystems, on_frame},
    tank::Tank,
    terrain::Terrain,
};
use scene::{Angle, Scene, Sighting};
use view::View;

/// Seconds the camera needs to get in place before the tank fires.
pub const CUE: f32 = 1.0;

/// Where the tripod stands and what it is aimed at.
const HOME: Vec3 = Vec3::new(0.0, 21.0, 69.0);
const HOME_TARGET: Vec3 = Vec3::new(0.0, 10.6, 0.0);
/// What must fit on screen from the tripod, whatever its shape.
const HOME_SIZE: Vec2 = Vec2::new(57.0, 32.0);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Director>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                OnExit(AppState::Battle),
                |mut director: ResMut<Director>| {
                    director.scene = None;
                },
            )
            .add_systems(
                PostUpdate,
                direct
                    .run_if(on_frame)
                    .in_set(PoseSystems)
                    .before(CameraUpdateSystems)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Decides what the camera looks at.
#[derive(Resource, Default)]
pub struct Director {
    scene: Option<Scene>,
    /// The tank that is going to be hit.
    target: Option<Entity>,
    last_angle: Option<Angle>,
    view: View,
}

impl Director {
    /// Starts a scene about a shot from a tank at `shooter` that will hit the
    /// tank at `target`.
    pub fn cue(&mut self, terrain: &Terrain, hit: DirectHit, (shooter, target): (Vec3, Vec3)) {
        let angles: Vec<Angle> = Angle::ALL
            .into_iter()
            .filter(|angle| Some(*angle) != self.last_angle && angle.suits(hit.seconds))
            .collect();
        let Some(angle) = angles.choose(&mut rand::rng()).copied() else {
            return;
        };
        self.last_angle = Some(angle);
        self.target = Some(hit.tank);
        self.scene = Some(Scene::new(angle, terrain, (shooter, target), self.view));
    }

    /// Whether the camera is away from its tripod.
    pub fn is_busy(&self) -> bool {
        self.scene.is_some()
    }
}

// Helper functions

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Sample4,
        Tonemapping::KhronosPbrNeutral,
        Exposure { ev100: 9.7 },
        Projection::Perspective(PerspectiveProjection {
            near: 1.0,
            far: 260.0,
            ..default()
        }),
        Lens::default(),
        Transform::from_translation(HOME).looking_at(HOME_TARGET, Vec3::Y),
    ));
}

/// Moves the camera for the next picture. The camera moves on the same beat
/// as the clay, or a shell that it follows would shake on screen.
fn direct(
    time: Res<Time>,
    mut director: ResMut<Director>,
    mut last_picture: Local<f32>,
    windows: Query<&Window>,
    terrain: Option<Res<Terrain>>,
    shells: Query<&Transform, (With<Shell>, Without<Camera3d>)>,
    tanks: Query<&Transform, (With<Tank>, Without<Camera3d>)>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut shadows: Query<&mut CascadeShadowConfig>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    // Slow machines take fewer pictures, but the shell does not wait for them.
    let seconds = time.elapsed_secs() - *last_picture;
    *last_picture = time.elapsed_secs();
    let aspect = window.width() / window.height().max(1.0);
    let home = home(aspect);
    let target = director.target.and_then(|target| tanks.get(target).ok());
    let sighting = Sighting {
        shells: shells.iter().map(|pose| pose.translation).collect(),
        target: target.map(|pose| pose.translation),
    };
    let view = match (&mut director.scene, terrain) {
        (Some(scene), Some(terrain)) => scene.advance(seconds, &sighting, &terrain, (home, aspect)),
        _ => Some(home),
    };
    if view.is_none() {
        director.scene = None;
    }
    let view = view.unwrap_or(home);
    if view == director.view {
        return;
    }
    director.view = view;

    for (mut pose, mut projection) in &mut cameras {
        *pose = Transform::from_translation(view.eye).looking_at(view.target, Vec3::Y);
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = view.fov;
        }
    }
    // The shadow map only covers what is around the subject.
    let distance = view.eye.distance(view.target);
    for mut shadow in &mut shadows {
        shadow.minimum_distance = (distance - 30.0).max(1.0);
        shadow.bounds = vec![distance + 32.0];
    }
}

/// The view from the tripod, wide enough to keep both edges on screen.
fn home(aspect: f32) -> View {
    let height = HOME_SIZE.y.max(HOME_SIZE.x / aspect);

    View {
        eye: HOME,
        target: HOME_TARGET,
        fov: 2.0 * (height * 0.5 / HOME.z).atan(),
    }
}
