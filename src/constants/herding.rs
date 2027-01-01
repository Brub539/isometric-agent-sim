//! Keeping animals: a rope, a pen, and which of them is eaten first. Who does it, and when, people choose.

/// Squares across and deep that a pen takes, with its fence. Inside there is grass for some six cattle [chosen].
pub const PEN: [i32; 2] = [7, 6];
/// Loads of wood in each piece of its fence: split rails. They last as long as a whole load.
pub const FENCE_RAIL: f64 = 0.125;
/// A piece with less than this share of it left has to be mended.
pub const WORN_RAIL: f64 = 0.3;
/// Tiles from home within which a pen is fitted in, ticks until somebody who found no room looks again.
pub const PEN_WITHIN: i32 = 9;
pub const NO_ROOM_FOR: i32 = 800;
/// Ticks between two looks of a family at whether there is room for a pen around its home.
pub const SIZES_UP: i32 = 100;
/// What one tile of the way from home to the pen counts, next to a tile of grass in it.
pub const PEN_FAR: f64 = 0.35;
/// Tiles of grass inside below which no place is worth fencing in.
pub const PEN_GRASS: usize = 14;

/// Odds that a grown wild animal can be held when a rope goes around its neck. One that is used to people, and
/// a young one, always can.
pub const HOLDS_WILD: f64 = 0.12;
/// Tiles of rope, and those at which it breaks.
pub const ROPE: f64 = 0.9;
pub const ROPE_BREAKS: f64 = 5.0;
/// How many times faster an animal on a rope gets used to people than one that they are only near.
pub const ON_ROPE: f64 = 6.0;
/// Tiles from home in which a family's animals count as being there.
pub const HERD_REACH: f64 = 14.0;
/// Tiles from there to which they go out to graze by themselves, and the share of grass left from which they look for more.
pub const PASTURE: f64 = 10.0;
pub const GRAZED_DOWN: f64 = 0.35;
/// Fewer than so many animals nobody slaughters: they are for breeding.
pub const BREEDERS: usize = 4;
/// Stores below which an animal that is kept will hardly see the spring.
pub const WASTING: f64 = 40.0;
/// How much further away an animal that somebody keeps seems (squared) to whoever looks for game.
pub const KEPT_LOOKS_FAR: f64 = 4.0;
/// Ticks that one looks after the animals in one go.
pub const KEEPS_FOR: i32 = 40;
/// Weight that a grown animal in good flesh can pull, next to its kind: only cattle do.
pub const GROWN_BIG: f64 = 1600.0;
/// Ticks that an animal runs which is driven off the place for a fence.
pub const SHOOED: i32 = 8;

/// Energy for an animal in the hay of a tile of full grass: as much as it gets there by grazing.
pub const HAY_ON: f64 = 30.0;
/// Share of full grass that one swing takes, what is left standing, and the share from which mowing is worth it.
pub const MOWS: f64 = 0.15;
pub const STUBBLE: f64 = 0.08;
pub const WORTH_MOWING: f64 = 0.45;
/// Straw that lies somewhere from which raking is worth it, and how much of it goes into the arms at once.
pub const WORTH_RAKING: f64 = 8.0;
pub const RAKES: f64 = 15.0;
/// What a grown one carries, as the energy in it: a bundle of some 25 kg, and how much it slows one down.
pub const HAY_LOAD: f64 = 90.0;
pub const HAY_SLOWS: f64 = 0.15;
/// Tiles from the stack within which people mow, and what they put by for each animal: about half a winter's food.
pub const MOWS_WITHIN: i32 = 9;
pub const HAY_EACH: f64 = 90.0;
/// The most that one stack holds, and the share of it that is lost in a tick: a third in a year.
pub const STACK_HOLDS: f64 = 1500.0;
pub const HAY_ROTS: f64 = 1.0 / 12_000.0;
/// Energy for an animal in the straw of a field, next to what people get out of its grain.
pub const STRAW: f64 = 0.3;
/// Calm that it gains in a tick while it eats hay with people near.
pub const HAY_CALMS: f64 = 1.0 / 200.0;
