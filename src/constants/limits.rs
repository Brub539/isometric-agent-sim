//! How many people fit in or on a thing at once. This is the one table of limits: to change one, change its
//! number. All of them are chosen, from the squares that a thing takes and from what was counted.
//!
//! A grown body is about a third of a tile wide, so four stand on a tile without touching and two can work there.
//! Small children (below WORKS_FROM) always fit in with their own and take up nobody's place.

pub struct Limit {
    pub name: &'static str,
    /// The most people at once.
    pub most: u8,
}

const fn at_most(most: u8, name: &'static str) -> Limit {
    Limit { name, most }
}

pub const LIMITS: [Limit; USES] = [
    at_most(3, "In a windbreak"),
    at_most(5, "In a hut"),
    at_most(12, "In a house"),
    at_most(4, "In a store"),
    at_most(2, "On one bed of a field"),
    at_most(6, "On a whole field"),
    at_most(2, "At a wild plant"),
    at_most(2, "At food on the ground"),
    at_most(2, "Cutting the trees of a square"),
    at_most(2, "Cutting stone at one place"),
    at_most(2, "Digging ore at one vein"),
    at_most(2, "Building a windbreak or hut"),
    at_most(4, "Building a house"),
    at_most(2, "Raising a piece of wall"),
    at_most(2, "Drinking at one square of shore"),
    at_most(8, "Around a fire"),
    at_most(3, "In a granary"),
    at_most(2, "At a charcoal pit"),
    at_most(3, "In a smithy"),
    at_most(2, "On a watchtower"),
    at_most(16, "In a village center"),
];
pub const USES: usize = 21;
pub const IN_WINDBREAK: usize = 0;
pub const IN_HUT: usize = 1;
pub const IN_HOUSE: usize = 2;
pub const IN_STORE: usize = 3;
pub const AT_BED: usize = 4;
pub const AT_FIELD: usize = 5;
pub const AT_PLANT: usize = 6;
pub const AT_FOOD: usize = 7;
pub const AT_TREES: usize = 8;
pub const AT_ROCK: usize = 9;
pub const AT_ORE: usize = 10;
pub const AT_HUT_SITE: usize = 11;
pub const AT_HOUSE_SITE: usize = 12;
pub const AT_WALL: usize = 13;
pub const AT_SHORE: usize = 14;
pub const AT_FIRE: usize = 15;
/// And from here on in the core buildings, in the order of CORES.
pub const IN_CORES: usize = 16;

/// The same for what is planned: how many inside, and how many at work, in the order of SIZES from PLANNED on without CORES.
/// Nobody uses these buildings yet. Whoever makes one usable moves its numbers up into LIMITS.
pub const PLANNED_LIMITS: [(&str, u8, u8); 8] = [
    ("Workshop", 4, 3),
    ("Smokehouse", 1, 1),
    ("Stable", 3, 2),
    ("Well", 0, 2),
    ("Mill", 3, 2),
    ("Outpost", 3, 2),
    ("Market", 20, 6),
    ("Burial mound", 0, 4),
];

/// While grain is ripe so many can work on one bed and on a whole field, if there is a harvest.
pub const REAPERS_ON_A_BED: u8 = 4;
pub const REAPERS_ON_A_FIELD: u8 = 16;

/// So many more of a household come in out of the cold when its home is full: nobody is left outside to freeze.
pub const FROM_THE_COLD: usize = 3;
/// The warmth of a body below which it counts as coming in out of the cold also by day, C.
pub const COLD_COMES_IN: f64 = 36.2;
/// Tiles from which on a place is kept for whoever is on the way there, and ticks for which it stays kept when nothing
/// more is heard of them.
pub const KEPT_FROM: i32 = 4;
pub const KEPT_FOR: i32 = 3;
/// Ticks for which somebody waits its turn at the water.
pub const WAITS_FOR_ITS_TURN: i32 = 12;
/// Whoever is worse off than this takes water or food wherever it is, full or not: shares of what the body holds.
pub const DYING_OF_THIRST: f64 = 0.25;
pub const DYING_OF_HUNGER: f64 = 0.15;
/// Tiles around a full place in which one looks for another like it.
pub const LOOKS_AROUND: i32 = 4;

/// Half the width of a grown body, in tiles, as the page draws it.
pub const GIRTH: f64 = 0.17;
/// How many times as much room somebody takes who lies asleep.
pub const STRETCHED_OUT: f64 = 1.6;
/// Tiles that a body shifts in a tick to its own spot, or out of the way of others.
pub const SHUFFLES: f64 = 0.08;
/// Tiles from the hearth to those who sit around it.
pub const RING: f64 = 0.85;
/// Where on a tile whoever has the first, second, third and fourth place stands: tiles from its middle.
pub const SPOTS: [(f64, f64); 4] = [(-0.27, 0.12), (0.27, -0.12), (0.12, 0.3), (-0.12, -0.3)];
/// And in front of a building that is going up, just outside its round wall.
pub const CORNERS: [(f64, f64); 4] = [(-0.42, 0.42), (0.42, 0.42), (0.42, -0.42), (-0.42, -0.42)];
