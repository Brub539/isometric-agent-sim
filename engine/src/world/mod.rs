//! The island: land, water, weather, plants and animals.

use crate::columns::table;

pub mod animals;
pub mod climate;
pub mod hunting;
pub mod plants;
pub mod relief;
pub mod rivers;
pub mod soil;
pub mod sunlight;
pub mod terrain;

table! {
    /// What changes on the ground, one row a tile. A tile is `y * width + x`.
    Tiles {
        /// Fresh water stands or runs here now.
        wet: bool = false,
        moist: f64 = 0.0,
        rich: f64 = 0.0,
        grass: f64 = 0.0,
        plant_at: i32 = -1,
        /// Food that lies here: its look or -1, biomass, poison and bitterness.
        pile_look: i8 = -1,
        pile: f64 = 0.0,
        pile_toxin: f64 = 0.0,
        pile_bitter: f64 = 0.0,
        /// Ticks that a fire here still burns.
        fire: i32 = 0,
    }
}

table! {
    /// One row for every plant. An empty one has no biomass.
    Plants {
        tile: u32 = 0,
        look: u8 = 0,
        biomass: f64 = 0.0,
        /// How well it has been tended of late, from 0 to 1. A tended plant grows larger.
        care: f64 = 0.0,
        toxin: f64 = 0.0,
        bitter: f64 = 0.0,
    }
}

table! {
    /// One row for every animal. One with no food left is dead.
    Animals {
        x: f64 = 0.0,
        y: f64 = 0.0,
        kind: u8 = 0,
        food: f64 = 0.0,
        hurt: f64 = 0.0,
        /// Next to an average animal of its kind; both are inherited.
        speed: f64 = 1.0,
        sight: f64 = 1.0,
        mode: u8 = 0,
        clock: i32 = 0,
        /// Ticks until it can bite again.
        pause: i32 = 0,
        /// Whom it runs after or from: a forager's row, or -2 - the row of an animal.
        prey: i32 = -1,
        heading: u8 = 1,
    }
}
