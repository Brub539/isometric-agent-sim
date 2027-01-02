//! Who plans for a village, what it can choose to open next, and what people learn on the way. This is the one table of
//! it: to add, drop or change a planner or a choice, change its row. What a thing costs stands with the thing itself (see
//! cores.rs), and what it needs first in advances.rs. Nothing here is a reward, and nobody is made to do any of it: a
//! choice changes what the village offers and what may be begun. All numbers are chosen.

use super::advances::*;
use super::center::*;
use super::goals::*;

/// What can trouble a village. Everybody sees it in the people that they know, and remembers what of it they went
/// through themselves.
pub const TROUBLES: usize = 10;
pub const TROUBLE_NAMES: [&str; TROUBLES] = [
    "hunger",
    "an empty store",
    "food that spoils",
    "toil in the fields",
    "blunt tools",
    "robbers",
    "hunters",
    "fire",
    "bad roofs",
    "sickness",
];
pub const T_HUNGER: usize = 0;
pub const T_EMPTY: usize = 1;
pub const T_SPOILS: usize = 2;
pub const T_TOIL: usize = 3;
pub const T_BLUNT: usize = 4;
pub const T_ROBBERS: usize = 5;
pub const T_BEASTS: usize = 6;
pub const T_FIRES: usize = 7;
pub const T_ROOFS: usize = 8;
pub const T_SICK: usize = 9;

/// Places that somebody can know of, and that a choice can need.
pub const PLACES_KNOWN: usize = 4;
pub const PLACE_KNOWN_NAMES: [&str; PLACES_KNOWN] =
    ["ore on the ground", "a way below", "wild cattle", "stone"];
pub const ORE_SEEN: usize = 0;
pub const CAVE_SEEN: usize = 1;
pub const CATTLE_SEEN: usize = 2;
pub const STONE_SEEN: usize = 3;

pub struct PlansFor {
    pub name: &'static str,
    /// The trade that tells how well somebody sees this side.
    pub trade: usize,
    /// What it looks after.
    pub sees: &'static [usize],
    /// Which buildings and trades are its business, by their numbers among the advances. Each belongs to one planner.
    pub looks_after: &'static [usize],
    /// Without it the head looks after this side too.
    pub on: bool,
    /// Villages of which clans have it, a bit for each. A camp has those that all have.
    pub clans: u8,
}

pub const HEAD_SIDE: usize = 0;
pub const FOOD_SIDE: usize = 1;
pub const STORE_SIDE: usize = 2;
pub const BUILDING_SIDE: usize = 3;
pub const CRAFT_SIDE: usize = 4;
pub const SAFETY_SIDE: usize = 5;
pub const HEALTH_SIDE: usize = 6;
pub const FAR_SIDE: usize = 7;
pub const N_PLANNERS: usize = 8;
pub const PLANNERS: [PlansFor; N_PLANNERS] = [
    PlansFor {
        name: "Head planner",
        trade: STEWARDSHIP,
        sees: &[],
        looks_after: &[
            TO_STORE, TO_STEWARD, TO_PLANNER, TO_MAYOR, TO_MASTER, TO_HELPER, TO_MARKET, TO_TRADER,
            TO_CASTLE,
        ],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Food planner",
        trade: FIELDWORK,
        sees: &[T_HUNGER, T_TOIL],
        looks_after: &[
            TO_FIELD,
            TO_PEN,
            TO_PLOW,
            TO_FARMER,
            TO_HERDER,
            TO_HUNTER,
            TO_FARM_KEEPER,
            TO_FORESTER,
            TO_TAMER,
            TO_KENNEL,
        ],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Storekeeper",
        trade: HAULING,
        sees: &[T_EMPTY, T_SPOILS],
        looks_after: &[
            TO_BARREL,
            TO_GRANARY,
            TO_CARRIER,
            TO_WATER_CARRIER,
            TO_STOREKEEPER,
            TO_HALL_STORE,
            TO_CELLAR,
            TO_SMOKEHOUSE,
            TO_COOK,
            TO_MILL,
            TO_MILLER,
        ],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Building planner",
        trade: WOODWORK,
        sees: &[T_ROOFS],
        looks_after: &[
            TO_HUT,
            TO_HOUSE,
            TO_BUILDER,
            TO_MASON,
            TO_CARPENTER,
            TO_HALL,
            TO_WELL,
            TO_MAINTAINER,
        ],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Craft planner",
        trade: IRONWORK,
        sees: &[T_BLUNT],
        looks_after: &[TO_PIT, TO_SMITHY, TO_SMITH, TO_HALL_WORKSHOP],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Watch leader",
        trade: HUNTING,
        sees: &[T_ROBBERS, T_BEASTS, T_FIRES],
        looks_after: &[
            TO_WALL,
            TO_GATE,
            TO_TOWER,
            TO_DRUM,
            TO_GUARD,
            TO_WATCH_LEADER,
            TO_WALL_KEEPER,
            TO_FIGHTER,
            TO_HALL_TOWER,
            TO_SIGNAL,
            TO_OUTPOST,
        ],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Health planner",
        trade: STEWARDSHIP,
        sees: &[T_SICK],
        looks_after: &[TO_GRAVES, TO_GRAVEDIGGER, TO_HEALER],
        on: true,
        clans: ALL_CLANS,
    },
    PlansFor {
        name: "Explorer",
        trade: STONEWORK,
        sees: &[],
        looks_after: &[TO_MINE, TO_MINER, TO_BOAT, TO_FISHER, TO_SCOUT],
        on: true,
        clans: ALL_CLANS,
    },
];
/// Grown people of a village from which on so many planners sit beside the head.
pub const SEATS: [(i32, usize); 4] = [(12, 1), (25, 3), (50, 5), (100, 7)];

/// Something that a village can choose to open.
pub struct Way {
    pub name: &'static str,
    /// What it opens, by their numbers among the advances.
    pub opens: &'static [usize],
    /// Everybody can do it from the start, and nobody has to choose it.
    pub free: bool,
    /// Which planner asks for it.
    pub asks: usize,
    /// The trade of whoever is called for it, the goals that are its work, and grown people for each that is called.
    pub trade: usize,
    pub goals: &'static [u8],
    pub one_of: i32,
    /// A place that has to be known.
    pub near: Option<usize>,
    /// How much it helps against what. It comes to 1.5 for each, so that no way is better everywhere: what is worse than usual in a
    /// village makes the difference.
    pub helps: &'static [(usize, f64)],
    /// How much the bold, the patient and the careful lean to it, from -1 to 1.
    pub leans: [f64; 3],
    /// The core buildings that belong to it, by their numbers in CORES, in the order in which they are raised.
    pub cores: &'static [usize],
    /// The part of the village center that it is, by its number in PARTS_OF_CENTER.
    pub part: Option<u8>,
    /// Where it stands on the map: the path, the step on it from 1, and what has to be there first. The step sets its price, see PRICES.
    pub path: usize,
    pub level: usize,
    pub after: &'static [usize],
    /// The stage from which on a village can have it, see rise.rs.
    pub from: usize,
    /// Which clans can have it, a bit for each. What all can have a camp can have too, that has no clan yet.
    pub clans: u8,
    /// The clan that it makes of a camp: a center. It costs nothing, takes no place, and only a camp can choose it.
    pub makes: Option<usize>,
}
pub const ALL_CLANS: u8 = 0b111;

/// The paths of the map, each with its steps one after the other.
pub const PATHS: [&str; 9] = ["Stores", "Crafts", "Mines", "Watch", "Fields", "Stone", "Hall", "Homes", "Health"];

pub const A_GRANARY_WAY: usize = 0;
pub const IRON_WAY: usize = 1;
pub const MINE_WAY: usize = 2;
pub const TOWER_WAY: usize = 3;
pub const OXEN_WAY: usize = 4;
pub const STONE_WAY: usize = 5;
/// The ways of the health planner: see health.rs.
pub const POTS_WAY: usize = 6;
pub const HEALER_WAY: usize = 7;
pub const HERBS_WAY: usize = 8;
pub const DUNG_WAY: usize = 9;
pub const WATER_WAY: usize = 10;
pub const DITCH_WAY: usize = 11;
/// So many there were before points: with POINTS=0 a village chooses among these alone.
pub const FIRST_OPENINGS: usize = 12;
pub const STOREROOM_WAY: usize = 12;
pub const WORKSHOP_WAY: usize = 13;
pub const TRACKS_WAY: usize = 14;
pub const GUARDS_WAY: usize = 15;
pub const STONE_HALL_WAY: usize = 16;
pub const OFFICE_WAY: usize = 17;
pub const CELLAR_WAY: usize = 18;
pub const VAULT_WAY: usize = 19;
pub const LOFT_WAY: usize = 20;
pub const COVER_WAY: usize = 21;
pub const N_OPENINGS: usize = 22;
/// The bits of those that are free.
pub const FREE_WAYS: i64 = {
    let (mut bits, mut k) = (0i64, 0);
    while k < N_OPENINGS {
        bits |= (OPENINGS[k].free as i64) << k;
        k += 1;
    }
    bits
};
pub const OPENINGS: [Way; N_OPENINGS] = [
    Way {
        name: "Granary",
        opens: &[TO_GRANARY],
        free: false,
        asks: STORE_SIDE,
        trade: HAULING,
        goals: &[CARRY],
        one_of: 10,
        near: None,
        helps: &[(T_SPOILS, 0.9), (T_EMPTY, 0.4), (T_HUNGER, 0.2)],
        leans: [-0.5, 0.3, 0.8],
        cores: &[0],
        part: None,
        path: 0,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Ironworks",
        opens: &[TO_PIT, TO_SMITHY, TO_SMITH],
        free: false,
        asks: CRAFT_SIDE,
        trade: IRONWORK,
        goals: &[SMITH, BURN_COAL],
        one_of: 10,
        near: Some(ORE_SEEN),
        helps: &[(T_BLUNT, 1.0), (T_BEASTS, 0.25), (T_ROBBERS, 0.25)],
        leans: [0.2, 0.6, 0.0],
        cores: &[1, 2],
        part: None,
        path: 1,
        level: 1,
        after: &[],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Mine",
        opens: &[TO_MINE, TO_MINER],
        free: false,
        asks: FAR_SIDE,
        trade: MINING,
        goals: &[MINE, SHORE_UP, LAY_TRACK],
        one_of: 8,
        near: Some(CAVE_SEEN),
        helps: &[(T_BLUNT, 1.3), (T_TOIL, 0.2)],
        leans: [1.0, 0.0, -0.8],
        cores: &[],
        part: None,
        path: 2,
        level: 1,
        after: &[],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Watchtower",
        opens: &[TO_TOWER, TO_GUARD],
        free: false,
        asks: SAFETY_SIDE,
        trade: GUARDING,
        goals: &[GUARD, SOUND_ALARM],
        one_of: 15,
        near: None,
        helps: &[(T_ROBBERS, 0.6), (T_BEASTS, 0.45), (T_FIRES, 0.2)],
        leans: [-0.3, 0.0, 0.9],
        cores: &[3],
        part: None,
        path: 3,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Oxen",
        opens: &[TO_PLOW, TO_HERDER],
        free: false,
        asks: FOOD_SIDE,
        trade: FIELDWORK,
        goals: &[BREAK_IN, BRING_ANIMAL, DRIVE],
        // Each family teaches its own.
        one_of: 0,
        near: Some(CATTLE_SEEN),
        helps: &[(T_TOIL, 1.0), (T_HUNGER, 0.5)],
        leans: [0.3, 0.8, 0.0],
        cores: &[],
        part: None,
        path: 4,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Stone houses",
        opens: &[TO_HOUSE, TO_MASON],
        free: false,
        asks: BUILDING_SIDE,
        trade: STONEWORK,
        goals: &[MASON],
        one_of: 8,
        near: Some(STONE_SEEN),
        helps: &[(T_ROOFS, 1.0), (T_ROBBERS, 0.2), (T_FIRES, 0.3)],
        leans: [-0.2, 0.7, 0.4],
        cores: &[],
        part: None,
        path: 5,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Cooking pots",
        opens: &[],
        // Everybody can bake them from the start.
        free: true,
        asks: HEALTH_SIDE,
        trade: WOODWORK,
        goals: &[COOPER],
        // Whoever makes barrels is asked for it.
        one_of: 0,
        near: None,
        helps: &[(T_SICK, 1.0), (T_HUNGER, 0.5)],
        leans: [0.0, 0.5, 0.3],
        cores: &[],
        part: None,
        path: 8,
        level: 1,
        after: &[],
        from: 0,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Healer",
        opens: &[TO_HEALER],
        free: false,
        asks: HEALTH_SIDE,
        trade: HEALCRAFT,
        goals: &[VISIT],
        // The village sends them by itself: see world/healers.rs.
        one_of: 0,
        near: None,
        helps: &[(T_SICK, 1.5)],
        leans: [-0.2, 0.2, 0.7],
        cores: &[],
        part: None,
        path: 8,
        level: 1,
        after: &[],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    Way {
        name: "Herbs at home",
        // Only a village with healers can choose it.
        opens: &[],
        free: false,
        asks: HEALTH_SIDE,
        trade: HEALCRAFT,
        goals: &[VISIT],
        one_of: 0,
        near: None,
        helps: &[(T_SICK, 2.4)],
        leans: [-0.3, 0.6, 0.6],
        cores: &[],
        part: None,
        path: 8,
        level: 2,
        after: &[HEALER_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // The dung of homes and herds goes to the beds, see world/muck.rs. Whoever tends a bed brings it, and nobody is called.
    Way {
        name: "Dunged fields",
        opens: &[],
        free: false,
        asks: FOOD_SIDE,
        trade: FIELDWORK,
        goals: &[TEND],
        one_of: 0,
        near: None,
        helps: &[(T_HUNGER, 0.8), (T_EMPTY, 0.7)],
        leans: [0.0, 0.3, 0.5],
        cores: &[],
        part: None,
        path: 4,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    // Buckets of water for dry beds.
    Way {
        name: "Watered fields",
        opens: &[],
        free: false,
        asks: FOOD_SIDE,
        trade: FIELDWORK,
        goals: &[TEND],
        one_of: 0,
        near: None,
        helps: &[(T_HUNGER, 1.6), (T_EMPTY, 0.8)],
        leans: [0.2, -0.3, 0.6],
        cores: &[],
        part: None,
        path: 4,
        level: 2,
        after: &[DUNG_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // Water that comes by itself: see world/ditches.rs.
    Way {
        name: "Ditches",
        opens: &[],
        free: false,
        asks: FOOD_SIDE,
        trade: FIELDWORK,
        goals: &[RAISE, TEND],
        one_of: 20,
        near: None,
        helps: &[(T_TOIL, 1.4), (T_EMPTY, 1.1), (T_HUNGER, 0.9)],
        leans: [0.4, 0.9, 0.0],
        cores: &[],
        part: None,
        path: 4,
        level: 3,
        after: &[WATER_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // More room for food beside the hall.
    Way {
        name: "Storeroom",
        opens: &[TO_HALL_STORE],
        free: false,
        asks: STORE_SIDE,
        trade: HAULING,
        goals: &[],
        one_of: 0,
        near: None,
        helps: &[(T_EMPTY, 1.2), (T_SPOILS, 0.8), (T_HUNGER, 0.4)],
        leans: [-0.3, 0.6, 0.5],
        cores: &[],
        part: Some(STOREROOM),
        path: 0,
        level: 2,
        after: &[A_GRANARY_WAY],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    // Trades in wood, stone and iron are learnt faster there.
    Way {
        name: "Workshop",
        opens: &[TO_HALL_WORKSHOP],
        free: false,
        asks: CRAFT_SIDE,
        trade: WOODWORK,
        goals: &[],
        one_of: 0,
        near: None,
        helps: &[(T_BLUNT, 1.2), (T_ROOFS, 1.2)],
        leans: [0.2, 0.6, -0.2],
        cores: &[],
        part: Some(WORKSHOP),
        path: 1,
        level: 2,
        after: &[IRON_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // Rails for what is dug.
    Way {
        name: "Tracks",
        opens: &[],
        free: false,
        asks: FAR_SIDE,
        trade: MINING,
        goals: &[LAY_TRACK],
        one_of: 0,
        near: None,
        helps: &[(T_BLUNT, 2.0), (T_TOIL, 0.4)],
        leans: [0.5, 0.5, -0.3],
        cores: &[],
        part: None,
        path: 2,
        level: 2,
        after: &[MINE_WAY],
        from: 3,
        clans: ALL_CLANS,
        makes: None,
    },
    // Three look out in place of one.
    Way {
        name: "Guards",
        opens: &[],
        free: false,
        asks: SAFETY_SIDE,
        trade: GUARDING,
        goals: &[GUARD, SOUND_ALARM],
        one_of: 0,
        near: None,
        helps: &[(T_ROBBERS, 1.2), (T_BEASTS, 0.9), (T_FIRES, 0.3)],
        leans: [-0.2, 0.0, 0.9],
        cores: &[],
        part: None,
        path: 3,
        level: 2,
        after: &[TOWER_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // The walls of the center in stone, part by part.
    Way {
        name: "Hall in stone",
        opens: &[],
        free: false,
        asks: BUILDING_SIDE,
        trade: STONEWORK,
        goals: &[RAISE],
        one_of: 0,
        near: Some(STONE_SEEN),
        helps: &[(T_FIRES, 1.1), (T_ROBBERS, 0.8), (T_ROOFS, 0.5)],
        leans: [-0.2, 0.8, 0.5],
        cores: &[],
        part: None,
        path: 5,
        level: 2,
        after: &[STONE_WAY],
        from: 3,
        clans: ALL_CLANS,
        makes: None,
    },
    // Seats for two who help to run the village.
    Way {
        name: "Stewards' room",
        opens: &[],
        free: false,
        asks: HEAD_SIDE,
        trade: STEWARDSHIP,
        goals: &[],
        one_of: 0,
        near: None,
        helps: &[(T_EMPTY, 0.5), (T_TOIL, 0.5), (T_ROOFS, 0.5)],
        leans: [0.0, 0.4, 0.4],
        cores: &[],
        part: Some(OFFICE),
        path: 6,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    // Food keeps under the hall as in a granary.
    Way {
        name: "Cellar",
        opens: &[TO_CELLAR],
        free: false,
        asks: STORE_SIDE,
        trade: STONEWORK,
        goals: &[],
        one_of: 0,
        near: Some(STONE_SEEN),
        helps: &[(T_SPOILS, 1.6), (T_EMPTY, 0.8)],
        leans: [-0.3, 0.5, 0.7],
        cores: &[],
        part: Some(CELLAR),
        path: 6,
        level: 2,
        after: &[OFFICE_WAY],
        from: 2,
        clans: ALL_CLANS,
        makes: None,
    },
    // The safest place that a village has.
    Way {
        name: "Vault",
        opens: &[],
        free: false,
        asks: SAFETY_SIDE,
        trade: STONEWORK,
        goals: &[],
        one_of: 0,
        near: Some(STONE_SEEN),
        helps: &[(T_ROBBERS, 2.2), (T_FIRES, 1.2)],
        leans: [-0.6, 0.5, 1.0],
        cores: &[],
        part: Some(VAULT),
        path: 6,
        level: 3,
        after: &[CELLAR_WAY],
        from: 3,
        clans: ALL_CLANS,
        makes: None,
    },
    // Beds in the hall for those without a home.
    Way {
        name: "Sleeping loft",
        opens: &[],
        free: false,
        asks: BUILDING_SIDE,
        trade: WOODWORK,
        goals: &[],
        one_of: 0,
        near: None,
        helps: &[(T_ROOFS, 1.3), (T_SICK, 0.2)],
        leans: [0.1, -0.2, 0.3],
        cores: &[],
        part: Some(LOFT),
        path: 7,
        level: 1,
        after: &[],
        from: 1,
        clans: ALL_CLANS,
        makes: None,
    },
    // A field or two that bears in winter: see world/covers.rs. The last and dearest of what a village does for its fields.
    Way {
        name: "Protected fields",
        opens: &[],
        free: false,
        asks: FOOD_SIDE,
        trade: FIELDWORK,
        goals: &[RAISE, TEND],
        one_of: 12,
        near: Some(STONE_SEEN),
        helps: &[(T_HUNGER, 2.6), (T_EMPTY, 1.8)],
        leans: [0.0, 0.9, 0.5],
        cores: &[],
        part: None,
        path: 4,
        level: 4,
        after: &[DITCH_WAY],
        from: 3,
        clans: ALL_CLANS,
        makes: None,
    },
];

/// What a step costs in knowledge, by its level. The first that a village chooses is free, so nothing has to happen before. What is paid is
/// gone, also if nothing comes of it.
pub const PRICES: [f64; 4] = [25.0, 50.0, 80.0, 120.0];
/// The largest number of steps that a village can have: first as a camp and with a store for 8 grown people, and then by its center: with
/// the hall, and with each room beside it, whichever that is, up to the last. So it grows only by what they build for it, it never falls, and the
/// last is about half of all steps: each village has to choose what it becomes.
pub const STEPS_AT_MOST: [usize; 6] = [1, 2, 4, 5, 6, 7];
/// How much more a room is worth that a village lacks for its next stage.
pub const LETS_IT_GROW: f64 = 2.0;
/// Ticks that somebody of middling patience looks ahead: what has to be saved for so long is worth a third.
pub const LOOKS_AHEAD: f64 = 1600.0;
/// Knowledge that the most careful keep back, and how great a trouble is that one doesn't wait with: next to others, from 0 to 1.
pub const KEEPS_BACK: f64 = 25.0;
pub const PRESSES: f64 = 0.75;
/// How many times the price it costs to give up a step for another, once all places are taken, and how much better the new one has to be.
pub const SWAPS_AT: f64 = 2.0;
pub const WORTH_A_SWAP: f64 = 2.0;
/// How many look out where a village has opened that.
pub const GUARDS: i32 = 3;

/// What a village has to know for each level, in knowledge. The first is free, and with it comes one choice, as with every other. So at
/// the last level a village has as many as there are levels: fewer than there is to choose from.
pub const KNOWS_FOR: [f64; 9] = [0.0, 35.0, 50.0, 65.0, 80.0, 100.0, 120.0, 140.0, 160.0];
/// The same where there are only the first ways: without dung, water and ditches.
pub const KNEW_FOR: [f64; 6] = [0.0, 50.0, 75.0, 100.0, 130.0, 160.0];
/// Work of one kind teaches less each time: the first piece counts 1, and after so many more half of that.
pub const TEACHES_HALF_AFTER: f64 = 2.0;
/// What a village learns when somebody has learnt a trade from a master, and when it has come through a winter.
pub const TAUGHT_COUNTS: f64 = 1.5;
pub const A_WINTER_COUNTS: f64 = 4.0;

/// How much of what the one that knew less had learnt counts when two villages become one.
pub const LEARNS_FROM_OTHERS: f64 = 0.25;

/// How much more than the head planner somebody has to be trusted to take its place. With a fifth more, as it was for whoever only
/// offered work, a village had a new head every half a day, and no plan ever came to an end.
pub const OUTDOES_A_PLANNER: f32 = 2.0;
/// Ticks between two looks of a planner at what to open next, and those that somebody new to it takes to find its feet if it
/// was nobody's helper.
pub const PLANS_EVERY: i32 = 100;
pub const FINDS_ITS_FEET: i32 = 400;
/// Ticks for a plan to come to something, before the village lets it be and its planner is trusted less.
pub const PLAN_LASTS: i32 = 3200;
pub const HATES_BAD_PLANS: f32 = 0.15;
pub const LIKES_GOOD_PLANS: f32 = 0.15;
/// A choice has to be worth so much before anybody makes it.
pub const WORTH_A_PLAN: f64 = 0.06;
/// How much the loads that a way still takes, for each grown person of the village, take off its worth when everybody is hungry.
pub const A_LOAD_COSTS: f64 = 6.0;
/// The next choice waits until no more people are hungry than when the last one was made, give or take so many of each one, but
/// for no longer than this after it was done.
pub const AS_WELL_FED: f64 = 0.05;
pub const PAYS_IN: i32 = 1600;
/// How many may be hungry for a village that pays for its steps to choose anyhow: the day of its last choice may have been a
/// very good one, and then it would wait for another like it.
pub const FEW_HUNGRY: f64 = 0.3;
/// How much more a trouble weighs for somebody who has been through it, how much somebody leans by character, and how much
/// more the trade that one knows well seems worth.
pub const WENT_THROUGH: f64 = 2.0;
pub const LEANING: f64 = 1.2;
pub const OWN_TRADE: f64 = 0.6;
/// How much of the word of a planner who is trusted altogether goes into the judgement of the head.
pub const TAKES_ADVICE: f64 = 0.8;

/// Ticks between two looks of everybody at what they go through and what lies around them, tiles for that, how much one look leaves of
/// a trouble, and the ticks in which half of it is forgotten.
pub const LIVES_EVERY: i32 = 40;
pub const NOTICES: i32 = 8;
pub const LEAVES_A_MARK: f32 = 0.06;
pub const HALF_FORGOTTEN: f32 = 4800.0;
/// One talk in so many passes on a place or what somebody went through, and how much of that comes across.
pub const ONE_TALK_IN: i32 = 24;
pub const COMES_ACROSS: f32 = 0.25;

/// Whoever is called for a trade: how fed it has to be to go to work by itself, ticks of a day's work, how fed the village keeps
/// it, and food a day for it at most, in biomass [what a grown person eats].
pub const CALLED_WORKS_FROM: f64 = 0.55;
pub const CALLED_WORKS: i32 = 360;
pub const KEPT_FED: f64 = 0.85;
pub const KEEP_A_DAY: f64 = 2.5;
/// How fed the grown people of a village have to be, one with another, for it to call somebody, and how much somebody has to think of
/// the head to come when called.
pub const CALLS_FROM: f64 = 0.55;
pub const COMES_WHEN_CALLED: f32 = 0.05;
/// How many of those who are called raise one building at a time.
pub const HANDS_AT_ONE: usize = 3;
/// Grown people for each smith once the smithy stands.
pub const A_SMITH_FOR: i32 = 40;
/// Loads of iron from the mine that wait for the smith, from which on miners look for something else.
pub const IRON_WAITS: f64 = 6.0;
/// Loads of charcoal in the village below which the next charge is set alight.
pub const NEXT_CHARGE: f64 = 1.75;
/// Ticks after which whoever finds nothing to do in its trade is called no more.
pub const LET_GO_AFTER: i32 = 1600;

// Every planner runs its own side.

/// Everyday work of a side that a village calls people for, whatever it has opened.
pub struct Crew {
    pub name: &'static str,
    /// The planner that it works for.
    pub asks: usize,
    pub trade: usize,
    pub goals: &'static [u8],
}
pub const CREWS: [Crew; N_CREWS] = [
    Crew {
        name: "Builders",
        asks: BUILDING_SIDE,
        trade: WOODWORK,
        goals: &[SETTLE, RAISE, COOPER],
    },
    Crew {
        name: "Carriers",
        asks: STORE_SIDE,
        trade: HAULING,
        goals: &[CARRY, HAUL_STONE, HAUL_ORE],
    },
];
pub const N_CREWS: usize = 2;
/// What somebody can be called for: the ways first, and then the crews.
pub const N_CALLINGS: usize = N_OPENINGS + N_CREWS;
pub struct Calling {
    pub asks: usize,
    pub trade: usize,
    pub goals: &'static [u8],
}
pub const fn calling(k: usize) -> Calling {
    if k < N_OPENINGS {
        let way = &OPENINGS[k];
        Calling { asks: way.asks, trade: way.trade, goals: way.goals }
    } else {
        let crew = &CREWS[k - N_OPENINGS];
        Calling { asks: crew.asks, trade: crew.trade, goals: crew.goals }
    }
}
/// Which planner a piece of work belongs to.
pub fn side_of(goal: u8) -> usize {
    match goal {
        TEND | GATHER | PLANT_TREES => FOOD_SIDE,
        CARRY | HAUL_STONE | HAUL_ORE | COOPER | FIREWOOD => STORE_SIDE,
        SETTLE | RAISE | MASON | WALL => BUILDING_SIDE,
        SMITH | BURN_COAL => CRAFT_SIDE,
        ANSWER_FIRE | BRING_WATER | MAKE_DRUM => SAFETY_SIDE,
        BURY | BURY_IN_BEAST | CARRY_OFF => HEALTH_SIDE,
        MINE | SHORE_UP | LAY_TRACK => FAR_SIDE,
        _ => HEAD_SIDE,
    }
}
/// How many sides without a planner of their own the head sees to at a time, those in most trouble first.
pub const HEAD_SEES_TO: usize = 3;
/// Offers that somebody calls one more for, and the largest share of the grown people in one crew.
pub const ONE_FOR: i32 = 2;
pub const MOST_IN_A_CREW: f64 = 0.25;
/// How fed the grown people are, one with another, from which on a village can spare somebody for work that feeds nobody today, and
/// so much more until it can spare this share of them.
pub const SPARES_FROM: f64 = 0.5;
pub const SPARES_ALL_AT: f64 = 0.25;
pub const SPARES_AT_MOST: f64 = 0.5;
/// How much more somebody is wanted who is young, and how much less who keeps a field.
pub const HAS_LONG_TO_DO_IT: f64 = 0.4;
pub const STOPS_AT: i32 = 60 * super::body::LIFE_YEAR;
pub const KEEPS_A_FIELD: f64 = 0.4;
/// At dawn a planner is judged by what came of the work of its side, if there was so much of it: with less than the first share
/// finished another gets its seat, and from the second on it is trusted more.
pub const JUDGED_FROM: f32 = 4.0;
pub const TOO_LITTLE_DONE: f32 = 0.25;
pub const WELL_DONE: f32 = 0.6;
pub const LIKES_A_GOOD_DAY: f32 = 0.05;
