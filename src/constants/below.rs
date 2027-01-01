//! What lies below the grass. All sizes are [chosen] and stand to be tried, unless something else is said.
//!
//! The ground is a stack of blocks: a tile at level L has the blocks z = L - 1 down to DEEPEST. Whoever stands in
//! a hollow at z stands as high as somebody outdoors on a tile of level z.

use super::land::LEVELS;

/// The lowest block, counted from the sea, and how many there are one above the other.
pub const DEEPEST: i32 = -6;
pub const STOREYS: usize = (LEVELS - DEEPEST) as usize;

/// What a block is made of.
pub const HOLLOW: u8 = 0;
pub const LOAM: u8 = 1;
pub const SANDSTONE: u8 = 2;
pub const LIMESTONE: u8 = 3;
pub const GRANITE: u8 = 4;
/// What fell from a roof.
pub const RUBBLE: u8 = 5;
pub const CLAY: u8 = 6;
pub const FLINT: u8 = 7;
pub const COAL: u8 = 8;
pub const COPPER: u8 = 9;
pub const IRONSTONE: u8 = 10;
pub const SALT: u8 = 11;
pub const GOLD: u8 = 12;
pub const GEMS: u8 = 13;
pub const FIRST_LODE: u8 = CLAY;
pub const ROCKS: usize = 14;

/// Where a kind of ore lies and how much of it there is.
pub struct Lode {
    pub what: u8,
    pub name: &'static str,
    /// Blocks between it and the grass, counting its own: the least and the most.
    pub depth: [i32; 2],
    /// Tiles of land for each vein, blocks in a vein, and loads in a block.
    pub each: usize,
    pub spread: usize,
    pub loads: u8,
}

pub const LODES: [Lode; 8] = [
    Lode { what: CLAY, name: "clay", depth: [2, 3], each: 500, spread: 6, loads: 6 },
    Lode { what: FLINT, name: "flint", depth: [2, 3], each: 550, spread: 5, loads: 3 },
    Lode { what: COAL, name: "coal", depth: [2, 5], each: 330, spread: 12, loads: 5 },
    Lode { what: COPPER, name: "copper", depth: [2, 5], each: 450, spread: 6, loads: 3 },
    Lode { what: IRONSTONE, name: "rich iron", depth: [4, 8], each: 400, spread: 8, loads: 4 },
    Lode { what: SALT, name: "salt", depth: [4, 8], each: 600, spread: 9, loads: 6 },
    Lode { what: GOLD, name: "gold", depth: [7, 14], each: 1200, spread: 4, loads: 2 },
    Lode { what: GEMS, name: "gems", depth: [7, 14], each: 2000, spread: 2, loads: 1 },
];

/// Tiles across the belts of limestone and of granite, and how much of the ground each takes, from 0 to 1.
pub const BELTS: [f64; 2] = [15.0, 19.0];
pub const LIMY: f64 = 0.52;
pub const GRANITIC: f64 = 0.66;
/// So much more of it is granite with each block below the sea.
pub const HARDER_BELOW: f64 = 0.035;

/// Tiles of land for each cave, tiles between two entrances, and blocks that a cave winds on for.
pub const CAVE_EACH: usize = 520;
pub const CAVES_APART: i32 = 9;
pub const CAVE_LONG: [usize; 2] = [14, 44];
/// Odds at each block that a cave goes down, goes up, turns, widens into a chamber, and parts in two.
pub const CAVE_FALLS: f64 = 0.24;
pub const CAVE_RISES: f64 = 0.05;
pub const CAVE_TURNS: f64 = 0.30;
pub const CAVE_WIDENS: f64 = 0.13;
pub const CAVE_PARTS: f64 = 0.06;
/// Blocks of rock that stay between a cave and any water above it.
pub const UNDER_WATER: i32 = 3;
/// One cave in so many has fallen in from above, and one chamber in so many shows ore in its walls.
pub const SINKHOLES: f64 = 0.3;
pub const SHOWS_ORE: f64 = 0.55;
/// Chambers at this height or lower hold a lake.
pub const LAKES_BELOW: i32 = -2;
/// Blocks below the grass down to which ore stains the ground above it.
pub const STAINS: i32 = 4;

// Digging.

/// What has been done to a block, a bit for each: dug by people, held up by props, and laid with rails.
pub const DUG_OUT: u8 = 1;
pub const PROPPED: u8 = 2;
pub const RAILS: u8 = 4;

/// Ticks in which a grown body with a sound pick of stone breaks a block of each kind, and one load out of ore. The
/// first is a hollow, which takes none.
pub const BREAKS_IN: [f64; ROCKS] =
    [0.0, 10.0, 34.0, 40.0, 90.0, 14.0, 10.0, 24.0, 16.0, 30.0, 36.0, 20.0, 50.0, 60.0];
/// How hard the head of a pick has to be for it: 0 for stone, a half for copper, 1 for iron.
pub const TAKES_HEAD: [f64; ROCKS] = [0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.4, 0.4];
/// How much faster a head of iron is than one of stone, how much of the wear it is spared, and the blocks of 30 ticks
/// that a head of stone lasts.
pub const HEAD: f64 = 1.5;
pub const HEAD_LASTS: f64 = 0.85;
pub const PICK_WEAR: f64 = 1.0 / 420.0;
/// Ticks of work and loads of wood that a pickaxe takes. Its head comes off the tool one has: of flint, copper, iron.
pub const PICK_WORK: f64 = 14.0;
pub const PICK_WOOD: f64 = 0.2;
/// Below this a pickaxe is good for nothing.
pub const PICK_LEAST: f64 = 0.15;

/// Loads of wood in a torch, and ticks that it burns. In the dark one works and walks at so much of the pace.
pub const TORCH_WOOD: f64 = 0.15;
pub const TORCH: f64 = 260.0;
pub const GROPES: f64 = 0.35;
/// Odds of a fall at each block, in the dark and with a light, how badly, and how many times likelier up or down.
pub const STUMBLES: [f64; 2] = [0.03, 0.0015];
pub const STUMBLE: f64 = 0.10;
pub const ON_A_LADDER: f64 = 3.0;
/// How many times longer it takes to climb straight up or down one block than to walk one.
pub const LADDER: f64 = 2.5;

/// Loads of wood in the props of one block, and ticks to set them.
pub const PROPS_WOOD: f64 = 0.2;
pub const PROPS_WORK: f64 = 6.0;
/// Ticks that the roof over a dug block stands without props, by what it is made of. In a room, with three sides open,
/// it is so many times less. Water wore the natural caves out of what stands by itself.
pub const ROOF_STANDS: [f64; ROCKS] = [
    0.0, 700.0, 3200.0, 4800.0, 60_000.0, 300.0, 700.0, 3200.0, 1600.0, 4800.0, 6000.0, 2400.0, 60_000.0, 60_000.0,
];
pub const ROOM_FALLS: f64 = 5.0;
/// Odds that a weak roof without props comes down on whoever breaks the next block from under it.
pub const SHAKES: f64 = 0.04;
/// The share of such blows that a master of the trade knows how to avoid.
pub const SOUNDS_THE_ROOF: f64 = 0.7;
/// Props rot, and give way to a roof so many times later than none do.
pub const PROPS_HOLD: f64 = 40.0;
/// The wound that a fall of rock deals at the least and at the most.
pub const CRUSHES: [f64; 2] = [0.25, 0.95];
/// What a fall under a home takes from its strength, and blocks between the two for that. Nobody digs right under one.
pub const SUBSIDES: f64 = 0.6;
pub const FOOTINGS: i32 = 2;

/// Blocks from the nearest way out at which the air grows bad, and at which it kills. A natural cave breathes: each of
/// its blocks counts for so much.
pub const STALE: f64 = 14.0;
pub const FOUL: f64 = 26.0;
pub const BREATHES: f64 = 0.4;
/// How much of the pace foul air takes, and the wound that it deals in a tick.
pub const GASPS: f64 = 0.6;
pub const SMOTHERS: f64 = 0.006;
/// C below ground, all year.
pub const CAVE_AIR: f64 = 13.0;
/// Blocks that fill when somebody cuts into water, and the wound of whoever is in one of them.
pub const BREAKS_INTO: usize = 14;
pub const SWEPT: f64 = 0.3;

/// Loads of wood in the rails of a block, ticks to lay them, and loads that a cart holds beside the one on the shoulder.
pub const RAILS_WOOD: f64 = 0.15;
pub const RAILS_WORK: f64 = 6.0;
pub const CART: f64 = 3.0;
/// How much faster one goes on rails.
pub const ROLLS: f64 = 1.5;
/// So often somebody has to have carried ore through a block for rails to be worth a thought.
pub const TRAIL: u8 = 2;

/// Tiles from which people know of an entrance, blocks to each side that a way below is looked for in, and ticks that
/// the way to a seam may take.
pub const KNOWS_CAVES: i32 = 24;
/// Tiles from which on a mine comes to nobody's mind by itself. A village looks further.
pub const MINES_IN_MIND: i32 = 12;
/// How full somebody has to be for mines to come to its mind.
pub const THINKS_OF_MINES: f64 = 0.5;
pub const MINE_REACH: i32 = 16;
pub const MINE_FAR: u32 = 500;
/// Ticks between two looks behind an entrance where something has changed.
pub const LOOKS_INTO_MINES: i32 = 4;
/// Places where ore stains the grass and nobody has dug yet that are kept in mind, one to so many tiles of land.
pub const PROSPECTS: usize = 260;

// What comes of it.

/// Loads of firewood that a load of coal is worth.
pub const COAL_WOOD: f64 = 3.0;
/// How much of the edge each metal can make, next to 1 for the iron that one finds on the surface, and how much more if
/// it is smelted with coal by the fire.
pub const COPPER_EDGE: f64 = 0.5;
pub const RICH_EDGE: f64 = 1.3;
pub const STEEL: f64 = 0.3;
/// Even a beginner gets so much of the metal out of ore from below.
pub const PURE: f64 = 0.85;
/// Others who get a blade out of one load of metal from below, and tiles within which the smith hands them out.
pub const BLADES: usize = 8;
pub const BLADES_REACH: f64 = 20.0;
/// Pouchfuls in a load of what is small.
pub const POUCHES: f64 = 10.0;
/// Barrels that the pots out of a load of clay are worth. They are burnt in the hearth.
pub const POTS: f64 = 1.0;
/// Kettles out of a load of copper from below: one for the home of the smith, the others for homes of the village that have
/// none. Copper is too soft for a good blade, and the best there is to cook in.
pub const KETTLES: usize = 8;
/// Ticks that one lasts [chosen: three years], and tiles from home within which one eats out of it.
pub const KETTLE_LASTS: f64 = 14_400.0;
pub const KETTLE_REACH: i32 = 4;
/// Ticks between two looks whether one stands in a home where nobody lives any more.
pub const KETTLE_MOVES: i32 = 40;
/// The share of the poison that long boiling takes out of food [real: acorns, cassava and many roots are only eaten
/// boiled or leached], and loads of wood that cooking one unit of food burns.
pub const KETTLE_SAFER: f64 = 0.95;
pub const KETTLE_BURNS: f64 = 0.01;
/// Tiles from home within which trees have to stand for twigs to do instead.
pub const TWIGS_NEAR: i32 = 3;
/// Points for arrows in a load of flint, and what a flint edge is next to iron.
pub const FLINT_POINTS: f64 = 8.0;
pub const FLINT_EDGE: f64 = 0.2;

/// What each kind of block is good for, for a mind that weighs a mine: fuel, metal, what keeps food, treasure.
#[inline]
pub fn use_of(rock: u8) -> Option<(usize, f32)> {
    Some(match rock {
        COAL => (0, 1.0),
        FLINT => (1, 0.25),
        COPPER => (1, 0.5),
        IRONSTONE => (1, 1.0),
        SALT => (2, 1.0),
        CLAY => (2, 0.5),
        GOLD => (3, 0.7),
        GEMS => (3, 1.0),
        _ => return None,
    })
}
