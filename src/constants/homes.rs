//! Homes. One act builds and mends them, and every bit of strength helps at once.

/// Strength of a windbreak, a hut and a house.
pub const HUT: f64 = 2.0;
pub const HOUSE: f64 = 3.0;
/// Strength that a tick of work adds with wood or reeds at hand, and its share without.
pub const BUILDING: f64 = 0.05;
pub const NO_WOOD: f64 = 0.3;
/// Strength lost in a tick, and how many times that in a storm, and beside water in a wet season.
pub const WEAR: f64 = 1.0 / 2500.0;
pub const STORM_WEAR: f64 = 8.0;
pub const FLOOD_WEAR: f64 = 6.0;
/// Rain, next to its long mean, that makes waters rise.
pub const FLOODS_ABOVE: f64 = 1.25;
/// C that each unit of strength keeps out of the cold.
pub const HOME_WARMTH: f64 = 5.0;
/// C that a fire gives on top for each of them, when walls keep its heat in.
pub const HEARTH: f64 = 3.0;
/// Tiles around a home where no other can be begun.
pub const YARD: i32 = 2;
/// People that fit under a windbreak that is just begun, and how many more for each unit of
/// strength.
pub const ROOM: f64 = 2.0;
pub const ROOM_EACH: f64 = 2.0;
/// Share of the rot that each unit of strength keeps away from food under the roof.
pub const KEEPS: f64 = 0.32;
/// Whoever is struck at home and is this badly wounded is out of the door.
pub const DRIVEN_OUT: f64 = 0.4;
/// Strength that a blow of a reference body takes from a home.
pub const BREAKS: f64 = 0.05;
/// Walls of stone go up where there are stones to hand and a tool at least this sharp. They cost so
/// many times the work, and wear and break so much less.
pub const MASON: f64 = 0.5;
pub const STONE_WORK: f64 = 3.0;
pub const STONE_HOLDS: f64 = 5.0;
/// Strength that a fire outside burns off wooden walls in a tick.
pub const WALLS_BURN: f64 = 0.02;

/// Caverns: tiles of land for each, and tiles between two.
pub const LAND_EACH_CAVE: usize = 350;
pub const CAVES_APART: i32 = 8;
/// More people than a home of the same strength that one holds, and the share of the rot that a dry
/// one and a damp one keep away.
pub const CAVE_ROOM: f64 = 6.0;
pub const DRY_KEEPS: f64 = 0.95;
pub const DAMP_KEEPS: f64 = 0.4;
