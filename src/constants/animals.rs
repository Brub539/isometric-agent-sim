//! The animals. Lists go by kind: wolf, cattle, boar, snake. See circle.rs for who eats whom.

/// Light below which hunters hunt, from 0 to 1.
pub const HUNTS_BELOW: f64 = 0.5;
/// Runs its prey down.
pub const HUNTER: u8 = 0;
/// Eats grass, and is eaten.
pub const GRAZER: u8 = 1;
/// Which kind each of the first animals is, repeating.
pub const HERD: [u8; 5] = [GRAZER, HUNTER, GRAZER, GRAZER, GRAZER];

/// Tiles a tick, for an animal of average speed.
pub const RUN: [f64; 4] = [0.34, 0.30, 0.31, 0.10];
/// Tiles at which one of average sight notices prey, or a threat for the grazer.
pub const NOTICE: [f64; 4] = [8.0, 3.5, 3.5, 4.0];
/// Ticks it can keep running, and ticks before it can run again.
pub const STAMINA: [i32; 4] = [45, 25, 25, 60];
pub const RECOVER: [i32; 4] = [90, 20, 20, 40];
/// Of a wound that kills a reference body.
pub const BITE: [f64; 4] = [0.3, 0.0, 0.3, 0.6];
/// The wound from which a hunter keeps away from people [real idea: wolves that were hunted avoid
/// us]. Without it, people who can fight kill off every hunter within a few years.
pub const WARY: f64 = 0.2;
/// How many times worse a bite is for a grazer: hunters are made for them.
pub const TEARS: f64 = 2.0;
/// Change of speed or sight from parent to young, one standard deviation, and how far they can go.
pub const ANIMAL_MUTATION: f64 = 0.05;
pub const TRAIT_RANGE: (f64, f64) = (0.5, 2.0);

/// Units a tick for an average animal of each kind. Speed counts squared: muscle is dear.
pub const ANIMAL_COST: [f64; 2] = [0.2, 0.06];
/// The share of that which a hunter needs while it lies up by day [real: a resting lion burns well under
/// half of what a hunting one does].
pub const LYING_UP: f64 = 0.4;
pub const ANIMAL_FULL: f64 = 160.0;
/// Bears a young one above this.
pub const ANIMAL_BIRTH: f64 = 120.0;
/// Units a hunter gets out of one kill, and ticks it sleeps after.
pub const KILL_MEAL: f64 = 130.0;
pub const KILL_SLEEP: i32 = 260;
/// Units a tick on full grass, and the share of a tile's grass that takes.
pub const GRAZING: f64 = 0.45;
pub const GRASS_EATEN: f64 = 0.015;
/// Growth of grass per tick. Slower, and herds come and go in waves that hunters do not survive.
pub const GRASS_RATE: f64 = 0.002;
/// Tiles a tick when nothing is happening.
pub const ROAM: f64 = 0.12;
/// Tiles from which a grazer in cover can be seen.
pub const COVER_SIGHT: f64 = 3.0;
/// Hunters leave groups this large alone, unless they have less than this in them.
pub const MOBBING: usize = 3;
pub const DESPERATE: f64 = 45.0;
/// A hunter bears young only where fewer than so many others hunt within so many tiles [real idea:
/// packs hold territories, which keeps them from eating their prey out].
pub const PACK: usize = 2;
pub const TERRITORY: f64 = 20.0;
/// Tiles of land for each herd or hunter that an island starts with, and how many of each kind
/// live together.
pub const TILES_EACH: usize = 100;
pub const TOGETHER: [usize; 2] = [2, 4];
/// Ticks until an animal is grown, and the tiles that a young one stays within of its mother.
pub const GROWN_AT: i32 = 400;
pub const BESIDE: f64 = 1.5;
/// Hunters with more than this in them leave everyone alone.
pub const HUNGRY: f64 = 90.0;
