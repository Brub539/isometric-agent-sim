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

/// Ticks between two rounds of counting who belongs to a village, tiles from its store within which one has
/// to live, and how much less of trust keeps somebody in than lets somebody in.
pub const VILLAGE_EVERY: i32 = 40;
pub const VILLAGE_REACH: f64 = 24.0;
pub const STILL_TRUSTS: f32 = 0.7;
/// Biomass that is kept back for the winter for each of a village's people, unless they settle on something
/// else, and the parts of the year between which it may be used up [chosen: food for half a day].
pub const KEEP_EACH: f64 = 1.0;
pub const WINTER_BEGINS: f64 = 0.6;
pub const WINTER_ENDS: f64 = 0.95;
/// Biomass that anybody hungry may take in a day, half of what a grown person eats; and how full, from 0 to
/// 1, one is at most to count as hungry and as starving.
pub const RATION: f64 = 1.2;
pub const NEEDY: f64 = 0.5;
pub const STARVING: f64 = 0.2;
/// How much more than the planner of a village somebody has to be trusted to become it.
pub const OUTDOES: f32 = 1.2;

/// What is offered first for a job, as a share of the most that is paid for it; ticks in which the offer rises
/// to that while nobody comes; what is left of it each time that somebody does; and ticks between two looks at
/// the board.
pub const OFFERS_FIRST: f64 = 0.4;
pub const OFFERS_RISE: f64 = 400.0;
pub const OFFERS_FALL: f64 = 0.95;
pub const JOBS_EVERY: i32 = 10;
/// Food that whoever watches puts into a store at a time, in biomass: eight days for one grown person.
pub const GIFT: f64 = 20.0;
/// Ticks between two looks of the planner at what is missing.
pub const COUNCIL_EVERY: i32 = 25;
/// Tiles around the store in which the planner counts trees, and full woods there below which some are set.
pub const WOODS_NEAR: i32 = 8;
pub const WOODS_WANTED: f64 = 20.0;
/// Ticks of work that is paid by the time for which one gets the full wage: half a day; and tiles from the
/// place at which one is still at it.
pub const SHIFT: f64 = 400.0;
pub const AT_WORK: f64 = 2.5;
/// Times in a row that a job may be given up before the offer is taken back.
pub const HOPELESS: i32 = 6;
/// Ticks for which one waits for one's pay before one thinks less of the planner.
pub const PAYDAY: i32 = 800;
pub const AFTER_CHEATED: f32 = 0.7;
/// Of what somebody brings to the store so much stays its own, to be fetched again; the rest is everybody's and
/// pays for work [chosen: a fifth for the village].
pub const STAYS_OWN: f64 = 0.8;
/// Grown people without a village who live within half of VILLAGE_REACH of an empty hut, and the families they
/// have to be of, for the hut to become their store.
pub const FOUNDERS: usize = 8;
/// Grown people who have to know each other well enough before whoever watches can have them found a village.
pub const A_VILLAGE: usize = 6;
pub const FOUNDING_FAMILIES: usize = 3;
/// Age from which one can be hired, ticks.
pub const HIRED_FROM: i32 = 720;
