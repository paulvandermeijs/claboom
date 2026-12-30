//! # Players
//!
//! Who is playing, what they have left to fire and how they are doing.

use bevy::prelude::*;

use crate::{sculpt::Paint, weapons::Weapon};

pub const MAX_PLAYERS: usize = 5;

const NAMES: [&str; MAX_PLAYERS] = ["You", "Bluebell", "Mustard", "Grape", "Minty"];
const PAINTS: [Paint; MAX_PLAYERS] = [
    Paint::Red,
    Paint::Blue,
    Paint::Yellow,
    Paint::Violet,
    Paint::Teal,
];

/// Who decides where a tank aims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brain {
    Human,
    Computer,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub paint: Paint,
    pub brain: Brain,
    pub score: u32,
    pub weapon: Weapon,
    supplies: [Option<u32>; Weapon::ALL.len()],
}

impl Player {
    fn new(index: usize, brain: Brain, humans: usize) -> Self {
        let is_only_human = humans == 1;
        let name = match brain {
            Brain::Human if !is_only_human => format!("Player {}", index + 1),
            _ => NAMES[index].to_string(),
        };

        Self {
            name,
            paint: PAINTS[index],
            brain,
            score: 0,
            weapon: Weapon::default(),
            supplies: Weapon::ALL.map(Weapon::supply),
        }
    }

    /// Shots left for a weapon; `None` never runs out.
    pub fn supply(&self, weapon: Weapon) -> Option<u32> {
        self.supplies[weapon as usize]
    }

    pub fn can_fire(&self, weapon: Weapon) -> bool {
        self.supply(weapon) != Some(0)
    }

    /// Takes one shot from the supply and falls back to pellets when the
    /// weapon has run out.
    pub fn use_weapon(&mut self) -> Weapon {
        let weapon = self.weapon;
        if let Some(left) = &mut self.supplies[weapon as usize] {
            *left = left.saturating_sub(1);
        }
        if !self.can_fire(weapon) {
            self.weapon = Weapon::default();
        }

        weapon
    }

    /// Selects a weapon, unless it has run out.
    pub fn select_weapon(&mut self, weapon: Weapon) {
        if self.can_fire(weapon) {
            self.weapon = weapon;
        }
    }

    /// Selects the next weapon that still has a shot, `step` places along.
    pub fn cycle_weapon(&mut self, step: isize) {
        let count = Weapon::ALL.len() as isize;
        let mut index = self.weapon as isize;
        loop {
            index = (index + step).rem_euclid(count);
            let weapon = Weapon::ALL[index as usize];
            if self.can_fire(weapon) {
                self.weapon = weapon;
                return;
            }
        }
    }
}

/// Everyone in the current game, in the order they were set up.
#[derive(Resource, Default)]
pub struct Players(pub Vec<Player>);

impl Players {
    pub fn new(humans: usize, computers: usize) -> Self {
        let brains = std::iter::repeat_n(Brain::Human, humans)
            .chain(std::iter::repeat_n(Brain::Computer, computers));
        let players = brains
            .take(MAX_PLAYERS)
            .enumerate()
            .map(|(index, brain)| Player::new(index, brain, humans))
            .collect();

        Self(players)
    }

    /// Fills up everyone's supplies for a new round.
    pub fn restock(&mut self) {
        for player in &mut self.0 {
            player.supplies = Weapon::ALL.map(Weapon::supply);
            player.weapon = Weapon::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limited_weapon_runs_out_and_falls_back_to_pellets() {
        let mut players = Players::new(1, 0);
        let player = &mut players.0[0];
        player.weapon = Weapon::Claboom;

        assert_eq!(player.use_weapon(), Weapon::Claboom);

        assert!(!player.can_fire(Weapon::Claboom));
        assert_eq!(player.weapon, Weapon::Pellet);
    }

    #[test]
    fn cycling_skips_empty_weapons() {
        let mut players = Players::new(1, 0);
        let player = &mut players.0[0];
        player.weapon = Weapon::Claboom;
        player.use_weapon();

        player.cycle_weapon(-1);

        assert_eq!(player.weapon, Weapon::Blob);
    }

    #[test]
    fn restock_returns_every_shot() {
        let mut players = Players::new(2, 1);
        players.0[1].weapon = Weapon::Claboom;
        players.0[1].use_weapon();

        players.restock();

        assert!(players.0[1].can_fire(Weapon::Claboom));
    }
}
