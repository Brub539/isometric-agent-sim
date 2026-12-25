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
/// What a blow of a reference body with bare hands takes from a door. A sound one withstands 1 in a
/// hut and 1.5 in a house.
pub const BREAKS: f64 = 0.08;
/// What a bar adds to a door, and the loads of wood that takes.
pub const BAR: f64 = 1.0;
pub const BAR_WOOD: f64 = 4.0;
/// Ticks for which a blow on a door is news, and tiles from which the household hears it.
pub const ALARM: i32 = 20;
pub const EARSHOT: f64 = 20.0;
/// Loads of wood that fit by the wall. Each feeds a fire once.
pub const WOODPILE: f64 = 10.0;
/// Strength that a fire beside it burns off a home in a tick.
pub const WALLS_BURN: f64 = 0.02;
/// Biomass that is enough for a winter.
pub const LARDER: f64 = 10.0;
