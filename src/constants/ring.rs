//! The wall around the center of a village. All numbers are proposals.

use super::land::YEAR;

/// Loads of a piece at first, when it is a fence of woven sticks that has to be climbed, and in the
/// end, when it hides a person and nobody jumps over it. So one load closes two squares, and the
/// whole wall takes some 40 loads, as much wood as six halls.
pub const RING_BEGUN: f64 = 0.5;
pub const RING_LOADS: f64 = 1.5;
/// What a piece may lack before somebody mends it, and how much of a door has to be there.
pub const RING_WORN: f64 = 0.9;
pub const RING_DOOR: f64 = 0.5;
/// Share of WOOD_ROTS and STONE_WEARS that is left for the wall of a village. Those were meant as 5
/// years and 50, when a year had 1,200 ticks. It has 4,800 now, and a wall was gone after one
/// winter. Fences of families fall as fast as before: when they lasted longer, about 5% fewer
/// people lived.
pub const WEARS_BY_YEARS: f64 = 1200.0 / YEAR as f64;
/// Blows at the doors of a village by strangers, and thefts by them, after which it begins a wall.
/// Half of them are forgotten in so many days.
pub const HARMED_ENOUGH: f64 = 6.0;
pub const HARM_FADES: f64 = 2.0;
/// Quarters that a wall can go around by itself. Whoever wants outposts or a longer wall adds to
/// `Ring::around`.
pub const RING_MOST: usize = 6;
/// Loads for it that are on offer at a time at most, and grown people of the village for each.
pub const RING_AT_ONCE: i32 = 6;
pub const GROWN_A_LOAD: i32 = 4;
/// What a square of it is, by `World::ring_at`: nothing, a plain piece, or a gate.
pub const NO_RING: u8 = 0;
pub const RING_WALL: u8 = 1;
pub const RING_GATE: u8 = 2;
