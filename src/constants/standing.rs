//! Whom people like and whom they fear, what they tell each other, and how a trade is passed on.

/// Ticks between two looks at who talks and works with whom. All rates by the look are for so many ticks.
pub const TALK_EVERY: i32 = 8;

/// Liking runs from -1 to 1. What each thing does is the share of the way to one end that it goes [all chosen].
pub const LIKES_FOOD: f32 = 0.5;
pub const LIKES_HELP: f32 = 0.03;
/// For every pail that somebody else pours on a fire at one's home, and what those who see a good turn think of it next to
/// whom it was done to, if they are fond of that one.
pub const LIKES_RESCUE: f32 = 0.3;
pub const LIKES_TO_SEE_IT: f32 = 0.3;
pub const LIKES_PAY: f32 = 0.05;
/// Talk makes people like each other only so far.
pub const LIKES_TALK: f32 = 0.01;
pub const TALK_WARMS_TO: f32 = 0.4;
pub const HATES_BLOWS: f32 = 0.6;
/// The same for whoever sees somebody struck whom it knows and likes.
pub const HATES_TO_SEE_BLOWS: f32 = 0.4;
pub const HATES_THEFT: f32 = 0.3;
pub const HATES_CHEATS: f32 = 0.3;
pub const HATES_QUITTERS: f32 = 0.1;
/// Fear runs from 0 to 1: the least and the most that a blow brings, what it brings those who see it, and how much more
/// than its size in wounds.
pub const FEARS_BLOWS: [f32; 2] = [0.15, 0.6];
pub const FEARS_TO_SEE: f32 = 0.25;
pub const WOUND_SCARES: f32 = 4.0;
/// Whoever strikes back fears less.
pub const COURAGE: f32 = 0.8;
/// What a tick takes: half of a liking is gone after 2,400 ticks, twenty years of a body's life, and half of a fear after
/// 600, five years.
pub const LIKING_FADES: f32 = 0.00029;
pub const FEAR_FADES: f32 = 0.00116;
/// Between parents and children, and the least that is left of it as long as neither wronged the other; among those
/// who land together; and between those who have a child together.
pub const LOVES_ITS_OWN: f32 = 0.9;
pub const STAYS_FAMILY: f32 = 0.6;
pub const LANDED_FRIENDS: f32 = 0.4;
pub const LOVES_ITS_PARTNER: f32 = 0.5;

/// How far a listener comes towards what it is told of somebody, if it knows and likes the teller altogether, and how
/// much less it does so where it knows that one itself.
pub const HEARSAY: f32 = 0.25;
pub const KNOWS_BETTER: f32 = 0.7;
/// Views that differ by less than this are not worth telling.
pub const NO_NEWS: f32 = 0.02;
/// Whoever dislikes somebody more than this will have nothing to do with them.
pub const DISLIKES: f32 = -0.3;
/// Years of a body's life from which strength goes, and in which most of it would be gone.
pub const STRONG_UNTIL: f64 = 50.0;
pub const WEAK_AFTER: f64 = 40.0;

/// Ticks of doing that bring one two thirds of the way to mastery, in which two thirds are forgotten, and the pace of a
/// beginner and what mastery adds, by the skill to the power 1.5: a trade that one has begun with pays more than a new
/// one. With a twentieth of its time in a trade somebody gets to .55, with a fifth to .85 [chosen: a craft takes about
/// four years of a body's life].
pub const TRADE_IN: f64 = 90.0;
pub const TRADE_LOST_IN: f64 = 2400.0;
pub const TRADE_PACE: [f64; 2] = [0.75, 1.5];
/// How many times faster somebody learns a trade that they have the greatest gift for, and slower one they have none for.
pub const GIFTED: f64 = 3.0;
/// From here on somebody can teach a trade: beyond what everybody learns by the way.
pub const SKILLED: f64 = 0.35;
/// How much better than another somebody has to be to teach it anything, and how many helpers a master can have.
pub const BETTER: f64 = 0.15;
pub const HELPERS: usize = 2;
/// Ticks of going along with somebody, or of the same work beside them, after which one is their helper, and after which
/// it is over if they no longer work together.
pub const TRIAL: f64 = 24.0;
pub const APART_FOR: i32 = 500;
/// How many times faster a helper learns beside its master, by doing and by handing things; how much faster a master
/// works that has one at hand; and tiles within which it still knows where the other is.
pub const HELPER_LEARNS: f64 = 3.0;
pub const BY_HANDING: f64 = 1.5;
pub const HELPING_HAND: f64 = 0.3;
pub const TIE_REACH: f64 = 24.0;
/// What a helper gets of the liking that people had for its dead master.
pub const SUCCEEDS: f32 = 0.33;

/// Wound from which on somebody is beaten, of 1 that kills, and ticks without a blow of theirs after which they have given up: whoever
/// went for them lets them go then [chosen: of 143 killings on six islands 86 are left, with as many fights].
pub const BEATEN: f64 = 0.6;
pub const HAD_ENOUGH: i32 = 20;
