//! Treating food, fire and building.

// --- cause and effect, tools and building ---

/// Each look of plant answers to one treatment, or to none: cracking, soaking or cooking. Which one is a
/// hidden fact. Done right, food gives more and loses its poison, a little with every tick of work.
/// quality gained a tick.
pub const WORK: f64 = 0.12;

/// Biomass lost a tick by the wrong treatment.
pub const SPOIL: f64 = 0.04;

/// What perfect treatment adds to the energy in food [real: cooking adds 0.3 to 0.9].
pub const BETTER: f64 = 0.9;

/// And takes from its poison.
pub const SAFER: f64 = 0.9;

// Odds a tick of lighting a fire, on the island's right ground and elsewhere.
pub const CATCH: f64 = 0.12;
pub const CATCH_RARELY: f64 = 0.005;

/// Ticks one more tick of tending adds.
pub const FUEL: i32 = 80;
pub const FUEL_FULL: i32 = 500;

/// Tiles.
pub const FIRE_REACH: f64 = 2.5;

/// C.
pub const FIRE_WARMTH: f64 = 10.0;

/// Of a fatal wound per tick in a wildfire.
pub const BURN: f64 = 0.06;

/// Biomass used up by planting.
pub const SEEDLING: f64 = 0.12;

/// Of a shelter, a tick.
pub const BUILDING: f64 = 0.02;

/// Lost a tick.
pub const CRUMBLE: f64 = 0.0002;

/// Share of the cold, and of the heat, that a finished one keeps out.
pub const SHELTER_WARMTH: f64 = 0.6;

/// Units a tick, for any of these.
pub const WORK_COST: f64 = 0.08;
