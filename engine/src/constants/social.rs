//! What is seen and heard, families and children.

// --- senses ---

/// Tiles by day, 1 km; half of that in the dark.
pub const SIGHT: i32 = 10;

/// Tiles, for animals.
pub const HEARING: f64 = 14.0;

/// And for calls: 2.5 km [real: whistled speech carries further still].
pub const VOICE: f64 = 25.0;

/// Ticks.
pub const TRACKS_LAST: i32 = 250;

// --- social life ---

/// Tiles, for giving and hitting.
pub const REACH: f64 = 1.5;
pub const MOTHER_REACH: f64 = 3.0;

/// Ticks an infant rides on its mother: 18 months.
pub const CARRIED: i32 = 90;

/// Ticks a child can live on its mother: 3 years [real].
pub const NURSING: i32 = 180;

/// Units a tick.
pub const MILK: f64 = 0.10;

/// Sounds without a given meaning.
pub const N_CALLS: usize = 3;

// --- reproduction ---

pub const MATE_REACH: f64 = 2.5;

/// Mean difference in body genes beyond which two cannot have children.
pub const SPECIES_GAP: f64 = 0.30;

/// A parent must be at least this full.
pub const BIRTH_FULL: f64 = 0.55;

/// Ticks, 9 months [real].
pub const PREGNANCY: i32 = 45;

/// Paid over the pregnancy.
pub const MOTHER_COST: f64 = 10.0;
pub const FATHER_COST: f64 = 2.0;

/// Ticks before the same mother can conceive again: 3.5 years [real].
pub const BIRTH_REST: i32 = 210;
pub const FATHER_REST: i32 = 30;

/// Per gene.
pub const MUTATION_RATE: f64 = 0.3;
pub const MUTATION_SIZE: f64 = 0.08;
pub const TOURNAMENT: usize = 3;
