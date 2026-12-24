//! Hunters and grazers.

// --- animals ---

pub const STALKER: u8 = 0;
pub const CHASER: u8 = 1;
pub const GRAZER: u8 = 2;
pub const BOAR: u8 = 3;

/// Which kind each animal slot belongs to, repeating.
pub const HERD: [u8; 6] = [0, 2, 1, 2, 3, 2];

/// Tiles a tick.
pub const RUN: [f64; 4] = [0.42, 0.34, 0.3, 0.3];

/// Tiles at which it notices prey, or a threat for the grazer.
pub const NOTICE: [f64; 4] = [4.0, 8.0, 3.5, 0.0];

/// Ticks it can keep running.
pub const STAMINA: [i32; 4] = [14, 45, 25, 40];

/// Ticks before it can run again.
pub const RECOVER: [i32; 4] = [120, 90, 20, 40];

/// Of a wound that kills a reference body.
pub const BITE: [f64; 4] = [0.45, 0.3, 0.0, 0.25];

/// Wounds it can take.
pub const TOUGH: [f64; 4] = [1.6, 1.2, 0.8, 1.5];

/// Biomass left when it is killed.
pub const MEAT_ON: [f64; 4] = [0.0, 0.0, 1.0, 1.8];

/// Units a tick, for the two that hunt.
pub const ANIMAL_COST: f64 = 0.08;
pub const ANIMAL_FULL: f64 = 160.0;

/// Splits its energy with a young one above this.
pub const ANIMAL_BIRTH: f64 = 120.0;
pub const KILL_MEAL: f64 = 70.0;

/// Ticks a hunter sleeps after a meal.
pub const KILL_SLEEP: i32 = 260;

/// Units a tick for the two that graze.
pub const GRAZING: f64 = 0.15;

/// Tiles a tick when nothing is happening.
pub const ROAM: f64 = 0.12;
pub const CRY_ODDS: f64 = 1.0 / 25.0;

/// Tiles from which a stalker in cover can be seen.
pub const COVER_SIGHT: f64 = 2.5;

/// Hunters leave groups this large alone.
pub const MOBBING: usize = 3;

/// Wound a reference body can deal an animal.
pub const STRIKE: f64 = 0.30;

/// And another forager, who also drops what it holds.
pub const BLOW: f64 = 0.08;

/// Share of a blow that comes back: fights hurt both.
pub const STRUCK_BACK: f64 = 0.75;

/// Units.
pub const STRIKE_COST: f64 = 0.3;

/// Per tick, one swims over when a kind has died out.
pub const RETURN_ODDS: f64 = 1.0 / 2500.0;
