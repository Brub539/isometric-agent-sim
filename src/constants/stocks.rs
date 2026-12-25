//! Water that is carried, and fire that gets away. `[chosen]` where nothing else is said.

/// What a tick of work adds to a pail, from 0 to 1, and what filling it once wears off.
pub const PAIL_WORK: f64 = 0.10;
pub const PAIL_WEAR: f64 = 0.01;
/// Share of the pace that a full pail takes, its weight next to a body, and the share of the hands'
/// room that a pail takes, full or empty.
pub const PAIL_SLOWS: f64 = 0.15;
pub const PAIL_WEIGHT: f64 = 0.2;
pub const PAIL_FILLS: f64 = 0.3;
/// Share of a full pail that whoever carries it loses in a tick of walking.
pub const SPILLS: f64 = 1.0 / 400.0;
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

/// How fast trees grow in a warm tick [scaled: from saplings to a wood in some two years of seasons],
/// and what there is of them where all are gone.
pub const TREES_GROW: f64 = 0.005;
pub const SEED_TREES: f64 = 0.03;
