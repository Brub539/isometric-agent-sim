//! Parents and children.

/// Tiles: a hand's reach, and how far milk goes.
pub const REACH: f64 = 1.5;
pub const MOTHER_REACH: f64 = 3.0;
/// Ticks an infant rides on its mother: 18 months.
pub const CARRIED: i32 = 180;
/// Ticks a child can live on its mother: 3 years [real].
pub const NURSING: i32 = 360;
/// Units a tick.
pub const MILK: f64 = 0.10;

/// Tiles from which a possible partner is noticed, and at which children are conceived.
pub const COURTING: f64 = 25.0;
pub const MATE_REACH: f64 = 2.5;
/// Mean difference in body genes beyond which two cannot have children.
pub const SPECIES_GAP: f64 = 0.30;
/// A parent must be at least this full, as a share of all one can store. From half full on children were born into every
/// shortage, so an island filled up until everybody was hungry [chosen: counted at 0.55, 0.75 and 0.85; and at 0.75 and 0.9 since a
/// full body lasts more than two days: at 0.9 the animals and a steady number of people are still there after four years].
pub const BIRTH_FULL: f64 = 0.9;
/// 45 years, for females [real: menopause a little later].
pub const FERTILE_END: i32 = 5400;
/// Ticks, 9 months [real].
pub const PREGNANCY: i32 = 90;
/// Units: the mother's paid over the pregnancy.
pub const MOTHER_COST: f64 = 10.0;
pub const FATHER_COST: f64 = 2.0;
/// Ticks before the same mother can conceive again: 3.5 years [real].
pub const BIRTH_REST: i32 = 420;
pub const FATHER_REST: i32 = 60;
/// Per gene of the body.
pub const MUTATION_RATE: f64 = 0.3;
pub const MUTATION_SIZE: f64 = 0.08;
/// Ticks for which someone who wants a child goes on wanting it.
pub const WOOING: i32 = 8;
