//! The center of a village: one building made of parts that join side by side, and later above and below each other. How
//! many homes a village may have, where its work is given out and from where it is run hang on it. This is the one
//! table of its parts; what they cost and give are lines of FACTS, which the page can change.
//!
//! It has a whole quarter of the plan to itself: three bays across and two deep, each of 2 by 2 squares. A part takes a
//! bay, the hall two. Parts can lie on floors: 0 is the ground, 1 and more above it, -1 and less below.

use super::cores::*;

/// A part, by its number in PARTS_OF_CENTER.
pub struct Module {
    pub name: &'static str,
    /// Bays that it takes side by side.
    pub bays: i8,
    /// The lowest and the highest floor that it can lie on.
    pub floors: [i8; 2],
    /// Lines of FACTS: loads of wood, loads of stone, barrels, and how many more homes it is good for.
    pub wood: usize,
    pub stone: Option<usize>,
    pub barrels: Option<usize>,
    pub homes: usize,
    /// How hard it is to get at what is hidden there: the village core lies in the safest room that stands.
    pub safe: i8,
}

const fn part(
    name: &'static str,
    bays: i8,
    floors: [i8; 2],
    facts: [usize; 2],
    stone: Option<usize>,
    barrels: Option<usize>,
    safe: i8,
) -> Module {
    Module { name, bays, floors, wood: facts[0], stone, barrels, homes: facts[1], safe }
}

pub const PARTS_OF_CENTER: [Module; 8] = [
    part("Hall", 2, [0, 0], [HALL_WOOD, HALL_HOMES], Some(HALL_STONE), None, 0),
    part("Stewards' room", 1, [0, 0], [OFFICE_WOOD, OFFICE_HOMES], None, None, 3),
    part(
        "Storeroom",
        1,
        [0, 0],
        [STOREROOM_WOOD, STOREROOM_HOMES],
        None,
        Some(STOREROOM_BARRELS),
        2,
    ),
    part("Workshop", 1, [0, 0], [WORKSHOP_WOOD, WORKSHOP_HOMES], Some(WORKSHOP_STONE), None, 1),
    part("Cellar", 1, [-1, -1], [CELLAR_WOOD, CELLAR_HOMES], Some(CELLAR_STONE), None, 5),
    part("Sleeping loft", 1, [1, 1], [LOFT_WOOD, LOFT_HOMES], None, None, 1),
    part("Tower", 1, [1, 2], [WATCH_WOOD, WATCH_HOMES], None, None, 2),
    part("Vault", 1, [-2, -2], [VAULT_WOOD, VAULT_HOMES], Some(VAULT_STONE), None, 8),
];
/// Where people ask for work.
pub const HALL: u8 = 0;
/// Where those who run the village sit.
pub const OFFICE: u8 = 1;
pub const STOREROOM: u8 = 2;
pub const WORKSHOP: u8 = 3;
/// Dug under one of the rooms: what is in the store keeps there.
pub const CELLAR: u8 = 4;
/// Over one of the rooms: whoever of the village has no home finds a bed there.
pub const LOFT: u8 = 5;
/// On top of a room or of the loft: from there somebody looks out, as from a watchtower.
pub const WATCH: u8 = 6;
/// Under the cellar, with one way in: nothing that a village has lies safer.
pub const VAULT: u8 = 7;
/// What nothing is built upon: the hall is open up to its roof, and the tower to the sky.
pub const OPEN_ABOVE: [u8; 2] = [HALL, WATCH];

/// What the walls of a part are made of. First of wood; later its village can have them changed, and lives on in it meanwhile.
pub const OF_WOOD: u8 = 0;
pub const TO_STONE: u8 = 1;
pub const OF_STONE: u8 = 2;
/// The share of its wood that a part of stone still needs.
pub const WOOD_LEFT: f64 = 0.5;

/// Squares along a bay, and bays across and deep.
pub const BAY: i32 = 2;
pub const BAYS: [i32; 2] = [3, 2];
/// Levels that two bays beside each other may differ by: a few steps lead from one to the other.
pub const STEPS_BETWEEN: i32 = 1;
/// Tiles around its store within which a village sets ground aside for its center, and what makes one quarter worse than
/// another, in tiles that it lies further off: each bay that can't be built on, a green, and fields.
pub const CENTER_WITHIN: i32 = 15;
pub const A_BAY_LESS: f64 = 3.0;
pub const ON_THE_GREEN: f64 = 6.0;
pub const ON_FIELDS: f64 = 2.0;

/// Homes short of what a village may have at which it goes on building at its center.
pub const SOON_FULL: usize = 2;
/// How much use a part has to be before a village that has room for its homes adds it: see `World::use_of_part`. And the
/// grown people from which on it has its walls in stone.
pub const OF_REAL_USE: f64 = 0.8;
pub const STONE_FROM: i32 = 25;
/// What may still be missing of its loads when a part is finished: wood weathers while it is built.
pub const NEARLY_DONE: f64 = 0.5;
/// How much of a part may be gone before it falls: the last that was built goes first.
pub const PART_FALLS: f64 = 0.7;
/// Hands that are asked for at a time at least, and grown people of the village for each.
pub const BUILD_CENTER: i32 = 4;
pub const GROWN_A_HAND: i32 = 5;
/// Days after which a hall is given up that was staked out and that nobody has brought anything to.
pub const STAKES_LAST: i32 = 3;

/// Tiles from the store within which a home counts for a village whose people live around it.
pub const COUNTS_WITHIN: i32 = 18;
/// Tiles from the door from which one hears what is said in the hall.
pub const WITHIN_HEARING: f64 = 1.5;
/// Loads that a center has to have lost before it is mended.
pub const MEND_FROM: f64 = 1.0;
/// Ticks until everybody in a village has heard of a new piece of work, with a hall and without.
pub const WORD_TAKES: i32 = 5;
pub const WORD_TAKES_ALONE: i32 = 15;
/// Ticks after which somebody without work asks again in the hall, and tiles from which one goes there for it.
pub const LOOKS_IN_AGAIN: i32 = 400;
pub const ASKS_FROM: i32 = 12;
/// Trades that bring food into the store, and how many times more a village with a low store asks for them in its hall.
pub const BRINGS_FOOD: [usize; 3] =
    [super::goals::FIELDWORK, super::goals::HUNTING, super::goals::HAULING];
pub const FOOD_FIRST: f64 = 4.0;
/// Tiles from which somebody without a home comes to the loft to sleep.
pub const BED_WITHIN: f64 = 20.0;
/// How full somebody is, from 0 to 1, who goes to the hall to ask.
pub const ASKS_FED: f64 = 0.7;
/// Stewards beside the first for whom there is a seat in the stewards' room, and grown people for each of them.
pub const DEPUTIES: usize = 2;
pub const GROWN_A_STEWARD: i32 = 10;
/// People in a hut from whom on the village has a house made of it, and loads for that on offer at a time.
pub const A_LARGE_FAMILY: i32 = 3;
pub const LOADS_AT_ONCE: f64 = 4.0;
/// Pieces of work more that can be on offer at a time with a hall, and for each steward who is at work.
pub const HALL_BOARD: usize = 1;
pub const STEWARDS_BOARD: usize = 1;
