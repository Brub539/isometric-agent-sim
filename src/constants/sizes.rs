//! What a building takes of the grid. This is the one table of sizes: to change one, change its line.
//!
//! A square of the grid is one tile, of 4 by 4 patches (see ground.rs). Sizes are squares across, as seen by
//! whoever stands before the door, and squares deep. What the drawing shows goes by the same numbers.

pub struct Size {
    pub name: &'static str,
    /// Squares across and deep, as Bruno chose them on 31 December 2026, and what those that people build took
    /// before.
    pub before: Option<[u8; 2]>,
    pub chosen: [u8; 2],
    /// Patches of each of its squares, out of 16, that have to be firm.
    pub firm: u32,
    /// It has a door, and the row of squares before that stays free.
    pub door: bool,
    /// Squares that it keeps between itself and any roof, because of fire.
    pub apart: i32,
    /// People walk over it: it has no walls that keep them out.
    pub open: bool,
}

const fn now(name: &'static str, before: [u8; 2], chosen: [u8; 2], firm: u32, door: bool) -> Size {
    Size { name, before: Some(before), chosen, firm, door, apart: 0, open: true }
}

const fn plan(name: &'static str, chosen: [u8; 2], firm: u32, door: bool, apart: i32, open: bool) -> Size {
    Size { name, before: None, chosen, firm, door, apart, open }
}

pub const SIZES: [Size; BUILDINGS] = [
    //   name           before  chosen  firm door
    now("Windbreak", [1, 1], [1, 1], 8, true),
    now("Hut", [1, 1], [1, 1], 12, true),
    now("House", [1, 1], [2, 2], 16, true),
    now("Wall", [1, 1], [1, 1], 0, false),
    now("Tower", [1, 1], [1, 1], 12, false),
    now("Field", [1, 1], [3, 2], 8, false),
    //    name          chosen  firm door apart open
    plan("Meeting fire", [3, 3], 8, false, 1, true),
    plan("Granary", [2, 2], 16, true, 1, false),
    plan("Workshop", [3, 2], 12, true, 0, false),
    plan("Charcoal pit", [1, 1], 12, false, 2, false),
    plan("Smithy", [2, 2], 16, true, 1, false),
    plan("Watchtower", [2, 2], 12, true, 0, false),
    plan("Smokehouse", [1, 1], 12, true, 1, false),
    plan("Stable", [3, 2], 8, true, 0, true),
    plan("Well", [1, 1], 12, false, 0, false),
    plan("Mill", [2, 3], 12, true, 0, false),
    plan("Outpost", [1, 1], 12, true, 0, false),
    plan("Market", [4, 3], 8, false, 0, true),
    plan("Burial mound", [1, 1], 8, false, 0, false),
];

pub const BUILDINGS: usize = 19;
pub const A_WINDBREAK: usize = 0;
pub const A_HUT: usize = 1;
pub const A_HOUSE: usize = 2;
pub const A_WALL: usize = 3;
pub const A_TOWER: usize = 4;
pub const A_FIELD: usize = 5;
/// From here on: what is planned, and stands on the island only where somebody who watches puts it.
pub const PLANNED: usize = 6;
/// It has a wheel, so one of its sides lies along running water.
pub const A_MILL: usize = 15;
/// The most squares along a side.
pub const LONGEST: u8 = 6;

/// Tiles around the spot that somebody chose within which a building is fitted in.
pub const FITS_WITHIN: i32 = 2;
/// And within which it is lined up with what stands there.
pub const LINES_UP: i32 = 5;
/// What makes one way to fit it in better than another, in tiles that it lies further from the chosen spot: [chosen]
/// lined up side by side with a neighbour, or face to face across a lane;
pub const IN_LINE: f64 = 1.5;
/// a plant that would have to go, and a neighbour's front yard;
pub const ON_A_PLANT: f64 = 0.6;
/// no room to grow into a house later;
pub const NO_ROOM_LATER: f64 = 0.5;
/// a fire to build the home around;
pub const AT_A_FIRE: f64 = 1.5;
/// ground that another family holds;
pub const ON_THEIR_LAND: f64 = 1.0;
/// and a door that opens downhill, or onto a trodden path.
pub const OUTLOOK: f64 = 0.3;

/// How dug up a bare square of a field is when it is ready for seed.
pub const DUG: f64 = 0.5;

/// Tiles around the spot chosen for a piece of wall within which it goes on with another one, or around a yard.
pub const JOINS_WITHIN: i32 = 4;
/// Tiles between a home and the wall around its yard.
pub const YARD: i32 = 2;
/// What makes a place better for it, in the same measure: each tile that it lies off the spot, a wall beside it, one
/// that it goes on with in a straight line, and the edge of a yard.
pub const FAR_TO_JOIN: f64 = 0.25;
pub const JOINS: f64 = 1.5;
pub const GOES_ON: f64 = 0.3;
pub const AROUND_A_YARD: f64 = 0.8;
