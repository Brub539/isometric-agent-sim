//! Winds that turn with the seasons, and boats. A boat is what its parts make it: to change what boats can
//! do, change BOAT_PARTS.

/// The wind of a year goes once around: it blows hardest in spring, from the side that the rain comes from, and
/// in autumn back. In summer and winter it blows across, so much as hard [real idea: the monsoon; the sizes are chosen].
pub const WIND_ASIDE: f64 = 0.7;
/// Gusts and calms on top of that: one standard deviation, next to a full wind of 1, and the ticks for which they last.
pub const GUSTS: f64 = 0.25;
pub const GUST_LASTS: f64 = 250.0;
/// How many times as hard it blows in a storm.
pub const STORM_WIND: f64 = 1.9;

/// One kind of part. Loads are those that a person carries on the shoulder.
pub struct BoatPart {
    pub name: &'static str,
    /// The most of them for each length of hull, rounded up, and in all.
    pub per_hull: f64,
    pub most: u8,
    /// Loads of wood that go into it, and ticks of work.
    pub wood: f64,
    pub work: f64,
    /// Loads that it weighs itself.
    pub weight: f64,
    /// Loads of goods that it makes room for, or takes the room of.
    pub room: f64,
    /// People who find a place, those who can row at a time, and sails.
    pub seats: i32,
    pub oars: i32,
    pub sails: f64,
    /// The share of the waves that it keeps out, on each length of hull.
    pub dry: f64,
}

pub const HULL: usize = 0;
pub const BENCH: usize = 1;
pub const MAST: usize = 2;
pub const HOLD_BELOW: usize = 3;
/// A cabin with a roof on it, which keeps rain and cold off.
pub const ROOF: usize = 4;
pub const BOAT_KINDS: usize = 5;
/// The one table of what boats are made of [chosen].
#[rustfmt::skip]
pub const BOAT_PARTS: [BoatPart; BOAT_KINDS] = [
    BoatPart { name: "hull",  per_hull: 1.0, most: 5, wood: 2.0, work: 60.0, weight: 1.0,  room: 4.0,   seats: 2, oars: 1, sails: 0.0, dry: 0.0 },
    BoatPart { name: "bench", per_hull: 1.0, most: 5, wood: 0.5, work: 20.0, weight: 0.2,  room: -0.5,  seats: 1, oars: 2, sails: 0.0, dry: 0.0 },
    BoatPart { name: "mast",  per_hull: 0.5, most: 3, wood: 1.0, work: 40.0, weight: 0.4,  room: -0.25, seats: 0, oars: 0, sails: 1.0, dry: 0.0 },
    BoatPart { name: "hold",  per_hull: 1.0, most: 5, wood: 0.75, work: 30.0, weight: 0.3, room: 2.0,   seats: 0, oars: 0, sails: 0.0, dry: 0.4 },
    BoatPart { name: "roof",  per_hull: 0.5, most: 3, wood: 1.0, work: 45.0, weight: 0.4, room: -0.25, seats: 0, oars: 0, sails: 0.0, dry: 0.1 },
];

/// What a grown body weighs, in loads, and a full armful of food.
pub const BODY_LOAD: f64 = 1.5;
/// Biomass of food that takes as much room as a load, loose, and the room that a barrel takes with all that is in it.
pub const FOOD_LOAD: f64 = 3.0;
pub const BARREL_LOAD: f64 = 0.5;
/// The share of its pace that a barrel takes from whoever carries it.
pub const CASK_SLOWS: f64 = 0.25;
/// The most loads for each one of room that anybody dares to put in.
pub const HEAPED: f64 = 1.3;

/// Tiles a tick of one rower in an empty boat of one length: about the pace of a walk [real: a laden canoe
/// goes 4 to 6 km an hour, as fast as people walk].
pub const ROW_SPEED: f64 = 0.28;
/// Units a tick that rowing burns, about as much as walking [real: both about four times the resting rate].
pub const ROW_COST: f64 = 0.05;
/// Tiles a tick under one sail before a full wind.
pub const SAIL_SPEED: f64 = 0.42;
/// How much of a sail a cloak held up is, for boats that have no mast. It only serves before the wind.
pub const CLOAK: f64 = 0.2;
/// The most that a hull of one length does, tiles a tick. Longer ones do more, by the root of their length [real].
pub const HULL_SPEED: f64 = 0.45;
/// Tiles a tick that a full wind pushes a boat with no sail up.
pub const WINDAGE: f64 = 0.03;
/// The hull itself resists as much as so many loads weigh.
pub const HULL_DRAG: f64 = 2.0;
/// Tiles a tick from which on the patient and the hasty let the wind do the work.
pub const GOES_WELL: [f64; 2] = [0.32, 0.16];

/// Tiles from the shore at which waves are as high as they get.
pub const OPEN_WATER: f64 = 4.0;
/// Waves so high do nothing yet, how much more of them comes in over a full boat than over an empty one, and the
/// share of a boat that fills in a tick for each one above.
pub const RIDES: f64 = 0.9;
pub const LOW_IN_THE_WATER: f64 = 1.2;
pub const SHIPS_WATER: f64 = 1.0 / 130.0;
/// The share that one who bails takes out in a tick, and how full it has to be for that to come before rowing.
pub const BAILS: f64 = 1.0 / 45.0;
pub const BAIL_FIRST: f64 = 0.35;
/// Water in a boat: loads when it is full, for each length.
pub const FULL_OF_WATER: f64 = 4.0;
/// Of a sound hull: worn in a tick in the water, how many times that in a storm on open water, and by going
/// down a fall. Below LEAKS water comes in by itself.
pub const HULL_WEARS: f64 = 1.0 / 16_000.0;
pub const STORM_STRAINS: f64 = 12.0;
pub const FALL_BREAKS: f64 = 0.25;
pub const LEAKS: f64 = 0.3;
pub const LEAKING: f64 = 1.0 / 400.0;
/// Share of the wood of a hull that mends it from nothing, and how worn it has to be for anybody to begin.
pub const MENDS: f64 = 0.5;
pub const WORTH_MENDING: f64 = 0.7;

/// Tiles of water that have to hang together for anybody to think of a boat.
pub const ROOM_TO_SAIL: usize = 24;
/// Tiles from which a boat is found, its own and that of others.
pub const KNOWS_BOATS: f64 = 24.0;
pub const SEES_BOATS: f64 = 8.0;
/// Ticks for which one waits for others to come aboard, and tiles from which they are waited for.
pub const WAITS_FOR_CREW: i32 = 50;
pub const CREW_FROM: f64 = 10.0;
/// Ticks after which a boat that nobody of the family has used is anybody's.
pub const BOAT_LEFT: i32 = 4800;
/// The odds that the most careless leave without tying it up.
pub const FORGETS_ROPE: f64 = 0.15;
/// How much longer a way has to be on foot for legs to take a boat that lies there, and tiles below which nobody thinks of it.
pub const WORTH_BOARDING: f64 = 1.3;
pub const TOO_NEAR_TO_SAIL: i32 = 10;
/// Shores across the water that somebody with a boat weighs at a time.
pub const SHORES: usize = 4;

/// So many tiles somebody swims to an empty boat that lies off the shore.
pub const SWIMS_AFTER: f64 = 4.0;
