//! Hunters and grazers.

/// Waits in cover, or hunts by night.
pub const STALKER: u8 = 0;
/// Runs its prey down by day.
pub const CHASER: u8 = 1;
/// Eats grass, and is eaten.
pub const GRAZER: u8 = 2;
/// Which kind each of the first animals is, repeating.
pub const HERD: [u8; 8] = [GRAZER, STALKER, GRAZER, GRAZER, CHASER, GRAZER, GRAZER, GRAZER];

/// Tiles a tick, for an animal of average speed.
pub const RUN: [f64; 3] = [0.42, 0.34, 0.30];
/// Tiles at which one of average sight notices prey, or a threat for the grazer.
pub const NOTICE: [f64; 3] = [4.0, 8.0, 3.5];
/// Ticks it can keep running, and ticks before it can run again.
pub const STAMINA: [i32; 3] = [14, 45, 25];
pub const RECOVER: [i32; 3] = [120, 90, 20];
/// Of a wound that kills a reference body.
pub const BITE: [f64; 3] = [0.45, 0.3, 0.0];
/// Change of speed or sight from parent to young, one standard deviation, and how far they can go.
pub const ANIMAL_MUTATION: f64 = 0.05;
pub const TRAIT_RANGE: (f64, f64) = (0.5, 2.0);

/// Units a tick for an average animal of each kind. Speed counts squared: muscle is dear.
pub const ANIMAL_COST: [f64; 3] = [0.2, 0.2, 0.06];
pub const ANIMAL_FULL: f64 = 160.0;
/// Bears a young one above this.
pub const ANIMAL_BIRTH: f64 = 120.0;
/// Units a hunter gets out of one kill, and ticks it sleeps after.
pub const KILL_MEAL: f64 = 60.0;
pub const KILL_SLEEP: i32 = 260;
/// Units a tick on full grass, and the share of a tile's grass that takes.
pub const GRAZING: f64 = 0.45;
pub const GRASS_EATEN: f64 = 0.01;
/// Growth of grass per tick.
pub const GRASS_RATE: f64 = 0.0005;
/// Tiles a tick when nothing is happening.
pub const ROAM: f64 = 0.12;
/// Tiles from which a stalker or a grazer in cover can be seen.
pub const COVER_SIGHT: f64 = 2.5;
/// Hunters leave groups this large alone.
pub const MOBBING: usize = 3;
/// Tiles of land for each herd or hunter that an island starts with, and how many of each kind
/// live together.
pub const TILES_EACH: usize = 100;
pub const TOGETHER: [usize; 3] = [1, 2, 4];
/// Ticks until an animal is grown, and the tiles that a young one stays within of its mother.
pub const GROWN_AT: i32 = 400;
pub const BESIDE: f64 = 1.5;
/// Hunters with more than this in them leave everyone alone.
pub const HUNGRY: f64 = 90.0;
