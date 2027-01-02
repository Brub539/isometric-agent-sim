//! Water that is carried, and fire that gets away. `[chosen]` where nothing else is said.

use super::YEAR;

/// What a tick of work adds to a pail, from 0 to 1, and what filling it once wears off.
pub const PAIL_WORK: f64 = 0.10;
pub const PAIL_WEAR: f64 = 0.01;
/// Share of the pace that a full pail takes, its weight next to a body, and the share of the hands'
/// room that a pail takes, full or empty.
pub const PAIL_SLOWS: f64 = 0.15;
pub const PAIL_WEIGHT: f64 = 0.2;
pub const PAIL_FILLS: f64 = 0.3;
/// Units of drinking water in a full pail of a sound make.
pub const PAILFUL: f64 = 30.0;
/// What a full pail adds to the water in the soil of a tile, from 0 to 1.
pub const POURED: f64 = 0.3;

/// Water in the ground above which nothing on it burns, and the share of the wet that dries off
/// whatever was poured over in a tick, and in the heat of a full blaze.
pub const TOO_DAMP: f64 = 0.6;
pub const DRIES_OFF: f64 = 1.0 / 200.0;
pub const BOILS_OFF: f64 = 0.15;
/// Heat that a full pail takes out of a blaze at once.
pub const QUENCHES: f64 = 0.5;
/// How fiercely each thing burns when it is dry and there is all of it: grass, the leaves of plants,
/// trees, and the wood of homes and walls. More than 1 together burns no hotter.
pub const FUEL_GRASS: f64 = 0.6;
pub const FUEL_LEAVES: f64 = 0.3;
pub const FUEL_TREES: f64 = 0.8;
pub const FUEL_WOOD: f64 = 0.9;
/// How fast a blaze comes up to what its fuel allows, the heat it starts with, and the heat below
/// which it goes out.
pub const FLARES: f64 = 0.25;
pub const CATCHES: f64 = 0.2;
pub const GOES_OUT: f64 = 0.08;
/// What a tick of a full blaze leaves nothing of: shares of grass, leaves and heaps, and of trees; and
/// how much of the strength of a home and of the wood in a wall.
pub const BURNS_GRASS: f64 = 0.10;
pub const BURNS_TREES: f64 = 0.03;
pub const BURNS_WOOD: f64 = 0.03;
/// Nutrients in the ash that a tick of a full blaze leaves.
pub const ASH: f64 = 0.004;
/// Heat of a tended fire for what grows on its own tile.
pub const HEARTH_HEAT: f64 = 0.2;
/// Odds a tick that a full blaze passes to a tile beside it that is all dry fuel, and that a tended
/// fire does. With the wind behind it that is so many times more, and against it so many less.
pub const PASSES_ON: f64 = 0.12;
pub const SPARKS: f64 = 0.0008;
pub const FANNED: f64 = 2.0;
/// Wound that a tick in a full blaze deals.
pub const SCORCHES: f64 = 0.05;

/// How fast trees grow in a warm tick [scaled: from saplings to a wood in some three warm days],
/// and what there is of them where all are gone.
pub const TREES_GROW: f64 = 0.0025;
pub const SEED_TREES: f64 = 0.03;
/// Loads of green wood that go into the ground in a tick of planting, how many trees come of a load, and how
/// many one sets on a tile: a fifth of a wood [chosen, so that no wood is won by setting it alone].
pub const CUTTINGS: f64 = 0.1;
pub const TREES_SET: f64 = 0.2;
pub const YOUNG_WOOD: f64 = 0.2;
/// Tiles that seeds of grown trees get to.
pub const SEEDS_FLY: i32 = 2;
/// How much of a load young trees give, at the least, next to grown ones.
pub const THIN: f64 = 0.5;
/// Ticks that a tree lives [scaled: 120 years of a body's life], up to how many times that it stands if
/// no storm comes, and how much of the wood on a tile is that of its oldest trees. How much of what fell
/// rots in a tick, half in a day and a half, and what the soil has of a tile full of it.
pub const TREES_LIVE: f64 = 14_400.0;
pub const STANDS_DEAD: f64 = 1.1;
pub const OLD_ONES: f64 = 0.6;
pub const LOGS_ROT: f64 = 0.0006;
pub const LOG_FEEDS: f64 = 0.1;
/// How fast reeds grow.
pub const REEDS_GROW: f64 = 0.015;
/// Loads of wood on a tile that is all wood, what is left when no more can be cut, how much makes a
/// wood, with its cover and its slow paths, and below how much that is gone.
pub const LOADS_EACH: f64 = 4.0;
pub const TWIGS: f64 = 0.06;
pub const A_WOOD: f64 = 0.5;
pub const CLEARED: f64 = 0.25;
/// Trees so young are no timber and not worth felling, so they are left and grow again from there, and a stump
/// puts out shoots for so many ticks after its tree was cut [real: a cut hazel or ash does for decades; scaled to two
/// years, since most of them are eaten or die off].
pub const SPARED: f64 = 0.2;
pub const STUMPS_LIVE: i32 = 2 * YEAR;
/// Water in the ground that a full wood wants where none comes up by itself.
pub const TREES_WANT: f64 = 0.45;
/// How large a planted shoot is, from when on it counts as a young tree, and how many ticks of growth
/// a tick of care is worth.
pub const PLANTED: f64 = 0.08;
pub const YOUNG_FROM: f64 = 0.05;
pub const TREE_TENDED: f64 = 8.0;
/// Share of a tile's wood that a grown grazer bites off young trees in a tick.
pub const NIBBLES: f64 = 0.002;

/// How much looser a tick of work with bare hands makes the ground, from 0 to 1. A perfect tool doubles it.
pub const TILLS: f64 = 0.10;
/// Ticks in which ground that nobody works sets to a third.
pub const TILLED_LASTS: f64 = 1500.0;
/// Below this no wild tree is kept out.
pub const WORKED: f64 = 0.1;
/// How much faster plants grow on the loosest ground.
pub const LOOSE: f64 = 0.4;
/// Share of the nutrients of loose ground that a tick of storm washes down a slope.
pub const WASHES: f64 = 0.00075;
/// Share of its nutrients that a plant draws from each of the four tiles beside it.
pub const ROOTS_REACH: f64 = 0.12;
