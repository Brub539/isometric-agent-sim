//! What a village can come to: its buildings and the trades of its people, and what each needs first. This is the one
//! table of it. The development map of the page is drawn from it, whoever counts how far villages come counts by it
//! (evolution/advances.rs), and whoever decides what a village opens next can read it. It changes nothing by itself:
//! what `needs` says is what the rules elsewhere ask for, or for what is only planned what the design asks for.
//!
//! To add one: its number and its row here, how it is recognised in evolution/advances.rs, and its place on the map, its
//! picture and its words in web/src/advances.js, in the same order.

use super::goals::*;
use super::goods::Good;

/// How far the world has it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Made {
    /// It is there, and people can come to it by themselves.
    Yes,
    /// People do this work, but nobody can have it for a trade, so nobody gets better at it and nobody is asked for it first.
    NoTrade,
    /// Being made, or finished and not joined yet.
    Coming,
    Planned,
}
pub use Made::*;

pub struct Advance {
    pub name: &'static str,
    /// Is it a trade? Else a building.
    pub trade: bool,
    pub made: Made,
    /// What has to be there before, by their numbers in this table.
    pub needs: &'static [usize],
    /// Grown people in a village for it.
    pub grown: usize,
    /// Goods that go into it. Those of a core building can be changed on a running island: see FACTS.
    pub takes: &'static [(Good, f64)],
    /// What people set out for who work on it. Who looks after it and whether a village has to choose it: see planners.rs.
    pub goals: &'static [u8],
}

const fn of(
    name: &'static str,
    trade: bool,
    made: Made,
    needs: &'static [usize],
    grown: usize,
    takes: &'static [(Good, f64)],
    goals: &'static [u8],
) -> Advance {
    Advance { name, trade, made, needs, grown, takes, goals }
}
const fn built(
    name: &'static str,
    needs: &'static [usize],
    grown: usize,
    takes: &'static [(Good, f64)],
    goals: &'static [u8],
) -> Advance {
    of(name, false, Yes, needs, grown, takes, goals)
}
const fn later(name: &'static str, needs: &'static [usize]) -> Advance {
    of(name, false, Planned, needs, 0, &[], &[])
}
const fn trade(
    name: &'static str,
    made: Made,
    needs: &'static [usize],
    goals: &'static [u8],
) -> Advance {
    of(name, true, made, needs, 0, &[], goals)
}
const fn dreamt(name: &'static str, needs: &'static [usize]) -> Advance {
    trade(name, Planned, needs, &[])
}

// The buildings.
pub const TO_HUT: usize = 0;
pub const TO_HOUSE: usize = 1;
pub const TO_FIELD: usize = 2;
pub const TO_BARREL: usize = 3;
pub const TO_PEN: usize = 4;
pub const TO_PLOW: usize = 5;
pub const TO_BOAT: usize = 6;
pub const TO_MINE: usize = 7;
pub const TO_WALL: usize = 8;
pub const TO_GATE: usize = 9;
pub const TO_GRAVES: usize = 10;
pub const TO_STORE: usize = 11;
/// From here on the core buildings, in the order of CORES.
pub const TO_GRANARY: usize = 12;
pub const TO_PIT: usize = 13;
pub const TO_SMITHY: usize = 14;
pub const TO_TOWER: usize = 15;
pub const TO_DRUM: usize = 16;
pub const TO_HALL: usize = 17;
pub const TO_HALL_STORE: usize = 18;
pub const TO_HALL_WORKSHOP: usize = 19;
pub const TO_CELLAR: usize = 20;
pub const TO_HALL_TOWER: usize = 21;
pub const TO_CASTLE: usize = 22;
pub const TO_WELL: usize = 23;
pub const TO_SMOKEHOUSE: usize = 24;
pub const TO_MILL: usize = 25;
pub const TO_KENNEL: usize = 26;
pub const TO_OUTPOST: usize = 27;
pub const TO_SIGNAL: usize = 28;
pub const TO_MARKET: usize = 29;
/// Here the trades begin.
pub const TO_BUILDER: usize = 30;
pub const TO_MASON: usize = 31;
pub const TO_SMITH: usize = 32;
pub const TO_FARMER: usize = 33;
pub const TO_HUNTER: usize = 34;
pub const TO_CARRIER: usize = 35;
pub const TO_STEWARD: usize = 36;
pub const TO_MAINTAINER: usize = 37;
pub const TO_MINER: usize = 38;
pub const TO_HERDER: usize = 39;
pub const TO_FISHER: usize = 40;
pub const TO_GUARD: usize = 41;
pub const TO_MASTER: usize = 42;
pub const TO_HELPER: usize = 43;
pub const TO_PLANNER: usize = 44;
pub const TO_STOREKEEPER: usize = 45;
pub const TO_MAYOR: usize = 46;
pub const TO_FORESTER: usize = 47;
pub const TO_FARM_KEEPER: usize = 48;
pub const TO_CARPENTER: usize = 49;
pub const TO_WALL_KEEPER: usize = 50;
pub const TO_WATCH_LEADER: usize = 51;
pub const TO_FIGHTER: usize = 52;
pub const TO_SCOUT: usize = 53;
pub const TO_HEALER: usize = 54;
pub const TO_COOK: usize = 55;
pub const TO_MILLER: usize = 56;
pub const TO_TAMER: usize = 57;
pub const TO_TRADER: usize = 58;
pub const TO_WATER_CARRIER: usize = 59;
pub const TO_GRAVEDIGGER: usize = 60;

pub const ADVANCES: [Advance; N_ADVANCES] = [
    built("Hut", &[], 0, &[(Good::Wood, 3.0)], &[SETTLE]),
    built("House", &[TO_HUT], 0, &[(Good::Stone, 12.0)], &[MASON]),
    built("Field", &[], 0, &[], &[TEND]),
    built("Barrel", &[TO_HUT], 0, &[(Good::Wood, 1.0)], &[COOPER]),
    built("Pen", &[TO_HUT], 0, &[(Good::Wood, 4.0)], &[MAKE_PEN]),
    built(
        "Ox and plow",
        &[TO_HUT, TO_FIELD],
        0,
        &[(Good::Wood, 1.0)],
        &[BRING_ANIMAL, DRIVE, BREAK_IN],
    ),
    built("Boat", &[], 0, &[(Good::Wood, 2.0)], &[BUILD_BOAT]),
    built("Mine", &[], 0, &[(Good::Wood, 1.0)], &[MINE, SHORE_UP, LAY_TRACK]),
    built("Wall", &[], 0, &[(Good::Wood, 1.0)], &[WALL]),
    built("Gate", &[], 0, &[(Good::Wood, 1.0)], &[WALL]),
    built("Burial ground", &[TO_HUT], 0, &[], &[BURY, BURY_IN_BEAST]),
    // Eight grown people of three families around a hut that nobody owns.
    built("Village store", &[TO_HUT], 8, &[], &[]),
    built("Granary", &[TO_STORE], 8, &[(Good::Wood, 4.0), (Good::Stone, 1.0)], &[RAISE]),
    built("Charcoal pit", &[TO_STORE], 8, &[(Good::Wood, 1.0)], &[RAISE]),
    built("Smithy", &[TO_STORE], 8, &[(Good::Wood, 3.0), (Good::Stone, 2.0)], &[RAISE]),
    built("Watchtower", &[TO_STORE], 8, &[(Good::Wood, 4.0)], &[RAISE]),
    built("Drum or horn", &[TO_HUT], 0, &[(Good::Wood, 1.0)], &[MAKE_DRUM]),
    // The parts of a village center: see constants/center.rs.
    built("Village hall", &[TO_STORE], 8, &[(Good::Wood, 4.0)], &[RAISE]),
    built(
        "Storeroom",
        &[TO_HALL, TO_BARREL],
        8,
        &[(Good::Wood, 3.0), (Good::Barrel, 2.0)],
        &[RAISE],
    ),
    built("Workshop", &[TO_HALL], 8, &[(Good::Wood, 2.0), (Good::Stone, 1.0)], &[RAISE]),
    built("Cellar", &[TO_HALL], 8, &[(Good::Wood, 1.0), (Good::Stone, 2.0)], &[RAISE]),
    built("Hall tower", &[TO_HALL], 8, &[(Good::Wood, 3.0)], &[RAISE]),
    later("Castle", &[TO_HALL_TOWER, TO_CELLAR]),
    later("Well", &[TO_STORE]),
    later("Smokehouse", &[TO_GRANARY]),
    later("Mill", &[TO_GRANARY]),
    later("Kennel", &[TO_PEN]),
    later("Outpost", &[TO_TOWER]),
    later("Signal fire", &[TO_TOWER]),
    later("Market", &[TO_HALL]),
    trade(
        "Builder",
        Yes,
        &[],
        &[SETTLE, COOPER, WALL, SPEAR_MAKING, BOW_MAKING, MARK_LAND, RAISE, MAKE_DRUM],
    ),
    trade("Mason", Yes, &[], &[MASON, TOOL]),
    trade("Smith", Yes, &[], &[SMITH, BURN_COAL]),
    trade("Farmer", Yes, &[TO_FIELD], &[TEND, PLANT_TREES]),
    trade("Hunter", Yes, &[], &[CHASE]),
    trade("Carrier", Yes, &[TO_STORE], &[CARRY, FIREWOOD, HAUL_STONE, HAUL_ORE, BRING_WATER]),
    trade("Steward", Yes, &[TO_STORE], &[GUARD]),
    // Mends, finishes and tidies with the goals of others: see world/upkeep.rs.
    trade("Maintainer", Yes, &[TO_STORE], &[]),
    trade("Miner", Yes, &[], &[MINE, SHORE_UP, LAY_TRACK]),
    trade(
        "Herder",
        Yes,
        &[TO_HUT],
        &[MAKE_PEN, BRING_ANIMAL, KEEP_ANIMALS, SLAUGHTER, BREAK_IN, DRIVE],
    ),
    trade("Fisher", NoTrade, &[], &[FISHING, BUILD_BOAT, LOAD_BOAT, UNLOAD_BOAT, SAIL]),
    trade("Guard", Yes, &[], &[GUARD, SOUND_ALARM]),
    // Anybody who knows a trade well, and whoever learns it beside them.
    trade("Master", Yes, &[], &[]),
    trade("Helper", Yes, &[TO_MASTER], &[]),
    dreamt("Planner", &[TO_STEWARD, TO_HALL]),
    dreamt("Storekeeper", &[TO_STEWARD, TO_GRANARY]),
    dreamt("Mayor", &[TO_PLANNER, TO_STOREKEEPER]),
    dreamt("Forester", &[TO_FARMER]),
    dreamt("Farm keeper", &[TO_FARMER]),
    dreamt("Carpenter", &[TO_BUILDER, TO_HALL_WORKSHOP]),
    dreamt("Wall keeper", &[TO_BUILDER, TO_WALL]),
    dreamt("Watch leader", &[TO_GUARD]),
    dreamt("Fighter", &[TO_HUNTER]),
    dreamt("Scout", &[TO_HUNTER]),
    trade("Healer", Yes, &[TO_STORE], &[]),
    // What these three do is what others do for themselves, but for all: see goals/services.rs.
    trade("Cook", Yes, &[TO_STORE], &[]),
    dreamt("Miller", &[TO_MILL]),
    dreamt("Wolf tamer", &[TO_HERDER, TO_KENNEL]),
    dreamt("Trader", &[TO_CARRIER, TO_MARKET]),
    trade("Water carrier", Yes, &[TO_STORE], &[]),
    trade("Gravedigger", Yes, &[TO_STORE], &[]),
];
pub const N_ADVANCES: usize = 61;
/// The buildings come before it, and the trades from it on.
pub const FIRST_TRADE: usize = TO_BUILDER;
/// Where each trade that people can have stands in this table, in the order of TRADE_NAMES.
pub const OF_TRADE: [usize; TRADES] =
    [TO_BUILDER, TO_MASON, TO_SMITH, TO_FARMER, TO_HUNTER, TO_CARRIER, TO_STEWARD, TO_MINER, TO_GUARD,
     TO_MAINTAINER, TO_HEALER, TO_COOK, TO_WATER_CARRIER, TO_GRAVEDIGGER, TO_HERDER];
