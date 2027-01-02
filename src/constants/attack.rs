//! Attacks that several carry out together: see src/attack. A tick is 1.8 minutes and a tile 100 m, as elsewhere [all chosen].

/// How many go for one thing at most.
pub const MOST_IN_ATTACK: usize = 6;
/// Tiles at which those are who hear somebody call for company, and somebody who cries out because it is set upon.
pub const HEARS_A_CALL: f64 = 6.0;
pub const HEARS_A_CRY: f64 = 6.0;
/// Wounds at which the timid and the bold have had enough, and how much of that somebody risks from the outset.
pub const NERVE: [f64; 2] = [0.2, 0.4];
pub const DARES: f64 = 1.0;
/// Ticks that the impatient and the patient wait until all are in their places, and keep after one that runs.
pub const WAITS_FOR_ALL: [f64; 2] = [15.0, 35.0];
pub const KEEPS_AFTER_IT: [f64; 2] = [20.0, 60.0];
/// Ticks after which one that nobody sees any more is lost.
pub const OUT_OF_ITS_SIGHT: i32 = 25;
/// How far from it somebody stands who shoots, and who is to stop it, and how far around it they spread at most, in radians.
pub const STANDS_TO_SHOOT: f64 = 3.5;
pub const STANDS_TO_BLOCK: f64 = 2.5;
pub const SPREADS: f64 = 1.2;
/// Tiles from which somebody sees that it is being gone for, and ticks for which whoever struck counts as doing so.
pub const SEES_IT_COME: f64 = 5.0;
pub const STILL_AT_IT: i32 = 10;
/// Tiles at which one gets out of the way of something that charges.
pub const DODGES_AT: f64 = 1.9;
/// Tiles from which one comes to the help of another in the same attack, and how bold or fond of them it has to be.
pub const COMES_TO_HELP: f64 = 7.0;
pub const HELPS_FROM: f64 = 0.15;
/// A wound that it is worth stepping back for, and odds at which an arrow is not wasted.
pub const MINDS_A_KICK: f64 = 0.10;
pub const WORTH_AN_ARROW: f64 = 0.2;
/// What those who stood side by side think of each other, as a share of the way to liking them altogether.
pub const LIKES_WHO_STOOD: f32 = 0.1;
/// And of whoever ran while the others were in for it.
pub const HATES_RUNNERS: f32 = 0.3;
/// How far a charging wolf, bull, boar and snake can turn in a tick, in radians, when it is nearly upon somebody, and from where on.
pub const TURNS_BY: [f64; 4] = [0.5, 0.10, 0.16, 3.0];
pub const CANT_TURN_FROM: f64 = 2.2;
/// Tiles within which a wolf is a threat to whoever has gone for it, whatever it is about.
pub const PROWLS_NEAR: f64 = 3.0;
/// Blows that a wolf takes at most from somebody who tries to drive it off, and doesn't leave that to others.
pub const CAN_DO_HARM: f64 = 5.0;
/// Tiles from which somebody turns on an animal that comes at them, whatever they are about.
pub const STANDS_UP_FROM: f64 = 1.6;
/// Ticks for which somebody has a cry in mind, and odds a tick that it wakes a sleeper.
pub const CRY_RINGS: i32 = 6;
pub const WAKES_AT_A_CRY: f64 = 0.15;
