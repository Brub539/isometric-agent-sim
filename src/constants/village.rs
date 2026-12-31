//! Who owns what, the store of a village, and work that is paid for.

/// Ticks between two rounds in which estates are settled, and those after which a claim on weapons that
/// lie in the open lapses: two days [chosen].
pub const ESTATES_EVERY: i32 = 64;
pub const CLAIM_LASTS: i32 = 1600;
