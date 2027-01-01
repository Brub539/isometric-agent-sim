//! Several people who move a herd, or hunt one, by a plan that one of them makes. How they do it is laid down here and in
//! world/drives.rs. When somebody sets out for it, people choose.

/// Ticks between two looks around for herds, and how long a herd is remembered where it was seen [chosen: a day].
pub const LOOKS_FOR_HERDS: i32 = 20;
pub const REMEMBERS_HERD: i32 = super::DAY;
/// A sighting older than that is looked at again before anybody is given a place.
pub const SEEN_LATELY: i32 = 40;
/// Up to that age all go there together, and else one goes first.
pub const LOOKS_ALONE: i32 = 200;
/// Tiles from home, or from a pen, at which a herd is worth going for, and from one of a herd to the next.
pub const HERD_WITHIN: f64 = 34.0;
pub const ONE_HERD: f64 = 7.0;
/// Sizes of pens, the largest first, and tiles from home within which a place for one is looked for.
/// The last fills one block of a village that is laid out with lanes.
pub const PEN_SIZES: [[i32; 2]; 4] = [super::PEN, [6, 5], [5, 5], [6, 4]];
pub const PEN_REACH: i32 = 13;
/// Loads of wood in a piece of its fence.
pub const HURDLE: f64 = 0.0625;
/// Cattle that a pen of full size takes. A small one takes fewer.
pub const PEN_ROOM: usize = 6;
/// How many it takes at least, the caller and whoever holds the gate among them, and how many go at most.
pub const FEWEST_HANDS: usize = 3;
pub const MOST_HANDS: usize = 6;
/// Ticks for which a herd that is pressed gets nowhere before people close in on it, tiles at which they then stand around
/// it, ticks for that, and the odds that one which is hemmed in can be held with a rope.
pub const PINNED: i32 = 40;
pub const HEMS_IN: f64 = 2.5;
pub const CLOSES_FOR: i32 = 150;
pub const HOLDS_HEMMED_IN: f64 = 0.5;
/// Calm that each tick on a rope, with somebody beside it, gives an animal: 40 of them make it used to people [chosen].
pub const GENTLED: f64 = 1.0 / 80.0;
/// Tiles from home to which cattle that are used to people go out to graze by themselves.
pub const FAR_PASTURE: f64 = 18.0;
/// How well one has to know somebody to come when that one calls.
pub const COMES_FOR: f32 = 0.25;
/// How many times faster one that is kept gets used to people near it than a wild one, and from how much nearer it still
/// shies away from them until then [real: days, not seasons].
pub const AMONG_PEOPLE: f64 = 10.0;
pub const SHIES_LESS: f64 = 0.45;
/// Calm of an animal that somebody caught and tied up, at least.
pub const TIED_CALM: f64 = 0.3;
/// Ticks between two looks for the way home that an animal on a rope can walk, and how many tiles of it one has in mind.
pub const LOOKS_FOR_WAY: i32 = 8;
pub const WAY_AHEAD: usize = 7;
/// Ticks for which somebody who was called away from a pen, an animal or a lesson goes back to it by itself [chosen: a day].
pub const COMES_BACK_TO: i32 = super::DAY;
/// Tiles from a herd at which some of those who hunt it wait, and at which they have it within reach.
pub const WAITS_OFF: f64 = 9.0;
pub const MEETS_AT: f64 = 3.0;
/// How old one of the cattle is that is given away, in ticks, and how far apart the two homes may lie.
pub const GIVEN_FROM: i32 = 200;
pub const GIVEN_WITHIN: f64 = 20.0;
/// How full of food and water whoever gives a hand with animals has to be: a drive takes half a morning.
pub const FED_ENOUGH: f64 = 0.65;
/// Ticks between two looks at what a family's animals need next, and how many cattle it wants for work and for breeding.
pub const SEES_TO_FARM: i32 = 40;
pub const WANTS_CATTLE: usize = 3;
/// Tiles at which others hear the call.
pub const CALL_REACH: f64 = 16.0;
/// Ticks that a plan holds before it is made anew for where the herd is by then, and that a family waits after one failed.
pub const PLAN_HOLDS: i32 = 60;
pub const NO_DRIVE_FOR: i32 = 300;
/// Ticks for half of them and for all to get to their places, for the herd to come any nearer, and for the whole of it.
pub const GETS_IN_PLACE: [i32; 2] = [50, 130];
pub const NO_NEARER_FOR: i32 = 160;
pub const DRIVES_FOR: i32 = 600;
/// Tiles behind the last of a herd at which people stand who wait, and who press on. Cattle shy at 3.5.
pub const STANDS_OFF: f64 = 5.5;
pub const PRESSES_AT: f64 = 2.4;
/// Tiles between two who walk beside each other, and from a herd to those at its sides.
pub const ABREAST: f64 = 2.6;
pub const AT_ITS_SIDE: f64 = 4.0;
/// Tiles from the gate at which one stands who holds it, out of the way, and from which a herd sees that it is open: it is
/// led there by brush on both sides [real: wings of a drive-in pen].
pub const HOLDS_GATE: f64 = 4.2;
pub const WINGS: u16 = 6;
/// Tiles from the others at which one has broken away.
pub const BREAKS_AWAY: f64 = 11.0;
/// What a tile of way costs a herd: open ground, a wood, a field, and next to a home.
pub const HERD_STEPS: [u16; 4] = [1, 2, 6, 5];
/// Tiles of ground inside a dead end at least, and across its mouth at most.
pub const POCKET_ROOM: usize = 10;
pub const POCKET_MOUTH: usize = 5;
pub const POCKET_REACH: i32 = 6;
