//! What a village needs to move on to its next stage. This is the one table of it; what each stage opens stands with the steps
//! themselves (`from` in planners.rs), and so does how many of them a village can have. A village moves on with enough grown people,
//! a hall with enough rooms, and enough steps that it has taken: half of the places for them that it has at the stage before. A stage is never lost. No limit hangs on a stage by itself:
//! fields, pens, homes and walls grow with the steps for them, see earned.rs. All numbers are proposals and can be
//! changed on a running island with `World::set_ask`.

use super::stages::N_STAGES;

pub struct Rise {
    pub name: &'static str,
    /// What it takes to get there, in the order of ASKS.
    pub asks: [f64; N_ASKS],
}

const fn rise(name: &'static str, asks: [f64; N_ASKS]) -> Rise {
    Rise { name, asks }
}

pub const N_ASKS: usize = 4;
pub const ASKS: [&str; N_ASKS] =
    ["Grown people", "Hall and its rooms", "Of them in stone", "Steps that it has taken"];
pub const ASKS_GROWN: usize = 0;
pub const ASKS_ROOMS: usize = 1;
pub const ASKS_STONE: usize = 2;
pub const ASKS_STEPS: usize = 3;

pub const GROWTH_STAGES: [Rise; N_STAGES] = [
    rise("Camp", [0.0, 0.0, 0.0, 0.0]),
    rise("Hamlet", [8.0, 0.0, 0.0, 0.0]),
    rise("Village", [12.0, 1.0, 0.0, 1.0]),
    rise("Large village", [25.0, 2.0, 0.0, 2.0]),
    rise("Town", [50.0, 3.0, 0.0, 3.0]),
    rise("City", [100.0, 3.0, 2.0, 3.0]),
];

/// The stage from which on the walls of a center can be of stone.
pub const STONE_WALLS_FROM: i32 = 3;
/// Ticks between two looks at it.
pub const RISES_EVERY: i32 = 100;
