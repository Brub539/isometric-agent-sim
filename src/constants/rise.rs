//! What a village needs to move on to its next stage, and what each stage opens. This is the one table of it, shared with the
//! planners, who choose among what is open. A village moves on with enough grown people, a hall with enough rooms, and a share of its
//! places for upgrades filled. It has fewer places than there are upgrades, so villages come out different. No limit hangs on a stage
//! by itself: fields, pens, homes and walls grow with the upgrades for them, see earned.rs. All numbers are proposals
//! and can be changed on a running island with `World::set_ask`.

use super::center::*;
use super::planners::*;
use super::stages::N_STAGES;

pub struct Rise {
    pub name: &'static str,
    /// What it takes to get there, in the order of ASKS.
    pub asks: [f64; N_ASKS],
    /// How many upgrades a village can have while it is at this stage: ways that run and rooms beside the hall.
    pub places: i32,
    /// What a village may choose from then on: ways of OPENINGS, and rooms of its center.
    pub ways: &'static [usize],
    pub rooms: &'static [u8],
}

pub const N_ASKS: usize = 4;
pub const ASKS: [&str; N_ASKS] =
    ["Grown people", "Hall and its rooms", "Of them in stone", "Share of its places filled, in %"];
pub const ASKS_GROWN: usize = 0;
pub const ASKS_ROOMS: usize = 1;
pub const ASKS_STONE: usize = 2;
pub const ASKS_SHARE: usize = 3;

pub const GROWTH_STAGES: [Rise; N_STAGES] = [
    Rise { name: "Camp", asks: [0.0, 0.0, 0.0, 0.0], places: 1, ways: &[], rooms: &[] },
    Rise {
        name: "Hamlet",
        asks: [8.0, 0.0, 0.0, 0.0],
        places: 2,
        ways: &[A_GRANARY_WAY, OXEN_WAY, DUNG_WAY],
        rooms: &[OFFICE, STOREROOM],
    },
    Rise {
        name: "Village",
        asks: [12.0, 1.0, 0.0, 50.0],
        places: 4,
        ways: &[
            TOWER_WAY, STONE_WAY, MINE_WAY, IRON_WAY, WATER_WAY, DITCH_WAY, HEALER_WAY, HERBS_WAY,
        ],
        rooms: &[WORKSHOP, LOFT, CELLAR, WATCH],
    },
    Rise { name: "Large village", asks: [25.0, 2.0, 0.0, 50.0], places: 5, ways: &[], rooms: &[VAULT] },
    Rise { name: "Town", asks: [50.0, 3.0, 0.0, 50.0], places: 6, ways: &[], rooms: &[] },
    Rise { name: "City", asks: [100.0, 3.0, 2.0, 50.0], places: 7, ways: &[], rooms: &[] },
];

/// The stage from which on the walls of a center can be of stone.
pub const STONE_WALLS_FROM: i32 = 3;
/// A stage is kept until fewer than this share of its grown people have been there for so many ticks, and then one is lost at a time.
pub const STAGE_KEPT_WITH: f64 = 0.5;
pub const STAGE_KEPT_FOR: i32 = 2 * super::DAY;
/// Ticks between two looks at it.
pub const RISES_EVERY: i32 = 100;
