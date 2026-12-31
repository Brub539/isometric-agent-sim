//! Steps between blocks of ground. Every tile has one flat height, counted in half levels: a load of earth is
//! half a level, and hills go by whole ones. What a body can do about a step depends on how high it is.
//! Heights are in levels, one about as high as a grown person's chest as the page draws it. Sizes are [chosen].

/// Up to this a step is walked, up or down, by people and animals.
pub const WALKED: f64 = 1.0;
/// Half levels up or down that somebody's hands reach, to work on the tile beside.
pub const REACHES: i32 = 3;
/// Up to this people climb it with bare hands, up or down, and animals don't.
pub const CLIMBED: f64 = 2.0;
/// Up to this a hunter leaps, up or down, and lands on its feet.
pub const POUNCES: f64 = 3.0;
/// Levels that a load of earth adds to a tile.
pub const EARTH_RISE: f64 = 0.5;
/// Whoever can get about on so many tiles is not shut in.
pub const ROOM_ENOUGH: usize = 80;
/// Up to this a ladder reaches.
pub const LADDER_REACHES: f64 = 4.0;
/// From higher than this nobody jumps, unless there is water below.
pub const JUMPED: f64 = 4.0;

/// Ticks to climb down, next to climbing up as far; and ticks for each level on a ladder.
pub const CLIMBS_DOWN: f64 = 0.5;
pub const ON_RUNGS: f64 = 6.0;
/// Odds of losing one's hold in a tick of climbing without a ladder, for a rested grown body with free hands by
/// day: about one climb in forty over the highest step that can be climbed. Every handicap adds as much again.
pub const SLIPS: f64 = 0.00025;

/// What a fall does: nothing over one level, a twelfth of a fatal wound over two, a quarter over three, half over
/// four and more than any body stands over seven. [real idea: harm grows with the height of a fall, and half of all
/// who fall from some 15 m die]
pub const FALL_HURTS: f64 = 0.085;
pub const FALL_GROWS: f64 = 1.6;
/// Levels that a fall into water is as if less high.
pub const WATER_BREAKS: f64 = 3.0;

/// Loads of wood in a ladder, share of the work on one that is done in a tick, and the ticks that it lasts.
pub const LADDER_WOOD: f64 = 0.5;
pub const LADDER_WORK: f64 = 1.0 / 12.0;
pub const LADDER_LASTS: f64 = 9000.0;
/// Tiles of level grass that a ladder has to save somebody for it to be worth making, on this one way.
pub const LADDER_SAVES: f64 = 9.0;
/// Tiles around in which somebody looks for a place for one, and ticks between two such looks.
pub const LADDER_WITHIN: i32 = 4;
pub const LOOKS_ROUND: i32 = 60;

/// Most loads of earth that somebody moves to make level ground for a house, and for one more square of a field.
pub const LEVELS_HOUSE: i32 = 4;
pub const LEVELS_FIELD: i32 = 2;

/// Where the land breaks into cliffs: how far apart such places lie, in tiles; from which height of the noise that
/// says so, 0 to 1; over how much of that they grow to their full height; and how many levels of a hill are drawn together into one tall step there.
pub const CLIFFS_APART: f64 = 11.0;
pub const CLIFFS_FROM: f64 = 0.50;
/// Over how much more of that noise a step grows to its full height: towards its ends it gets lower.
pub const CLIFFS_TAPER: f64 = 0.08;
pub const CLIFF: i32 = 3;
