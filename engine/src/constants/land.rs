//! Ground, climate and sunlight.

// --- ground ---

pub const SEA: u8 = 0;
pub const FRESH: u8 = 1;
pub const SAND: u8 = 2;
pub const GRASS: u8 = 3;
pub const FOREST: u8 = 4;
pub const MARSH: u8 = 5;
pub const ROCK: u8 = 6;
pub const SNOW: u8 = 7;

/// Land terraces above the sea.
pub const LEVELS: i32 = 10;
pub const MIN_SIZE: usize = 16;

/// One level at a time; two or more is a cliff.
pub const MAX_STEP: i32 = 1;

/// Energy to cross each ground relative to a treadmill [real]: light brush 1.2, heavy brush 1.5, bog
/// 1.8, loose sand 2.1, 15 cm of soft snow 2.5 (Soule & Goldman 1972, as listed for the Pandolf
/// equation). Rock counts as a dirt road, 1.1. Swimming is [chosen].
pub const EFFORT: [f64; 8] = [4.0, 4.0, 2.1, 1.2, 1.5, 1.8, 1.1, 2.5];

/// [chosen], slower where it costs more.
pub const SPEED: [f64; 8] = [0.35, 0.35, 0.8, 1.05, 0.85, 0.65, 0.9, 0.6];

// --- climate ---

/// C, yearly mean at the shore [chosen: subtropical].
pub const SEA_TEMPERATURE: f64 = 24.0;

/// C per level. The real 6.5 C per km would be 0.13 [scaled x10].
pub const LAPSE: f64 = 1.3;

/// Ticks [scaled].
pub const YEAR: i32 = 1200;

/// C either side of the mean [chosen: continental].
pub const SEASON_SWING: f64 = 8.0;

/// C between night and noon [real: typical for dry land].
pub const DAY_SWING: f64 = 12.0;
pub const STORM_COOLING: f64 = 5.0;

/// Per tick [chosen], like the lines below.
pub const STORM_ODDS: f64 = 1.0 / 1400.0;
pub const DROUGHT_ODDS: f64 = 1.0 / 7000.0;

/// Per tick of storm.
pub const LIGHTNING_ODDS: f64 = 1.0 / 30.0;

/// Ticks between updates of the soil.
pub const SOIL_EVERY: i32 = 40;
pub const FIRE_EVERY: i32 = 3;

/// Updates.
pub const FIRE_LASTS: i32 = 5;

/// Rain, relative to the yearly mean, at which fickle waters run dry.
pub const DRY_BELOW: f64 = 0.80;

// --- sunlight ---

/// Ticks from dawn to dawn.
pub const DAY: i32 = 400;

/// Share of the day with the sun up.
pub const DAYLIGHT: f64 = 0.6;

/// At noon a shadow is a third as long as its hill is high.
pub const SUN_SLOPE: f64 = 3.0;
