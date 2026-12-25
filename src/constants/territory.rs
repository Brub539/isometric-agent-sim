//! People who know one another, and the signs they leave on the ground.

/// Ticks between two looks at who is with whom, and tiles within which people get to know each other.
pub const MEET_EVERY: i32 = 8;
pub const TALKING: f64 = 4.0;
/// Two who are together know each other half after 150 ticks, two and a half years of a body's life
/// [scaled: about 50 hours make an acquaintance and 200 a friend, Hall 2018].
pub const GETS_TO_KNOW: f32 = 0.045;
/// Ticks between two rounds of forgetting, and what is left after each: half after 600 ticks apart,
/// ten years of a body's life [chosen].
pub const FORGET_EVERY: i32 = 64;
pub const REMEMBERED: f32 = 0.929;
/// From here on somebody counts as known.
pub const KNOWN: f32 = 0.5;
/// How well people know each other who land together.
pub const CAME_TOGETHER: f32 = 0.9;
/// Tiles between two people who land in the same band.
pub const BAND_ACROSS: f64 = 14.0;

/// Signs are kept for blocks of so many tiles across: footprints, cut twigs, ashes, dung. Each block
/// shows the last few people who used it.
pub const BLOCK: usize = 4;
pub const TRAILS: usize = 4;
/// How much fresher eight ticks in a block make the signs of whoever is there, from 0 to 1.
pub const TREADS: f32 = 0.2;
/// Ticks between two rounds of wear, and what is left of tracks after each, in dry weather and in a
/// storm: half are gone after 200 ticks, half a day, or 60 in the rain [chosen].
pub const WEAR_EVERY: i32 = 32;
pub const TRACKS_LAST: f32 = 0.895;
pub const TRACKS_IN_RAIN: f32 = 0.70;

/// What stands somewhere, a home, a wall or a single load, is as plain a sign of its owner as this.
pub const STANDS_FOR: f32 = 0.8;
/// So many people in view count as a crowd.
pub const CROWD: f32 = 5.0;
/// An unknown face catches the eye from this many times as far as a known one.
pub const STRIKING: f64 = 2.0;
/// Ticks for which a door stands open when somebody of the household goes through it: long enough for
/// whoever is right behind.
pub const AJAR: i32 = 1;
/// What is left of knowing each other, as one's own, after a blow.
pub const AFTER_BLOWS: f32 = 0.5;
