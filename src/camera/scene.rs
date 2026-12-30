//! # Scenes
//!
//! The camera work around one direct hit, from the moment the tank is ready
//! to fire until the camera is back on its tripod.

use bevy::prelude::*;

use super::{CUE, view::View};
use crate::terrain::Terrain;

/// Seconds the camera stays with a tank that has fired.
const AFTER_FIRING: f32 = 0.9;
/// Seconds the camera stays with the damage.
const AFTER_HIT: f32 = 1.5;
/// Seconds to travel back to the tripod.
const TRAVEL_HOME: f32 = 0.9;
/// Seconds to catch up with a shell.
const CATCH_UP: f32 = 0.5;
/// A roller can take its time; the camera does not wait forever.
const LONGEST_SHOT: f32 = 9.0;

/// How a direct hit is filmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    /// Close to the tank that fires, then back to see where it lands.
    Shooter,
    /// Along with the shell, all the way to the target.
    Follow,
    /// From behind the target, facing the shooter, until the shell arrives.
    Target,
}

impl Angle {
    pub const ALL: [Self; 3] = [Self::Shooter, Self::Follow, Self::Target];

    /// Whether a flight of this many seconds can be filmed like this. The
    /// camera must be back from the shooter before the shell lands.
    pub fn suits(self, seconds: f32) -> bool {
        self != Self::Shooter || seconds > AFTER_FIRING + TRAVEL_HOME + 0.3
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Beat {
    /// The camera gets in place.
    Cue,
    /// The shell is in the air.
    Shot,
    /// The dust settles.
    Hold,
    /// The camera goes back.
    Home,
}

/// What there is to film in one picture.
pub struct Sighting {
    pub shells: Vec<Vec3>,
    /// The tank that is hit, until it breaks down.
    pub target: Option<Vec3>,
}

pub struct Scene {
    angle: Angle,
    beat: Beat,
    /// Seconds since the beat started.
    elapsed: f32,
    /// The view at the start of the beat.
    from: View,
    /// The last view, where the next beat takes over.
    view: View,
    opening: View,
    /// `1.0` when the shooter fires to the right, `-1.0` to the left.
    side: f32,
    shell: Vec3,
    /// Where the tank that is hit was last seen.
    target: Vec3,
    /// From that tank to the camera that films the damage.
    damage: Vec3,
}

impl Scene {
    pub fn new(
        angle: Angle,
        terrain: &Terrain,
        (shooter, target): (Vec3, Vec3),
        from: View,
    ) -> Self {
        let side = if target.x < shooter.x { -1.0 } else { 1.0 };
        let (opening, subject) = match angle {
            Angle::Shooter | Angle::Follow => (view_of_shooter(shooter, side), shooter),
            Angle::Target => (view_from_target(target, shooter), target),
        };
        let opening = View {
            eye: clear_view(terrain, opening.eye, subject),
            ..opening
        };

        Self {
            angle,
            beat: Beat::Cue,
            elapsed: 0.0,
            from,
            view: from,
            opening,
            side,
            shell: shooter,
            target,
            damage: Vec3::ZERO,
        }
    }

    /// The view after another `seconds`, or `None` when the scene is over.
    pub fn advance(
        &mut self,
        seconds: f32,
        sighting: &Sighting,
        terrain: &Terrain,
        (home, aspect): (View, f32),
    ) -> Option<View> {
        self.elapsed += seconds;
        self.target = sighting.target.unwrap_or(self.target);
        // Of a shell that fell apart, the piece that hits is the interesting one.
        let distance = |shell: &Vec3| shell.distance(self.target);
        let shells = sighting.shells.iter().copied();
        let shell = shells.min_by(|a, b| distance(a).total_cmp(&distance(b)));
        self.shell = shell.unwrap_or(self.shell);
        if let Some(beat) = self.next_beat(shell.is_some()) {
            self.start(beat, terrain);
        }
        if self.beat == Beat::Home && self.elapsed >= TRAVEL_HOME {
            return None;
        }

        let (goal, duration) = match (self.beat, self.angle) {
            (Beat::Home, _) => (home, TRAVEL_HOME),
            (Beat::Shot, Angle::Follow) => (self.chase().fit(aspect), CATCH_UP),
            (Beat::Hold, Angle::Follow) => (self.view_of_damage().fit(aspect), CATCH_UP),
            (_, Angle::Target) => {
                let view = self.opening.fit(aspect);
                (view.keep_in_frame(self.target, aspect), CUE * 0.8)
            }
            _ => (self.opening.fit(aspect), CUE * 0.8),
        };
        let view = self.from.blend(goal, self.elapsed / duration);
        self.view = if self.is_hit_near() {
            view.keep_in_frame(self.target, aspect)
        } else {
            view
        };

        Some(self.view)
    }

    fn start(&mut self, beat: Beat, terrain: &Terrain) {
        self.beat = beat;
        self.elapsed = 0.0;
        self.from = self.view;
        if beat == Beat::Hold {
            let eye = self.target + Vec3::new(self.side * -2.0, 3.0, 15.0);
            self.damage = clear_view(terrain, eye, self.target) - self.target;
        }
    }

    /// Whether the camera is about to film a hit, or has just done so.
    fn is_hit_near(&self) -> bool {
        match self.beat {
            Beat::Hold => true,
            Beat::Shot => self.shell.distance(self.target) < 5.0,
            Beat::Cue | Beat::Home => false,
        }
    }

    fn next_beat(&self, has_shell: bool) -> Option<Beat> {
        match self.beat {
            Beat::Cue if has_shell => Some(Beat::Shot),
            // Something kept the tank from firing.
            Beat::Cue if self.elapsed > CUE * 3.0 => Some(Beat::Home),
            Beat::Shot if self.angle == Angle::Shooter => {
                (!has_shell || self.elapsed > AFTER_FIRING).then_some(Beat::Home)
            }
            Beat::Shot if !has_shell => Some(Beat::Hold),
            Beat::Shot if self.elapsed > LONGEST_SHOT => Some(Beat::Home),
            Beat::Hold if self.elapsed > AFTER_HIT => Some(Beat::Home),
            _ => None,
        }
    }

    /// Next to the shell and a little behind it.
    fn chase(&self) -> View {
        let eye = self.shell + Vec3::new(self.side * -4.0, 1.6, 11.0);

        View::new(eye, self.shell + Vec3::X * self.side * 1.2, 36.0)
    }

    fn view_of_damage(&self) -> View {
        View::new(self.target + self.damage, self.target + Vec3::Y * 0.6, 36.0)
    }
}

// Helper functions

/// From the front and slightly below, so that the tank looks heroic.
fn view_of_shooter(shooter: Vec3, side: f32) -> View {
    let eye = shooter + Vec3::new(side * 5.0, 0.9, 8.5);

    View::new(eye, shooter + Vec3::new(side * 0.7, 1.2, 0.0), 37.0)
}

/// Over the shoulder of the target, looking at the shooter.
fn view_from_target(target: Vec3, shooter: Vec3) -> View {
    let towards = (shooter - target).normalize_or(Vec3::X);
    let eye = target + Vec3::new(towards.x.signum() * -6.8, 2.6, 5.4);

    View::new(eye, target + towards * 7.0 + Vec3::Y * 1.2, 50.0)
}

/// Raises the camera until no hill hides the tank at `subject`.
fn clear_view(terrain: &Terrain, eye: Vec3, subject: Vec3) -> Vec3 {
    let parts = [
        Vec3::ZERO,
        Vec3::new(-0.7, 0.4, 0.0),
        Vec3::new(0.7, 0.4, 0.0),
    ];
    let is_clear = |eye: Vec3| {
        parts.iter().all(|part| {
            // Starts outside the ground that the tank itself stands on.
            (3..=24).all(|step| {
                let point = (subject + *part).lerp(eye, step as f32 / 24.0);
                terrain.distance(point) > 0.1
            })
        })
    };
    let raised = |step: u8| eye + Vec3::Y * f32::from(step) * 0.6;

    (0..20)
        .map(raised)
        .find(|eye| is_clear(*eye))
        .unwrap_or(raised(20))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Theme;

    const STEP: f32 = 1.0 / 12.0;
    const ASPECT: f32 = 1.8;
    const SHOOTER: Vec3 = Vec3::new(-15.0, 14.0, 0.0);
    const TARGET: Vec3 = Vec3::new(12.0, 14.0, 0.0);

    fn home() -> View {
        View::new(Vec3::new(0.0, 15.0, 70.0), Vec3::Y * 11.0, 26.0)
    }

    fn scene(angle: Angle) -> Scene {
        let terrain = Terrain::new(Theme::Meadow, 1);

        Scene::new(angle, &terrain, (SHOOTER, TARGET), home())
    }

    /// Plays a scene and returns every view until it is over.
    fn play(mut scene: Scene, flight: std::ops::Range<usize>) -> Vec<View> {
        let terrain = Terrain::new(Theme::Meadow, 1);
        (0..400)
            .map_while(|frame| {
                let progress =
                    (frame.max(flight.start) - flight.start) as f32 / flight.len() as f32;
                let arc = Vec3::Y * 20.0 * progress * (1.0 - progress);
                let shell = SHOOTER.lerp(TARGET, progress) + arc;
                let sighting = Sighting {
                    shells: flight
                        .contains(&frame)
                        .then_some(shell)
                        .into_iter()
                        .collect(),
                    target: Some(TARGET),
                };
                scene.advance(STEP, &sighting, &terrain, (home(), ASPECT))
            })
            .collect()
    }

    #[test]
    fn every_scene_ends_back_on_the_tripod() {
        for angle in Angle::ALL {
            let views = play(scene(angle), 12..48);
            let last = views.last().expect("a scene has views");

            assert!(views.len() < 100, "{angle:?} goes on for too long");
            assert!(last.eye.distance(home().eye) < 3.0, "{angle:?}");
        }
    }

    #[test]
    fn scene_without_a_shell_gives_up() {
        assert!(play(scene(Angle::Target), 0..0).len() < 60);
    }

    #[test]
    fn camera_at_the_target_faces_the_shooter() {
        let view = scene(Angle::Target).opening;
        let gaze = (view.target - view.eye).normalize();

        assert!(gaze.dot((SHOOTER - view.eye).normalize()) > 0.8);
        assert!(gaze.dot((TARGET - view.eye).normalize()) > 0.7);
    }

    #[test]
    fn camera_keeps_up_with_the_shell() {
        let views = play(scene(Angle::Follow), 12..48);

        assert!(views[25].target.x < views[35].target.x);
        assert!(views[45].eye.distance(TARGET) < 20.0);
    }

    #[test]
    fn every_scene_shows_the_tank_when_it_is_hit() {
        for angle in Angle::ALL {
            for landing in [18, 36, 60] {
                let seconds = (landing - 12) as f32 * STEP;
                if !angle.suits(seconds) {
                    continue;
                }
                let views = play(scene(angle), 12..landing);
                // A scene that is over by then leaves the view of the whole set.
                for view in views.iter().skip(landing - 1).take(12) {
                    assert!(view.shows(TARGET, ASPECT), "{angle:?} after {seconds} s");
                }
            }
        }
    }

    #[test]
    fn short_flights_are_not_filmed_at_the_shooter() {
        assert!(!Angle::Shooter.suits(1.0));
        assert!(Angle::Shooter.suits(3.0));
        assert!(Angle::Follow.suits(0.2));
    }
}
