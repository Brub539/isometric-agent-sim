//! Who owns what, the store of a village, and work that is paid for.

/// Ticks between two rounds in which estates are settled, and those after which a claim on weapons that
/// lie in the open lapses: two days [chosen].
pub const ESTATES_EVERY: i32 = 64;
pub const CLAIM_LASTS: i32 = 1600;
/// Ticks for which a family has to stay away before its home is anybody's: a day [chosen].
pub const GIVEN_UP: i32 = 800;
/// What is left of knowing each other, as one's own, after every tick in which somebody is seen to help
/// itself to what is not its own.
pub const AFTER_THEFT: f32 = 0.8;
