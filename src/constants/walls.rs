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
/// perfect tool adds: 4 ticks and 2 for wood, 8 and 4 for stone [scaled: a hut is four sides, a door
/// and a roof in 40 ticks, so one side of two loads may cost 10 to 15 with the way there. At three
/// times that no wall paid for itself in the trials].
pub const WINNING: [f64; 2] = [0.25, 0.125];
pub const TOOL_WINNING: [f64; 2] = [0.25, 0.125];
/// Share of its pace that a load takes from whoever carries it, and its weight next to a body.
pub const LOAD_SLOWS: [f64; 2] = [0.2, 0.4];
pub const LOAD_WEIGHT: [f64; 2] = [0.3, 0.6];
/// Share of the work of setting one load down in its place that is done in a tick: 2 ticks for
/// wood and 4 for stone.
pub const LAYING: [f64; 2] = [0.5, 0.25];
/// Loads that whoever knows how a wall is tied takes out of it in a tick.
pub const UNTIES: f64 = 0.25;
/// Loads of wood that a blow of a reference body with bare hands breaks, and how many times more a
/// load of stone and a door withstand.
pub const HACKS: f64 = 0.03;
pub const STONE_HOLDS: f64 = 5.0;
pub const DOOR_HOLDS: f64 = 1.0;
/// Pieces of firewood in a load: each feeds a fire once, or lies on the pile of a home. A load also
/// lasts for so many ticks of building a home where no wood grows, a quarter of a hut.
pub const LOGS: f64 = 4.0;
pub const LOAD_BUILDS: f64 = 10.0;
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
/// Ticks for which one goes on hewing or quarrying, unless the load is full before: half a load is
/// good for nothing.
pub const HAUL: u8 = 9;
