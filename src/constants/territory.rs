//! People who know one another, and the signs they leave on the ground.

/// Ticks between two looks at who is with whom, and tiles within which people get to know each other.
pub const MEET_EVERY: i32 = 8;
pub const TALKING: f64 = 4.0;
/// Two who are together know each other half after 150 ticks, a little more than a year of a body's life
/// [scaled: about 50 hours make an acquaintance and 200 a friend, Hall 2018].
pub const GETS_TO_KNOW: f32 = 0.0056;
/// How much faster those who do something together get to know each other [chosen].
pub const ALONGSIDE: f32 = 3.0;
/// Ticks between two rounds of forgetting, and what a tick of it takes: half after 600 ticks apart,
/// five years of a body's life [chosen].
pub const FORGET_EVERY: i32 = 64;
pub const FADES: f32 = 0.0011;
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
/// How much fresher a tick in a block makes the signs of whoever is there, from 0 to 1.
pub const TREADS: f32 = 0.025;
/// Ticks between two rounds of wear, and what a tick of it takes from tracks, in dry weather and in a
/// storm: half are gone after 200 ticks, a quarter of a day, or 60 in the rain [chosen].
pub const WEAR_EVERY: i32 = 32;
pub const TRACKS_FADE: f32 = 0.0033;
pub const TRACKS_IN_RAIN: f32 = 0.0094;

/// How many families can have a part of a block at once.
pub const HOLDERS: usize = 6;
/// How much of the land in a block that is still free somebody makes the family's by a tick there,
/// how many times as much when at work, and how much slower that goes with land others have [chosen: a
/// family has half of the block it lives in after a day and most of it after three].
pub const LIVES_THERE: f64 = 0.0007;
pub const WORKS_LAND: f64 = 4.0;
pub const WRESTS: f32 = 0.5;
/// Tiles from home at which it is half as much.
pub const LONG_ARM: f64 = 16.0;
/// What a tick takes from a family's hold: half is gone after two days in which nobody came.
pub const LETS_GO: f32 = 0.00043;

/// What land is worth to whoever holds it. On ground that the family has altogether, somebody finds, picks,
/// cuts and stalks faster by this share, since it knows where everything is, and strikes harder by this one,
/// since it knows where to stand [chosen; residents mostly win against intruders in animals, Kokko 2006].
pub const KNOWS_GROUND: f64 = 0.4;
pub const STANDS_GROUND: f64 = 0.4;
/// The land of a village is that of its families together: so many others count as its own, and ticks between
/// two looks at who they are.
pub const ALLIES: usize = 8;
pub const ALLIES_EVERY: i32 = 64;
/// Somebody sees to it when strangers walk on land of which its family has at least so much.
pub const OWN_LAND: f32 = 0.3;
/// What grows belongs to whoever holds the land. So much more of it than another has somebody to have before it
/// is plain that it is not the other's to take: where land is shared or in dispute, nobody is a thief [chosen].
pub const SHARED_LAND: f32 = 0.4;
/// Nobody looks up again at thefts that follow each other within so many ticks, an eighth of a day [chosen].
pub const GETS_USED_TO: i32 = 100;
/// A notched post says whose land it is while nobody is there: ticks of work with a sharp edge, and the share
/// of a load of wood that goes into it.
pub const POST_WORK: f64 = 10.0;
pub const POST_WOOD: f64 = 0.25;
/// What a sound post does for the hold of a family next to somebody who lives there, and how much of what
/// time takes from that hold it keeps.
pub const POST_SPEAKS: f64 = 0.3;
pub const POST_KEEPS: f32 = 0.75;
/// It is seen from the blocks beside its own, and speaks for them by this share. So nobody puts up a second one
/// of the same side within so many blocks, nor where so much of the land is theirs that everybody knows it.
pub const POST_AROUND: f64 = 0.7;
pub const POSTS_APART: i32 = 2;
pub const PLAINLY_OURS: f32 = 0.8;
/// What weather takes from a post in a tick: it is half gone after three days [chosen]. Below the second it
/// says nothing more, and falls.
pub const POST_WEARS: f32 = 0.00029;
pub const POST_FALLS: f32 = 0.1;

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
