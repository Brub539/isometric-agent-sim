//! Plants, what each kind does to whoever eats it, and eating.

// --- plants ---

/// How readily each ground is colonised.
pub const GROWTH: [f64; 8] = [0.0, 0.0, 0.35, 1.0, 0.85, 0.6, 0.2, 0.08];

/// Units in a full-grown plant, 4 MJ [chosen].
pub const PLANT_ENERGY: f64 = 40.0;

/// Biomass of a seedling, of 1.
pub const SPROUT: f64 = 0.35;

/// Biomass nobody can get at, from which it grows again.
pub const ROOTS: f64 = 0.12;

/// Leftovers smaller than this are nothing.
pub const WITHERED: f64 = 0.04;

/// Ticks between updates of one plant.
pub const PLANT_EVERY: i32 = 10;

/// Logistic growth per tick with everything it needs.
pub const PLANT_RATE: f64 = 0.03;

/// Ticks, on average.
pub const PLANT_LIFE: i32 = 4000;

/// Soil nutrient bound in one unit of new biomass.
pub const HARVEST_NUTRIENT: f64 = 0.10;

/// Share of sprouts that come up near a living plant, as its kind.
pub const SEED_SPREAD: f64 = 0.85;

/// Tiles.
pub const SPREAD_REACH: usize = 3;

/// No kind can be more than one plant in three [real idea: Janzen-Connell].
pub const CROWDING: f64 = 3.0;

// --- the hidden facts ---

/// Eight natures of plant. An island deals them out to eight looks, so nobody can be born knowing
/// which look feeds and which one kills. Columns: energy, poison, bitterness, cure, water.
pub const LOOKS: usize = 8;
pub const STAPLE: u8 = 0;
pub const SWEET: u8 = 1;
pub const ROOT: u8 = 2;
pub const JUICY: u8 = 3;
pub const FILLER: u8 = 4;
pub const POISON: u8 = 5;
pub const SLY: u8 = 6;
pub const HEALER: u8 = 7;
pub const MEAT: u8 = 8;
pub const NATURES: [[f64; 5]; 9] = [
    [1.0, 0.0, 0.0, 0.0, 0.0],
    [1.3, 0.0, 0.0, 0.0, 0.0],
    [0.8, 0.0, 0.0, 0.0, 0.0],
    [0.5, 0.0, 0.0, 0.0, 40.0],
    [0.12, 0.0, 0.0, 0.0, 0.0],
    [0.6, 3.0, 1.0, 0.0, 0.0],
    [0.9, 1.8, 0.0, 0.0, 0.0],
    [0.15, 0.0, 0.7, 1.0, 0.0],
    [1.6, 0.0, 0.0, 0.0, 0.0],
];

// Growth of a plant in and out of its own quarter of the year.
pub const IN_SEASON: f64 = 1.5;
pub const OUT_OF_SEASON: f64 = 0.6;

/// Ticks, on average, until one hidden fact changes [chosen: over two lives].
pub const FACTS_HOLD: i32 = 8000;

// --- eating ---

/// Holling's type II: intake = a * b / (1 + a * h * b) for biomass b. It saturates because handling
/// food takes time. The form is [real], the constants [chosen].
/// a, biomass a tick.
pub const SEARCH_RATE: f64 = 0.4;

/// H, ticks for one unit of biomass.
pub const HANDLING: f64 = 10.0;

/// Share of a poison that the most flexible diet can stomach [chosen].
pub const DETOX: f64 = 0.6;

/// Biomass a reference body can hold undigested.
pub const GUT: f64 = 0.9;

/// Biomass a tick that reaches the blood.
pub const DIGEST: f64 = 0.03;

/// Biomass that can be carried.
pub const HANDS: f64 = 0.6;

/// Of a pile, a tick.
pub const ROT: f64 = 0.0015;
