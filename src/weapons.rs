//! # Weapons
//!
//! What a tank can fire, and what happens where it lands.

use crate::sculpt::Paint;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    #[default]
    Pellet,
    Lump,
    Splitter,
    Roller,
    Digger,
    Blob,
    Claboom,
}

/// How a shell behaves on its way to the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Behaviour {
    /// Bursts on the first thing it touches.
    Burst,
    /// Falls apart into this many pellets at the top of its flight.
    Split(u32),
    /// Rolls downhill until it meets a tank or stops.
    Roll,
    /// Tunnels through the clay before it bursts.
    Dig,
    /// Leaves clay behind instead of taking it away.
    Heap,
}

impl Weapon {
    pub const ALL: [Self; 7] = [
        Self::Pellet,
        Self::Lump,
        Self::Splitter,
        Self::Roller,
        Self::Digger,
        Self::Blob,
        Self::Claboom,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pellet => "Pellet",
            Self::Lump => "Big lump",
            Self::Splitter => "Splitter",
            Self::Roller => "Roller",
            Self::Digger => "Digger",
            Self::Blob => "Mud pie",
            Self::Claboom => "Claboom",
        }
    }

    /// Shots per round; `None` never runs out.
    pub const fn supply(self) -> Option<u32> {
        match self {
            Self::Pellet => None,
            Self::Lump => Some(3),
            Self::Splitter | Self::Roller | Self::Digger | Self::Blob => Some(2),
            Self::Claboom => Some(1),
        }
    }

    pub const fn behaviour(self) -> Behaviour {
        match self {
            Self::Pellet | Self::Lump | Self::Claboom => Behaviour::Burst,
            Self::Splitter => Behaviour::Split(5),
            Self::Roller => Behaviour::Roll,
            Self::Digger => Behaviour::Dig,
            Self::Blob => Behaviour::Heap,
        }
    }

    /// Size of the hole, or of the heap.
    pub const fn blast_radius(self) -> f32 {
        match self {
            Self::Pellet => 1.3,
            Self::Splitter => 1.1,
            Self::Digger => 1.5,
            Self::Roller => 1.7,
            Self::Blob => 2.0,
            Self::Lump => 2.2,
            Self::Claboom => 3.9,
        }
    }

    /// Damage of a direct hit, on a tank with 100 health.
    pub const fn damage(self) -> f32 {
        match self {
            Self::Pellet => 38.0,
            Self::Splitter => 26.0,
            Self::Digger => 45.0,
            Self::Roller => 50.0,
            Self::Blob => 0.0,
            Self::Lump => 60.0,
            Self::Claboom => 95.0,
        }
    }

    /// Radius of the shell itself.
    pub const fn shell_radius(self) -> f32 {
        match self {
            Self::Pellet | Self::Splitter | Self::Digger => 0.24,
            Self::Lump | Self::Roller | Self::Blob => 0.34,
            Self::Claboom => 0.46,
        }
    }

    pub const fn paint(self) -> Paint {
        match self {
            Self::Pellet => Paint::Black,
            Self::Lump => Paint::Plum,
            Self::Splitter => Paint::Yellow,
            Self::Roller => Paint::Teal,
            Self::Digger => Paint::Slate,
            Self::Blob => Paint::Terracotta,
            Self::Claboom => Paint::Red,
        }
    }
}
