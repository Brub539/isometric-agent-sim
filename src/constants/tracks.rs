//! A mine that a village develops, step by step: a hole, rails and a cart in it, and a track from there to the store. What is
//! below ground stands in below.rs. A tile is 100 m, and a load what one back carries.
//!
//! Wagonways of wood ran out of the mines of the Alps from the 1500s on: one man pushed a truck ("Hund") that held about
//! what three carried [Agricola 1556 says half as much again as a wheelbarrow, on planks with no flange], and a horse on
//! wooden rails drew two to four times what it drew on a road [Lewis 1970, from memory]. The numbers here are chosen.

/// Loads that have to have come out of a mine before its village makes a cart for it, and before a track is thought of.
pub const WORTH_A_CART: f64 = 1.0;
pub const WORTH_A_TRACK: f64 = 3.0;
/// Loads of wood in a cart, and ticks of work to make one.
pub const CART_WOOD: f64 = 0.8;
pub const CART_WORK: f64 = 16.0;
/// The same for a tile of track out of doors, and how many times as much where it goes up or down a level.
pub const TRACK_WOOD: f64 = 0.12;
pub const TRACK_WORK: f64 = 5.0;
pub const RAMP: f64 = 2.0;
/// The same for a bridge of posts that carries it over a tile of a river or a lake, and people with it.
pub const BRIDGE_WOOD: f64 = 2.0;
pub const BRIDGE_WORK: f64 = 30.0;
/// Loads of ore that somebody pushes, and that go behind an ox.
pub const PUSHED: f64 = 4.0;
pub const DRAWN: f64 = 10.0;
/// The pace that is left behind an empty cart and a full one, for somebody who pushes and with an ox. Below ground it is
/// on top of ROLLS.
pub const PUSH_PACE: [f64; 2] = [1.0, 0.75];
pub const OX_PACE: [f64; 2] = [1.0, 0.9];
/// What each load in a cart weighs for whoever pushes it, next to LOAD_WEIGHT on a back.
pub const PUSH_WEIGHT: f64 = 0.1;

/// How sound a tile of track has to be for a cart to get over it, and below which somebody is sent to mend it.
pub const CARRIES_CARTS: f64 = 0.25;
pub const MEND_TRACK: f64 = 0.5;
/// What it loses to weather in a tick, to each load that rolls over it, to a tick under water and to one in a fire.
pub const TRACK_ROTS: f64 = 1.0 / 40_000.0;
pub const TRACK_WEARS: f64 = 0.0015;
pub const TRACK_SWEPT: f64 = 0.002;
pub const TRACK_BURNS: f64 = 0.05;
/// What marks out where a track will be: nobody builds or sows there from then on.
pub const PEGGED: f64 = 1e-3;

/// Tiles that a track may be long, and around the two ends of it where a way for it is looked for.
pub const TRACK_LONG: usize = 48;
pub const TRACK_AROUND: i32 = 12;
/// What makes a tile dearer for a track than one in a lane: open ground, one under trees, one among homes, fields or pens, one of fresh water, and a ramp of one level or two.
pub const OFF_LANE: u32 = 4;
pub const THROUGH_WOOD: u32 = 12;
pub const THROUGH_LOTS: u32 = 25;
pub const OVER_WATER: u32 = 50;
pub const UP_A_LEVEL: [u32; 3] = [0, 12, 36];
/// Ticks between two looks at whether the way is still free.
pub const LOOKS_AT_TRACKS: i32 = 50;

/// Hands on one track or cart at once.
pub const TRACK_HANDS: usize = 3;
/// Loads that have to lie at the entrance for somebody to come for them with a cart, and tiles from which an ox is fetched
/// for that.
pub const HEAP_FOR_A_CART: f64 = 2.0;
pub const OX_NEAR: f64 = 9.0;
/// Tiles that somebody goes out of its way for a cart.
pub const CART_DETOUR: f64 = 4.0;
/// Tiles from which a cart is at hand.
pub const AT_CART: f64 = 1.6;
