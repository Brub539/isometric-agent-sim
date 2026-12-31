//! Ground, climate and sunlight.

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
/// One level at a time is walked, in half levels; see steps.rs for what is higher.
pub const MAX_STEP: i32 = 2;
/// A piece of land with less than this share of all dry land, or no fresh water, is not lived on.
pub const ISLE_SHARE: f64 = 0.05;

/// Energy to cross each ground relative to a treadmill [real]: light brush 1.2, heavy brush 1.5,
/// bog 1.8, loose sand 2.1, 15 cm of soft snow 2.5 (Soule & Goldman 1972, as listed for the Pandolf
/// equation). Rock counts as a dirt road, 1.1. Swimming is [chosen].
pub const EFFORT: [f64; 8] = [4.0, 4.0, 2.1, 1.2, 1.5, 1.8, 1.1, 2.5];
/// [chosen], slower where it costs more.
pub const SPEED: [f64; 8] = [0.35, 0.35, 0.8, 1.05, 0.85, 0.65, 0.9, 0.6];

/// C, yearly mean at the shore [chosen: Mediterranean].
pub const SEA_TEMPERATURE: f64 = 23.0;
/// C per level. The real 6.5 C per km would be 0.13 [scaled x10].
pub const LAPSE: f64 = 1.3;
/// Ticks [scaled].
pub const YEAR: i32 = 4800;
/// C either side of the mean: warm summers, and winters in which little grows, with frost in the hills
/// [real: about Naples].
pub const SEASON_SWING: f64 = 8.0;
/// C between night and noon [real: typical for dry land].
pub const DAY_SWING: f64 = 12.0;
/// C that full sun adds for whoever stands in it [real: up to 8 C].
pub const FULL_SUN: f64 = 8.0;
pub const STORM_COOLING: f64 = 5.0;
/// Per tick [chosen].
pub const STORM_ODDS: f64 = 1.0 / 2400.0;
pub const DROUGHT_ODDS: f64 = 1.0 / 7000.0;
/// Fresh water, counted in tiles that are full. Lost to heat from each in a tick, at 25 C;
/// gained in a tick for each tile of land that drains into it.
pub const EVAPORATION: f64 = 0.0004;
pub const RAINFED: f64 = 0.00025;
/// Draughts of a body (100 fill it) in one full tile, and in what a garden gets in a tick.
pub const POOLFUL: f64 = 3000.0;
pub const BUCKET: f64 = 10.0;
/// Mean C of the days below which still water freezes, and the sharpness of a tool that opens it.
pub const FREEZING: f64 = 5.0;
pub const ICE_PICK: f64 = 0.3;
/// Nutrients that a tick of high water leaves on each tile of its banks.
pub const SILT: f64 = 0.00075;
/// Share of the rain that stays in the ground, and how wet the ground is at one, two, three and four
/// tiles from fresh water [real idea: floodplains and gallery forest].
pub const UPLAND: f64 = 0.60;
pub const BANKS: [f64; 4] = [0.80, 0.72, 0.60, 0.45];
/// Ticks between updates of the soil.
pub const SOIL_EVERY: i32 = 40;
/// Share of what is missing that rain makes up for in a tick.
pub const SOAKS: f64 = 0.003;
/// Share of the missing nutrients that comes back in a tick [chosen: fallow land recovers in
/// 12 days].
pub const RENEWAL: f64 = 0.0002;

/// Ticks over which the climate forgets what it was: 60 days, or 20 years of seasons [scaled].
pub const CLIMATE_MEMORY: f64 = 24_000.0;
/// By how much islands differ at most in warmth, C, and in rain, as a share [chosen: about as far apart
/// as Bordeaux and Copenhagen].
pub const CLIMATES: [f64; 2] = [4.0, 0.15];
/// How far the climate wanders: C, and a share of the rain, one standard deviation [chosen: some
/// times what the last centuries saw, and half the step from the last ice age to now].
pub const WARMTH_WANDERS: f64 = 1.5;
pub const RAIN_WANDERS: f64 = 0.15;

/// One winter in so many is a hard one: how many times faster its frost kills, and how much colder
/// it is for each time more, C [chosen].
pub const HARD_ODDS: f64 = 0.2;
pub const HARD: f64 = 4.0;
pub const HARD_COLD: f64 = 1.0;

/// Iron and boulders. On average so many tiles of land go to one place with boulders that can be cut
/// into blocks, and to one with a vein of iron; and tiles that each takes up at most [chosen: close
/// enough for a day's work, too far to have at the door].
pub const QUARRY_EACH: usize = 220;
pub const VEIN_EACH: usize = 600;
pub const VEIN_SPREAD: usize = 4;
/// Tiles from which people know where the next of each is.
pub const KNOWS_MINES: i32 = 28;

/// What a step does to the ground, from 0 for untouched to 1 for bare; the ticks in which two thirds of
/// that grow over; how bare it may be for anything to take root; and how much faster one walks on a path
/// [real idea: trampling and desire paths; the sizes are chosen].
pub const STEP_WEARS: f64 = 0.02;
pub const GROWS_OVER: f64 = 4000.0;
pub const TROD: f64 = 0.35;
pub const PATHS_HELP: f64 = 0.2;

/// Ticks from dawn to dawn.
pub const DAY: i32 = 800;
/// Share of the day with the sun up.
pub const DAYLIGHT: f64 = 0.6;
/// The tick at which people land.
pub const MORNING: i32 = DAY / 10;
/// At noon a shadow is a third as long as its hill is high.
pub const SUN_SLOPE: f64 = 3.0;
