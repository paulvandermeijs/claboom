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
}

impl Range<'_> {
    /// The tank that `weapon` hits directly when it is fired like this.
    ///
    /// What a shell does after it touches the ground is not foreseen.
    pub fn direct_hit(&self, weapon: Weapon, (position, velocity): (Vec3, Vec3)) -> Option<Entity> {
        let radius = weapon.shell_radius();
        let Behaviour::Split(count) = weapon.behaviour() else {
            return self.fly((position, velocity), radius).tank;
        };
        let (position, velocity) = self.climb(position, velocity);

        shell::fan(count, position, velocity).find_map(|part| self.fly(part, radius).tank)
    }

    /// Follows a shell until it touches something.
    pub fn fly(&self, (mut position, mut velocity): (Vec3, Vec3), radius: f32) -> Landing {
        for _ in 0..LONGEST_FLIGHT {
            self.step(&mut position, &mut velocity);
            let is_touching = |tank: &Vec3| tank.distance(position) < BODY_RADIUS + radius;
            let tank = self.tanks.iter().find(|(_, tank)| is_touching(tank));
            if let Some((tank, _)) = tank {
                return Landing {
                    position,
                    tank: Some(*tank),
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
        }
    }

    /// Follows a shell to the top of its flight.
    fn climb(&self, mut position: Vec3, mut velocity: Vec3) -> (Vec3, Vec3) {
        while velocity.y > 0.0 {
            self.step(&mut position, &mut velocity);
        }

        (position, velocity)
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

        assert_eq!(range.direct_hit(Weapon::Pellet, start), None);

        let landing = range.fly(start, Weapon::Pellet.shell_radius()).position;
        range.tanks.push((Entity::PLACEHOLDER, landing + Vec3::Y));
        assert_eq!(
            range.direct_hit(Weapon::Pellet, start),
            Some(Entity::PLACEHOLDER)
        );
    }

    #[test]
    fn one_part_of_a_splitter_is_enough_for_a_hit() {
        let terrain = Terrain::new(Theme::Meadow, 1);
        let start = (Vec3::new(0.0, 16.0, 0.0), Vec3::Y);
        let mut range = range(&terrain, 0.0);
        let radius = Weapon::Splitter.shell_radius();
        let (position, velocity) = range.climb(start.0, start.1);
        let part = shell::fan(5, position, velocity)
            .last()
            .expect("five parts");
        let landing = range.fly(part, radius).position;
        range.tanks.push((Entity::PLACEHOLDER, landing));

        assert!(range.direct_hit(Weapon::Splitter, start).is_some());
        assert!(range.direct_hit(Weapon::Pellet, start).is_none());
    }
}
