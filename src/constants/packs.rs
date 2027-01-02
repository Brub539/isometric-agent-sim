//! Backpacks: what one holds, what it is made of, and what it is for. `[chosen]` where nothing else is said.

/// Biomass that a sound pack holds, and units of water in the skin that hangs from it: with what a body has in itself that is a day
/// away from home [real: a day's food and some 4 litres are what hikers take].
pub const PACK_FOOD: f64 = 1.5;
pub const PACK_WATER: f64 = 40.0;
/// What a tick of work adds to a pack out of a hide or reeds, from 0 to 1, and how much less out of bark: 7 ticks or 10, like a bucket.
pub const PACK_WORK: f64 = 0.15;
pub const PACK_OF_BARK: f64 = 0.67;
/// Tiles from which one of the house takes over the pack of somebody who died.
pub const PACK_PASSES: f64 = 12.0;
/// What a tick on somebody's back wears off it: it lasts some two years. Below PACK_WORN it is no pack any more.
pub const PACK_WEARS: f64 = 1.0 / 9600.0;
pub const PACK_WORN: f64 = 0.25;
/// Share of the pace that a full pack takes, and its weight next to a body. On the back a load is half of what it is in the arms.
pub const PACK_SLOWS: f64 = 0.10;
pub const PACK_WEIGHT: f64 = 0.12;
/// Biomass that food in a pack loses in a tick: it is wrapped, and dry.
pub const PACK_ROTS: f64 = 0.00025;
/// How full of food and of water, of 1, one is at most when one takes some out of the pack while one goes on with what one is at. A little
/// over the point at which people look up from their work because of it.
pub const PECKISH: f64 = 0.62;
pub const PARCHED_AT: f64 = 0.55;
/// What somebody reckons with before it sets out: ticks for each tile there and back, and at the place, in a mine or a watchtower and
/// elsewhere; water and energy that go in a tick of walking and working, next to WATER_LOSS and BASAL_COST; and how full of each, of 1,
/// it wants to be when it comes back.
pub const TICKS_A_TILE: f64 = 7.0;
pub const STAYS: [f64; 2] = [150.0, 50.0];
pub const WORK_DRIES: f64 = 2.0;
pub const WORK_BURNS: f64 = 2.0;
pub const BACK_WITH: [f64; 2] = [0.35, 0.45];
/// Poison in the body from which on one feels ill, keeps nothing of what one ate, and throws away what one has in the pack.
pub const TURNS_SICK: f64 = 0.1;
/// Tiles to the place of a goal from which on whoever has no pack thinks of making one, and within which it looks for what to make it of.
pub const FAR_OFF: f64 = 8.0;
pub const FIBER_WITHIN: i32 = 3;
/// Tiles within which one goes for water and food before one sets out, and the most ticks that all of it may take.
pub const PACKS_WITHIN: i32 = 8;
pub const PACKS_FOR: i32 = 90;
/// Room in an empty pack for goods that one brings home, next to one's arms.
pub const PACK_ROOM: f64 = 0.5;
