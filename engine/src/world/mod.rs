//! The island: land, water, weather, plants and animals.


use crate::columns::table;
use crate::settings::LOOKS;

pub mod animals;
pub mod climate;
pub mod nature;
pub mod plants;
pub mod soil;
pub mod sunlight;
pub mod terrain;

table! {
    /// What changes on the ground, one row a tile. A tile is `y * width + x`.
    Tiles {
        wet: bool = false,
        moist: f64 = 0.0,
        rich: f64 = 0.0,
        burning: i8 = 0,
        scorched: u8 = 0,
        plant_at: i32 = -1,
        pile_look: i8 = -1,
        pile: f64 = 0.0,
        pile_quality: f64 = 0.0,
        track_look: i8 = -1,
        track_tick: i32 = 0,
        hearth: i32 = 0,
        shelter: f64 = 0.0,
    }
}

table! {
    /// One row for every plant there can be. An empty one has x = -1.
    Plants {
        x: i32 = -1,
        y: i32 = 0,
        look: u8 = 0,
        biomass: f64 = 0.0,
    }
}

/// How many plants of each look there are, and which rows are empty.
pub struct Sown {
    pub count: [i32; LOOKS],
    /// One bit a row.
    pub free: Vec<u64>,
}

impl Sown {
    pub fn new(plants: usize) -> Self {
        let word = |k: usize| if plants - k * 64 >= 64 { u64::MAX } else { (1 << (plants - k * 64)) - 1 };
        Sown { count: [0; LOOKS], free: (0..plants.div_ceil(64)).map(word).collect() }
    }
}

table! {
    /// One row for every animal there can be. One with no food left is dead.
    Animals {
        x: f64 = 0.0,
        y: f64 = 0.0,
        kind: u8 = 0,
        food: f64 = 0.0,
        hurt: f64 = 0.0,
        mode: u8 = 0,
        clock: i32 = 0,
        /// Ticks until it can bite again.
        pause: i32 = 0,
        prey: i32 = 0,
        heading: u8 = 0,
        cry: bool = false,
    }
}
