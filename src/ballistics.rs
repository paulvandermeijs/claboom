//! # Ballistics
//!
//! Works out where a shell comes down before it is fired.

use bevy::prelude::*;

use crate::{
    physics::{BODY_RADIUS, GRAVITY, TIME_STEP},
    shell,
    terrain::{HALF_WIDTH, Terrain},
    weapons::{Behaviour, Weapon},
};

/// No shell stays in the air longer than this many steps.
const LONGEST_FLIGHT: u32 = 900;

/// The world a shell flies through.
pub struct Range<'a> {
    pub wind: f32,
    pub terrain: &'a Terrain,
    /// Tanks that can stop a shell, and where they are.
    pub tanks: Vec<(Entity, Vec3)>,
}

/// The end of a flight.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub position: Vec3,
    /// The tank that was hit, if the shell did not land next to it.
    pub tank: Option<Entity>,
    /// How long the flight took.
    pub seconds: f32,
}

/// A shell that is going to touch a tank.
#[derive(Clone, Copy, Debug)]
pub struct DirectHit {
    pub tank: Entity,
    pub seconds: f32,
}

impl Landing {
    fn direct_hit(self, seconds_before: f32) -> Option<DirectHit> {
        let seconds = seconds_before + self.seconds;

        self.tank.map(|tank| DirectHit { tank, seconds })
    }
}

impl Range<'_> {
    /// The tank that `weapon` hits directly when it is fired like this.
    ///
    /// What a shell does after it touches the ground is not foreseen.
    pub fn direct_hit(
        &self,
        weapon: Weapon,
        (position, velocity): (Vec3, Vec3),
    ) -> Option<DirectHit> {
        let radius = weapon.shell_radius();
        let Behaviour::Split(count) = weapon.behaviour() else {
            return self.fly((position, velocity), radius).direct_hit(0.0);
        };
        let (position, velocity, climb) = self.climb(position, velocity);

        shell::fan(count, position, velocity)
            .find_map(|part| self.fly(part, radius).direct_hit(climb))
    }

    /// Follows a shell until it touches something.
    pub fn fly(&self, (mut position, mut velocity): (Vec3, Vec3), radius: f32) -> Landing {
        let mut steps = 0;
        while steps < LONGEST_FLIGHT {
            steps += 1;
            self.step(&mut position, &mut velocity);
            let is_touching = |tank: &Vec3| tank.distance(position) < BODY_RADIUS + radius;
            let tank = self.tanks.iter().find(|(_, tank)| is_touching(tank));
            if let Some((tank, _)) = tank {
                return Landing {
                    position,
                    tank: Some(*tank),
                    seconds: steps as f32 * TIME_STEP,
                };
            }
            let is_outside = position.x.abs() > HALF_WIDTH + 1.0 || position.y < 0.0;
            if is_outside || self.terrain.distance(position) < radius {
                break;
            }
        }

        Landing {
            position,
            tank: None,
            seconds: steps as f32 * TIME_STEP,
        }
    }

    /// Follows a shell to the top of its flight, and counts the seconds.
    fn climb(&self, mut position: Vec3, mut velocity: Vec3) -> (Vec3, Vec3, f32) {
        let mut seconds = 0.0;
        while velocity.y > 0.0 {
            self.step(&mut position, &mut velocity);
            seconds += TIME_STEP;
        }

        (position, velocity, seconds)
    }

    /// Moves a shell the way the physics does.
    fn step(&self, position: &mut Vec3, velocity: &mut Vec3) {
        *velocity += Vec3::new(self.wind, -GRAVITY, 0.0) * TIME_STEP;
        *position += *velocity * TIME_STEP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Theme;

    fn range(terrain: &Terrain, wind: f32) -> Range<'_> {
        Range {
            wind,
            terrain,
            tanks: Vec::new(),
        }
    }

    #[test]
    fn shell_drifts_with_the_wind() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let start = (Vec3::new(0.0, 16.0, 0.0), Vec3::Y * 5.0);

        let left = range(&terrain, -4.0).fly(start, 0.3).position;
        let right = range(&terrain, 4.0).fly(start, 0.3).position;

        assert!(left.x < -1.0);
        assert!(right.x > 1.0);
    }

    #[test]
    fn direct_hit_names_the_tank_in_the_way() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let start = (Vec3::new(0.0, 16.0, 0.0), Vec3::Y);
        let mut range = range(&terrain, 0.0);

        assert!(range.direct_hit(Weapon::Pellet, start).is_none());

        let landing = range.fly(start, Weapon::Pellet.shell_radius()).position;
        range.tanks.push((Entity::PLACEHOLDER, landing + Vec3::Y));
        let hit = range.direct_hit(Weapon::Pellet, start).expect("a hit");
        assert_eq!(hit.tank, Entity::PLACEHOLDER);
        assert!((0.5..3.0).contains(&hit.seconds));
    }

    #[test]
    fn one_part_of_a_splitter_is_enough_for_a_hit() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let start = (Vec3::new(0.0, 16.0, 0.0), Vec3::Y);
        let mut range = range(&terrain, 0.0);
        let radius = Weapon::Splitter.shell_radius();
        let (position, velocity, _) = range.climb(start.0, start.1);
        let part = shell::fan(5, position, velocity)
            .last()
            .expect("five parts");
        let landing = range.fly(part, radius).position;
        range.tanks.push((Entity::PLACEHOLDER, landing));

        assert!(range.direct_hit(Weapon::Splitter, start).is_some());
        assert!(range.direct_hit(Weapon::Pellet, start).is_none());
    }
}
