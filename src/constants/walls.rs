//! Walls, doors and towers. There is one thing only: loads of wood and stone set down on a tile, with
//! or without a door. How much of what, and where, makes it a fence, a wall, a tower or a gate.

/// Levels that each load raises a tile. One keeps animals in or out and can be seen and shot over,
/// two hide a person, four are a tower.
pub const LOAD_RISE: f64 = 0.5;
/// Most loads on a tile, and how many of them can be wood: higher than that it does not carry.
pub const MOST_LOADS: f64 = 6.0;
pub const MOST_WOOD: f64 = 4.0;
/// Ticks that a grown body with free hands takes to climb one level. It goes with the square of the
/// height, so two low walls are easier than a high one [chosen: a tile of grass takes 4].
pub const CLIMB: f64 = 30.0;
/// Units of energy a tick of climbing costs a reference body.
pub const CLIMB_COST: f64 = 0.08;
/// Levels that nobody climbs, or jumps down.
pub const TOO_HIGH: f64 = 3.0;
/// Loads that a hunter does not jump over. A grazer stops at the first.
pub const LEAP: f64 = 2.0;
/// Levels of body that a wall hides of whoever stands on it: teeth, or the tops of the logs.
pub const PARAPET: f64 = 0.5;
