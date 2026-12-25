//! Walls, doors and towers. There is one thing only: loads of wood and stone set down on a tile, with
//! or without a door. How much of what, and where, makes it a fence, a wall, a tower or a gate.

/// Levels that each load raises a tile. One keeps animals in or out and can be seen and shot over,
/// two hide a person, four are a tower.
pub const LOAD_RISE: f64 = 0.5;
/// Most loads on a tile, and how many of them can be wood: higher than that it does not carry.
pub const MOST_LOADS: f64 = 6.0;
pub const MOST_WOOD: f64 = 4.0;
/// Ticks that a grown body with free hands takes to climb one level. It goes with the square of the
/// height: 25 for a fence, 400 for a tower [chosen: a tile of grass takes 4].
pub const CLIMB: f64 = 100.0;
/// Units of energy a tick of climbing costs a reference body.
pub const CLIMB_COST: f64 = 0.08;
/// Levels that nobody climbs, or jumps down.
pub const TOO_HIGH: f64 = 3.0;
/// Loads that a hunter does not jump over. A grazer stops at the first.
pub const LEAP: f64 = 2.0;
/// Levels of body that a wall hides of whoever stands on it: teeth, or the tops of the logs.
pub const PARAPET: f64 = 0.5;

/// Share of a load that a tick of work wins from the forest or from rock with bare hands, and what a
/// perfect tool adds: 17 ticks and 6 for wood, 33 and 12 for stone [chosen].
pub const WINNING: [f64; 2] = [0.06, 0.03];
pub const TOOL_WINNING: [f64; 2] = [0.11, 0.055];
/// Share of its pace that a load takes from whoever carries it, and its weight next to a body.
pub const LOAD_SLOWS: [f64; 2] = [0.2, 0.4];
pub const LOAD_WEIGHT: [f64; 2] = [0.3, 0.6];
/// Share of the work of setting one load down in its place that is done in a tick: 4 ticks for
/// wood, 8 for stone, and 8 for hanging a door.
pub const LAYING: [f64; 2] = [0.25, 0.125];
pub const HANGING: f64 = 0.125;
/// Loads that whoever knows how a wall is tied takes out of it in a tick.
pub const UNTIES: f64 = 0.125;
/// Loads of wood that a blow of a reference body with bare hands breaks, and how many times more a
/// load of stone and a door withstand.
pub const HACKS: f64 = 0.03;
pub const STONE_HOLDS: f64 = 5.0;
pub const DOOR_HOLDS: f64 = 1.0;
/// Share of a load of wood and of stone that the weather takes in a tick, and how many times that in
/// a storm: some 5 years and 50.
pub const WOOD_ROTS: f64 = 1.0 / 6000.0;
pub const STONE_WEARS: f64 = 1.0 / 60_000.0;
/// Loads of wood that a fire beside it burns out of a wall in a tick.
pub const WALL_BURNS: f64 = 0.01;
/// C that a wall one level high keeps out of the cold for the tile behind it, where the wind comes
/// from and on each of the other sides [real idea: shelter belts and walled gardens].
pub const LEE: f64 = 3.0;
pub const LEE_ASIDE: f64 = 1.0;
/// Tiles of closed ground up to which it is still felt as closed.
pub const YARD_MOST: usize = 100;

/// Tiles that someone with a load, or beside a wall, can choose one from: its own and those up to two
/// steps away.
pub const NEAR_TILES: usize = 25;
/// Ticks for which one goes on with a piece of work on a chosen tile, the way there included.
pub const JOB: u8 = 16;
