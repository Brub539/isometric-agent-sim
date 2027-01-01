//! The core buildings of a village: granary, charcoal pit, smithy and watchtower with its alarm. This is the one table
//! of what they cost and what they do: to change a number, change its line, or change it on a running island with
//! `World::set_fact`. All of them are starting values [chosen].

use super::sizes::{Size, A_HOUSE, A_HUT};

pub struct Fact {
    /// Which building it is about, by its number in SIZES.
    pub of: usize,
    pub name: &'static str,
    pub value: f64,
    /// The least and the most that it can be set to.
    pub range: [f64; 2],
}

const fn fact(of: usize, name: &'static str, value: f64, range: [f64; 2]) -> Fact {
    Fact { of, name, value, range }
}

pub const A_CENTER: usize = 6;
pub const A_GRANARY: usize = 7;
pub const A_PIT: usize = 9;
pub const A_SMITHY: usize = 10;
pub const A_WATCHTOWER: usize = 11;
/// Those that people build. The center comes last, and has rules of its own: see world/center.rs.
pub const CORES: [usize; 5] = [A_GRANARY, A_PIT, A_SMITHY, A_WATCHTOWER, A_CENTER];
pub const THE_CENTER: usize = 4;
/// The first so many stand alone.
pub const ALONE: usize = 4;

pub const FACTS: [Fact; N_FACTS] = [
    fact(A_GRANARY, "Loads of wood to build it", 4.0, [1.0, 30.0]),
    fact(A_GRANARY, "Loads of stone to build it", 1.0, [0.0, 30.0]),
    fact(A_GRANARY, "Food that fits in", 120.0, [10.0, 400.0]),
    fact(A_GRANARY, "Share of the rot kept away", 0.98, [0.0, 1.0]),
    fact(A_GRANARY, "Share of its food that mice take in a day, when nobody comes by", 0.12, [0.0, 1.0]),
    fact(A_GRANARY, "Days until the mice are at their worst", 2.0, [0.1, 20.0]),
    fact(A_GRANARY, "Food that fits into a hut beside its barrels", 8.0, [1.0, 400.0]),
    fact(A_GRANARY, "Share of what doesn't fit anywhere that rots in a day", 0.5, [0.0, 1.0]),
    fact(A_PIT, "Loads of wood to build it", 1.0, [1.0, 10.0]),
    fact(A_PIT, "Loads of wood that it burns at a time", 4.0, [1.0, 8.0]),
    fact(A_PIT, "Loads of charcoal that come of that", 2.0, [0.5, 8.0]),
    fact(A_PIT, "Ticks that it smolders", 200.0, [10.0, 1600.0]),
    fact(A_SMITHY, "Loads of wood to build it", 3.0, [1.0, 30.0]),
    fact(A_SMITHY, "Loads of stone to build it", 2.0, [0.0, 30.0]),
    fact(A_SMITHY, "Loads of charcoal for a load of ore", 0.5, [0.0, 2.0]),
    fact(A_SMITHY, "Iron blades that a good smith gets out of a load of ore", 2.0, [1.0, 6.0]),
    fact(A_SMITHY, "Iron points instead, once everybody has a blade", 24.0, [1.0, 60.0]),
    fact(A_SMITHY, "How good iron from an open fire is, next to that of a smithy", 0.5, [0.0, 1.0]),
    fact(A_WATCHTOWER, "Loads of wood to build it", 4.0, [1.0, 30.0]),
    fact(A_WATCHTOWER, "Tiles that the lookout sees by day", 20.0, [8.0, 40.0]),
    fact(A_WATCHTOWER, "Tiles that the lookout sees by night", 12.0, [4.0, 40.0]),
    fact(A_WATCHTOWER, "Odds that a deer leaves a horn", 0.1, [0.0, 1.0]),
    fact(A_WATCHTOWER, "Tiles from which a horn is heard", 48.0, [8.0, 128.0]),
    fact(A_WATCHTOWER, "Odds a tick that a thief finds a horn that lies in a barrel", 0.05, [0.0, 1.0]),
    fact(A_WATCHTOWER, "Loads of wood for a log drum", 1.0, [0.25, 4.0]),
    fact(A_WATCHTOWER, "Tiles from which a log drum is heard", 20.0, [4.0, 128.0]),
    fact(A_WATCHTOWER, "Days until a log drum has cracked", 12.0, [0.5, 100.0]),
    fact(A_GRANARY, "Days that a core building stands without repairs", 36.0, [1.0, 400.0]),
    fact(A_GRANARY, "How well fed a village is, from 0 to 1, before it offers work on them", 0.75, [0.0, 1.0]),
    fact(A_HUT, "How many times longer the weather takes to wear it down while people live in it", 8.0, [1.0, 50.0]),
    fact(A_HOUSE, "How many times longer the weather takes to wear it down while people live in it", 8.0, [1.0, 50.0]),
    fact(A_HUT, "Share of sparks that still set a hut or house on fire while people live in it", 0.33, [0.0, 1.0]),
    fact(A_CENTER, "Homes that people may have without a center", 14.0, [0.0, 200.0]),
    fact(A_CENTER, "Hall: loads of wood", 4.0, [1.0, 60.0]),
    fact(A_CENTER, "Hall: loads of stone", 0.0, [0.0, 60.0]),
    fact(A_CENTER, "Hall: homes more", 14.0, [0.0, 200.0]),
    fact(A_CENTER, "Stewards' room: loads of wood", 3.0, [1.0, 60.0]),
    fact(A_CENTER, "Stewards' room: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Storeroom: loads of wood", 3.0, [1.0, 60.0]),
    fact(A_CENTER, "Storeroom: barrels", 2.0, [0.0, 8.0]),
    fact(A_CENTER, "Storeroom: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Storeroom: food that fits into the store besides", 60.0, [0.0, 400.0]),
    fact(A_CENTER, "Workshop: loads of wood", 2.0, [1.0, 60.0]),
    fact(A_CENTER, "Workshop: loads of stone", 1.0, [0.0, 60.0]),
    fact(A_CENTER, "Workshop: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Workshop: times as fast that people learn their trade", 1.5, [1.0, 4.0]),
    fact(A_CENTER, "Cellar: loads of wood", 1.0, [1.0, 60.0]),
    fact(A_CENTER, "Cellar: loads of stone", 2.0, [0.0, 60.0]),
    fact(A_CENTER, "Cellar: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Cellar: share of the rot kept away from what is in the store", 0.95, [0.0, 1.0]),
    fact(A_CENTER, "Sleeping loft: loads of wood", 2.0, [1.0, 60.0]),
    fact(A_CENTER, "Sleeping loft: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Tower: loads of wood", 3.0, [1.0, 60.0]),
    fact(A_CENTER, "Tower: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "Vault: loads of wood", 1.0, [1.0, 60.0]),
    fact(A_CENTER, "Vault: loads of stone", 3.0, [0.0, 60.0]),
    fact(A_CENTER, "Vault: homes more", 10.0, [0.0, 200.0]),
    fact(A_CENTER, "In stone: loads of stone for each bay", 3.0, [0.5, 60.0]),
    fact(A_CENTER, "In stone: homes more for each bay", 5.0, [0.0, 200.0]),
    fact(A_CENTER, "In stone: times as long that it stands without repairs", 4.0, [1.0, 50.0]),
];
pub const N_FACTS: usize = 60;
pub const GRANARY_WOOD: usize = 0;
pub const GRANARY_STONE: usize = 1;
pub const GRANARY_ROOM: usize = 2;
pub const GRANARY_KEEPS: usize = 3;
pub const MICE_EAT: usize = 4;
pub const MICE_COME: usize = 5;
pub const HUT_ROOM: usize = 6;
pub const SPILT_ROTS: usize = 7;
pub const PIT_WOOD: usize = 8;
pub const PIT_TAKES: usize = 9;
pub const PIT_GIVES: usize = 10;
pub const PIT_BURNS: usize = 11;
pub const SMITHY_WOOD: usize = 12;
pub const SMITHY_STONE: usize = 13;
pub const FORGE_TAKES: usize = 14;
pub const FORGE_BLADES: usize = 15;
pub const FORGE_POINTS: usize = 16;
pub const OPEN_FIRE_IRON: usize = 17;
pub const TOWER_WOOD: usize = 18;
pub const SEES_BY_DAY: usize = 19;
pub const SEES_BY_NIGHT: usize = 20;
pub const HORN_ODDS: usize = 21;
pub const HORN_REACH: usize = 22;
pub const HORN_FOUND: usize = 23;
pub const DRUM_WOOD: usize = 24;
pub const DRUM_REACH: usize = 25;
pub const DRUM_LASTS: usize = 26;
pub const CORES_LAST: usize = 27;
pub const CORES_FROM: usize = 28;
pub const HUT_STANDS: usize = 29;
pub const HOUSE_STANDS: usize = 30;
pub const HOMES_CATCH: usize = 31;
pub const FREE_HOMES: usize = 32;
pub const HALL_WOOD: usize = 33;
pub const HALL_STONE: usize = 34;
pub const HALL_HOMES: usize = 35;
pub const OFFICE_WOOD: usize = 36;
pub const OFFICE_HOMES: usize = 37;
pub const STOREROOM_WOOD: usize = 38;
pub const STOREROOM_BARRELS: usize = 39;
pub const STOREROOM_HOMES: usize = 40;
pub const STOREROOM_FOOD: usize = 41;
pub const WORKSHOP_WOOD: usize = 42;
pub const WORKSHOP_STONE: usize = 43;
pub const WORKSHOP_HOMES: usize = 44;
pub const WORKSHOP_TEACHES: usize = 45;
pub const CELLAR_WOOD: usize = 46;
pub const CELLAR_STONE: usize = 47;
pub const CELLAR_HOMES: usize = 48;
pub const CELLAR_KEEPS: usize = 49;
pub const LOFT_WOOD: usize = 50;
pub const LOFT_HOMES: usize = 51;
pub const WATCH_WOOD: usize = 52;
pub const WATCH_HOMES: usize = 53;
pub const VAULT_WOOD: usize = 54;
pub const VAULT_STONE: usize = 55;
pub const VAULT_HOMES: usize = 56;
pub const STONE_A_BAY: usize = 57;
pub const STONE_HOMES: usize = 58;
pub const STONE_LASTS: usize = 59;

/// Loads of wood and of stone that a core building takes, as lines of FACTS.
pub const TAKES: [[Option<usize>; 2]; 5] = [
    [Some(GRANARY_WOOD), Some(GRANARY_STONE)],
    [Some(PIT_WOOD), None],
    [Some(SMITHY_WOOD), Some(SMITHY_STONE)],
    [Some(TOWER_WOOD), None],
    [Some(HALL_WOOD), Some(HALL_STONE)],
];

/// Ticks of work with bare hands that it takes to set in a load, and for a pit, which has to be dug.
pub const SET_IN: f64 = 12.0;
pub const PIT_DUG: f64 = 40.0;
/// The share of its loads below which it is no good any more until somebody mends it, and below which it is worth
/// mending.
pub const FALLS_IN: f64 = 0.4;
pub const WANTS_MENDING: f64 = 0.8;
/// Loads of charcoal that a pit or a smithy holds, and blades and points on the rack of a smithy.
pub const COAL_ROOM: f64 = 8.0;
pub const RACK: f64 = 8.0;
pub const POINTS_ROOM: f64 = 72.0;
/// Ticks for which the mice stay away after somebody was in, and the share of them that someone inside drives out in
/// a tick.
pub const MICE_WAIT: i32 = 200;
pub const MICE_FLEE: f64 = 0.01;
/// Ticks of work with a sharp tool that hollow out a log for a drum.
pub const DRUM_WORK: f64 = 30.0;
/// Ticks for which an alarm is sounded, ticks for which one has it in one's ears, and those after
/// which it is news again.
pub const BLOWS_FOR: i32 = 10;
pub const RINGS: i32 = 120;
pub const NEWS_AGAIN: i32 = 60;
/// How high the eyes of a lookout are above the ground, in levels, and ticks between two looks around.
pub const LOOKOUT: f64 = 3.0;
pub const LOOKS_OUT: i32 = 8;
/// Tiles from anybody of the village at which a hunter is worth a warning.
pub const PROWLS: f64 = 6.0;
/// Tiles around the store of a village within which such a building without owners becomes the village's.
pub const ADOPTS: f64 = 24.0;

/// Which of CORES a building of this number in SIZES is.
pub const fn core_number(what: usize) -> Option<usize> {
    match what {
        A_GRANARY => Some(0),
        A_PIT => Some(1),
        A_SMITHY => Some(2),
        A_WATCHTOWER => Some(3),
        A_CENTER => Some(THE_CENTER),
        _ => None,
    }
}

const _: () = {
    // The numbers above are those of the table of sizes.
    const fn is(size: &Size, first: u8) -> bool {
        size.name.as_bytes()[0] == first
    }
    use super::sizes::SIZES;
    assert!(is(&SIZES[A_CENTER], b'V') && is(&SIZES[A_GRANARY], b'G') && is(&SIZES[A_PIT], b'C') && is(&SIZES[A_SMITHY], b'S') && is(&SIZES[A_WATCHTOWER], b'W'));
};
