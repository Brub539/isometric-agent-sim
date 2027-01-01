//! The plan of a village: how homes, fields and lanes lie to each other. Which squares a building takes stands in
//! sizes.rs.
//!
//! All over the island there are lanes, one square wide, and between them quarters of 6 by 4 squares. A quarter holds
//! one sort of thing: two rows of three homes with their doors to the lane and gardens on what is left, or four fields
//! of 3 by 2, or the green of the village with its fire and its stacks of wood and stone. The first thing in it
//! decides which. A pen takes two that lie one behind the other.

/// Squares from one lane to the next, along x and along y.
pub const BLOCK_WIDE: i32 = 7;
pub const BLOCK_DEEP: i32 = 5;
/// Squares of the ground for one home, along either side.
pub const LOT: i32 = 2;

/// What a quarter is for.
pub const WILD: u8 = 0;
pub const HOMES_HERE: u8 = 1;
pub const FIELDS_HERE: u8 = 2;
pub const GREEN: u8 = 3;
/// Set aside by whoever keeps animals, and by whoever buries the first of a village. These stay until they are given up.
pub const PENS: u8 = 4;
pub const GRAVES: u8 = 5;
/// Kept for the center of a village.
pub const CENTER_HERE: u8 = 6;

/// Tiles from the spot chosen within which ground is set aside, and squares of it that have to be dry.
pub const ASIDE_WITHIN: i32 = 16;
pub const ASIDE_DRY: usize = 16;
/// Graves keep so many tiles from homes, fields and water, and each tile less counts as so many that they lie further off.
pub const GRAVES_APART: i32 = 7;
pub const TOO_NEAR: f64 = 3.0;

/// Tiles from the spot that somebody chose within which a home finds its lot. [chosen]
pub const LOTS_WITHIN: i32 = 4;
/// Tiles from there within which somebody who has begun a home goes on with that one first.
pub const GOES_BACK: i32 = 12;
/// And tiles within which an empty hut is found before a home is begun.
pub const MOVES_IN: i32 = 8;
/// What makes one lot better than another, in tiles that it lies further off: a quarter where homes stand already,
pub const AMONG_HOMES: f64 = 2.5;
/// a new one next to such a quarter or to the green,
pub const NEXT_TO_HOMES: f64 = 1.0;
/// a door that looks at homes or at the green across the lane,
pub const FACES_HOMES: f64 = 0.7;
/// each square of a new quarter where nothing can be built, and each plant that grows there.
pub const NO_LOT: f64 = 0.15;
pub const PLANTS_THERE: f64 = 0.1;
/// How far wood has to be carried to it, for each tile, and tiles from which on that makes no difference any more.
pub const WOOD_FAR: f64 = 0.5;
pub const WOOD_ANYWHERE: i32 = 8;
/// What trees at the door are worth, and tiles from which one sees that there is a lot to build on.
pub const WOOD_THERE: f64 = 2.0;
pub const LOT_SEEN: i32 = 3;
/// Lots that a new quarter has to have.
pub const LOTS_ENOUGH: usize = 2;

/// Tiles within which somebody who would tend a plant in the wild, or in a lane, goes on with a field instead.
pub const FIELDS_WITHIN: i32 = 6;
/// What it takes to turn to a new field rather than to one that is there, in tiles further off, and what more if the new
/// one lies beside the others and not at their end.
pub const NEW_FIELD: f64 = 1.5;
pub const BESIDE_FIELDS: f64 = 0.7;

/// Homes that stand together from which on they have a green, and tiles from which people put down loads and light their
/// fire there. Loads come to lie so far from a field or a lane at most. Less wood than this, in loads, is not worth keeping.
pub const HOMES_FOR_A_GREEN: usize = 4;
pub const AT_HAND: i32 = 4;
pub const TWIGS_LEFT: f64 = 0.25;
/// Squares of a green that have to be dry ground.
pub const GREEN_DRY: usize = 18;

/// How many times as fast a home falls that was begun and given up before it was a hut, a piece of wall that stands in
/// the way or joins nothing, and wood and earth that lie in a lane.
pub const RUINS_FALL: f64 = 8.0;
pub const STRAYS_FALL: f64 = 8.0;
pub const LANES_CLEAR: f64 = 4.0;
/// The share of a load that somebody pulls out of a ruin in one tick.
pub const PULLS_OUT: f64 = 0.25;
/// Tiles around the spot chosen for a piece of wall within which it goes to the edge of the village.
pub const EDGE_WITHIN: i32 = 9;

/// Each village keeps ground for pens, two quarters one behind the other with the lane between them, so many tiles from
/// its green at most. What makes one place better than another, in tiles that it lies further off: no open land on any
/// side of it. [chosen]
pub const PENS_WITHIN: i32 = 16;
pub const SHUT_IN: f64 = 8.0;
