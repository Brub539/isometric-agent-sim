//! Pots to cook in, and healers. Everything here is [chosen]. Who dies of poison has nearly always
//! eaten food at home that nobody had cooked, and nobody could do anything for the sick.

/// Clay for a batch of pots: ticks that one digs for it at the water's edge with bare hands, loads of wood to bake them, ticks of
/// that beside the hearth, and how many come of it.
pub const CLAY_DUG: f64 = 12.0;
pub const KILN_TAKES: f64 = 0.5;
pub const POTS_BAKED: f64 = 20.0;
pub const POTS_A_BATCH: usize = 6;
/// Ticks that a pot lasts, a year, and the share of the poison that it boils out. A kettle of copper does both better, see below.rs.
pub const POT_LASTS: f64 = 4800.0;
pub const POT_SAFER: f64 = 0.85;
/// Homes without a pot from which on a village wants some baked.
pub const POTS_WANTED: usize = 1;

/// Grown people of a village for each healer, and how many it takes for the first.
pub const A_HEALER_FOR: usize = 20;
pub const FEWEST_TO_HEAL: usize = 6;
/// What an illness or a poison is still going to do to somebody, in wounds, together with those that it has, from which on a healer
/// comes: 1 kills.
pub const WORTH_A_CALL: f64 = 0.3;
/// Ticks at the side of somebody sick for one treatment, those for which it helps, and how long before its end somebody can come again.
pub const TREATS_FOR: f64 = 10.0;
pub const TREATED_FOR: i32 = 200;
pub const COMES_AGAIN: i32 = 20;
/// Tiles from the store within which a healer also goes to those who live in no village.
pub const HEALS_WITHIN: f64 = 24.0;
/// Families fall ill together: so many of the sick in a place are seen to at once, within so many tiles.
pub const TREATS_AT_ONCE: usize = 4;
pub const TREATS_AROUND: f64 = 2.5;
/// The share of the harm that it takes away, by a beginner and by a master, and what is left of that without herbs.
pub const CARE_HELPS: [f64; 2] = [0.5, 0.85];
pub const WITHOUT_HERBS: f64 = 0.5;
/// How many times faster poison leaves a body that is cared for altogether, beyond what it does by itself.
pub const CARE_CLEARS: f64 = 3.0;
/// Herbs are the leaves of wild plants so bitter and no more poisonous than that. Doses that one carries, those picked in a tick, and
/// leaves for each.
pub const HERB_BITTER: f64 = 0.5;
pub const HERB_HARMLESS: f64 = 0.3;
pub const HERBS_CARRIED: f64 = 12.0;
pub const HERBS_A_TICK: f64 = 0.8;
pub const A_DOSE: f64 = 0.05;
/// Tiles from which a healer fetches them, when it has nobody to see to.
pub const HERBS_FROM: i32 = 20;
/// And from which one that has none left fetches some before it goes to the sick.
pub const HERBS_CLOSE: i32 = 10;
/// What a treatment counts for in the turns of a village, in biomass, and how much somebody likes its healer for it.
pub const A_CURE_PAYS: f64 = 0.6;
pub const LIKES_ITS_HEALER: f32 = 0.2;
/// Doses that a healer leaves at each home once its village keeps herbs there, and how much one of them helps whoever takes it at home,
/// beside what a healer does.
pub const HERBS_AT_HOME: f64 = 3.0;
pub const TAKEN_AT_HOME: f64 = 0.5;
