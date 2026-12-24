//! The numbers of isosim/settings.py. tests/test_parity.py fails if the two ever disagree.

pub const WATER: u8 = 0;
pub const SAND: u8 = 1;
pub const GRASS: u8 = 2;
pub const LEVELS: i32 = 9;
pub const MIN_SIZE: usize = 12;
pub const MAX_STEP: i32 = 1;

pub const DAY: i64 = 400;
pub const DAYLIGHT: f64 = 0.6;
pub const SUN_SLOPE: f64 = 3.0;

pub const GROWTH: [f64; 5] = [0.0, 0.45, 1.0, 0.35, 0.12];
pub const SEED_SPREAD: f64 = 0.6;
pub const SPREAD_REACH: usize = 2;
pub const FOOD_ENERGY: f64 = 30.0;

pub const MAX_AGE: i32 = 1500;
pub const MATURE: i32 = 200;
pub const BASAL_COST: f64 = 0.14;
pub const CHILL_COST: f64 = 0.12;
pub const BASE_SPEED: f64 = 0.25;
pub const SPEED: [f64; 5] = [0.40, 0.80, 1.20, 0.70, 0.50];
pub const EFFORT: [f64; 5] = [1.60, 0.60, 0.30, 0.80, 1.00];
pub const MOVE_COST: f64 = 0.15;
pub const CLIMB_COST: f64 = 0.80;
pub const CURRENT: f64 = 0.10;

pub const HACNS1: usize = 0;
pub const BIPEDALISM: usize = 1;
pub const DIET: usize = 2;
pub const BOND: usize = 3;
pub const N_GENES: usize = 4;
pub const LIMB_UPKEEP: f64 = 0.05;

pub const SIGHT: i32 = 10;
pub const WINDOW: usize = 4;
pub const NEAREST: usize = 4;

pub const HUDDLE_REACH: f64 = 2.5;
pub const HUDDLE_WARMTH: f64 = 0.7;
pub const VOICE_REACH: f64 = 12.0;
pub const GIVE_REACH: f64 = 3.0;
pub const GIVE_SHARE: f64 = 0.3;
pub const STRANGER: f64 = 0.5;

pub const MATE_REACH: f64 = 2.5;
pub const BIRTH_COST: f64 = 20.0;
pub const BIRTH_YIELD: f64 = 0.9;
pub const BIRTH_FULL: f64 = 0.6;
pub const BIRTH_REST: i32 = 120;
pub const MUTATION_RATE: f64 = 0.3;
pub const MUTATION_SIZE: f64 = 0.08;
pub const TOURNAMENT: usize = 3;

const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub const DX: [f64; 9] = [0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D];
pub const DY: [f64; 9] = [0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D];
pub const N_ACTIONS: usize = 9;
pub const STEP_TO_ACTION: [u8; 9] = [6, 5, 4, 7, 0, 3, 8, 1, 2];

pub const LIVING: u8 = 0;
pub const STARVED: u8 = 1;
pub const OLD_AGE: u8 = 2;

// Layout of an observation: DENSE ordinary numbers, then four close-ups of zeros and ones that
// travel as bits.
pub const SIDE: usize = 2 * WINDOW + 1;
pub const CELLS: usize = SIDE * SIDE;
pub const SEEN_SLOW: usize = CELLS;
pub const SEEN_NEAREST: usize = 2 * CELLS;
pub const SEEN_TOLD: usize = SEEN_NEAREST + 4 * NEAREST;
pub const SEEN_GROUP: usize = SEEN_TOLD + 3;
pub const SEEN_MATE: usize = SEEN_GROUP + 4;
pub const SEEN_SKY: usize = SEEN_MATE + 4;
pub const SEEN_GENES: usize = SEEN_SKY + 3;
pub const SEEN_BODY: usize = SEEN_GENES + N_GENES;
pub const DENSE: usize = SEEN_BODY + 10 + N_ACTIONS;
pub const SPARSE: usize = 4 * CELLS;
pub const OBS: usize = DENSE + SPARSE;
pub type Bits = [u64; SPARSE.div_ceil(64)];

/// One kind of world: sizes, food supply and the switches for its parts.
#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    pub slots: usize,
    pub food: usize,
    pub regrow: f64,
    pub births: bool,
    pub sun: bool,
    pub genetic: bool,
    pub social: bool,
    pub selection: u8,
    pub crossover: u8,
    pub mutation: u8,
}
