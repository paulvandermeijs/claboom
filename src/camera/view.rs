//! # Views
//!
//! Where a camera stands, and what is on screen from there.

use bevy::prelude::*;

/// From the middle of a tank to the tip of its barrel, roughly.
const TANK_SIZE: f32 = 1.4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    /// Vertical field of view in radians.
    pub fov: f32,
}

impl View {
    pub fn new(eye: Vec3, target: Vec3, degrees: f32) -> Self {
        Self {
            eye,
            target,
            fov: degrees.to_radians(),
        }
    }

    pub fn blend(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);

        Self {
            eye: self.eye.lerp(other.eye, t),
            target: self.target.lerp(other.target, t),
            fov: self.fov + (other.fov - self.fov) * t,
        }
    }

    /// Turns the camera just far enough to show a whole tank at `subject`.
    pub fn keep_in_frame(self, subject: Vec3, aspect: f32) -> Self {
        (0..=50)
            .map(|step| Self {
                target: self.target.lerp(subject, step as f32 / 50.0),
                ..self
            })
            .find(|view| view.shows(subject, aspect))
            .unwrap_or(Self {
                target: subject,
                ..self
            })
    }

    /// Whether a tank at `subject` is on screen, clear of the scores on top.
    pub fn shows(self, subject: Vec3, aspect: f32) -> bool {
        let forward = (self.target - self.eye).normalize_or(Vec3::NEG_Z);
        let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(forward);
        let offset = subject - self.eye;
        let half_height = offset.dot(forward) * (self.fov * 0.5).tan();
        let across = offset.dot(right).abs() + TANK_SIZE;
        let above = offset.dot(up) + TANK_SIZE;
        let below = TANK_SIZE - offset.dot(up);

        across < half_height * aspect * 0.95
            && above < half_height * 0.75
            && below < half_height * 0.95
    }

    /// Opens up on a screen that is too narrow for the scene.
    pub fn fit(self, aspect: f32) -> Self {
        let widen = (1.5 / aspect).max(1.0);

        Self {
            fov: 2.0 * ((self.fov * 0.5).tan() * widen).atan(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_turns_to_a_tank_that_is_out_of_frame() {
        let view = View::new(Vec3::new(0.0, 0.0, 10.0), Vec3::X * 9.0, 40.0);
        let subject = Vec3::new(-4.0, -3.0, 0.0);

        assert!(!view.shows(subject, 1.5));
        assert!(view.keep_in_frame(subject, 1.5).shows(subject, 1.5));
    }
}
