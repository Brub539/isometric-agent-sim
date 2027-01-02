//! How much of each kind a village may have: a small start, more for each upgrade that carries it, and a ceiling that nothing
//! passes. More people alone raise no limit, and progress lowers none. This is the one table of it; to change a number, change it
//! here or on a running island with `World::set_earned`. Where people live without a village they have the start. What an upgrade
//! costs and who chooses it stands in planners.rs, and its stage in rise.rs. Homes hang on the center: what each room adds stands in
//! the table of a core building (cores.rs), and here is only their ceiling. All numbers are proposals, tried on
//! islands for ten days and for four years, see results/trials.md.

use super::center::*;
use super::planners::*;
use super::stages::*;

/// An upgrade: a way that runs, or a room of the center. Each has a number: first the ways, then the rooms.
pub const fn way(k: usize) -> usize {
    k
}

pub const fn room(kind: u8) -> usize {
    N_OPENINGS + kind as usize
}

pub const N_UPGRADES: usize = N_OPENINGS + PARTS_OF_CENTER.len();

pub struct Earned {
    pub start: u16,
    /// Which upgrades add to it, and how much.
    pub by: &'static [(usize, u16)],
    pub most: u16,
}

/// Fields where nobody farms any better (FIELDS=0): more land in place of more grain.
pub const FIELDS_BEFORE: Earned = Earned { start: 8, by: &[(way(A_GRANARY_WAY), 6), (way(OXEN_WAY), 12)], most: 32 };

/// In the order of STAGE_KINDS.
pub const EARNED_LIMITS: [Earned; STAGE_KINDS] = [
    // Fields of six beds. Better farming gives more from the same land, and each step of it brings land as well. Since steps are paid for, most
    // villages buy one or two of these, and have to live off what those give them.
    Earned {
        start: 10,
        by: &[(way(OXEN_WAY), 8), (way(DUNG_WAY), 8), (way(WATER_WAY), 6), (way(DITCH_WAY), 8)],
        most: 40,
    },
    // Homes: by the rooms of the center.
    Earned { start: 14, by: &[], most: 140 },
    // Homes being built at once.
    Earned {
        start: 6,
        by: &[(room(HALL), 6), (room(WORKSHOP), 6), (way(STONE_WAY), 6)],
        most: 24,
    },
    // Pieces of wall. Gates and walls around the center join here.
    Earned { start: 12, by: &[(way(TOWER_WAY), 24), (room(WATCH), 24)], most: 120 },
    // Pens.
    Earned { start: 2, by: &[(way(OXEN_WAY), 3)], most: 8 },
    // Granary, charcoal pit, smithy and watchtower: one, once the village has chosen it.
    Earned { start: 0, by: &[(way(A_GRANARY_WAY), 1)], most: 1 },
    Earned { start: 0, by: &[(way(IRON_WAY), 1)], most: 1 },
    Earned { start: 0, by: &[(way(IRON_WAY), 1)], most: 1 },
    Earned { start: 0, by: &[(way(TOWER_WAY), 1)], most: 1 },
];

/// Which trouble a limit makes worse once it is reached: fields and pens feed people, homes shelter them, and walls keep robbers out.
pub const LIMIT_HURTS: [(usize, usize); 4] =
    [(OF_FIELDS, T_HUNGER), (OF_HOMES, T_ROOFS), (OF_WALLS, T_ROBBERS), (OF_PENS, T_HUNGER)];
/// The share of a limit from which on a planner feels it, and how much it then counts that a step raises it. A step is worth 1.5 to 3.4
/// by what else it does.
pub const AT_THE_LIMIT: f64 = 0.9;
pub const RAISES_A_LIMIT: f64 = 2.0;
/// People whom a field of six beds carries through a winter [counted: with 6 for each hardly anybody starves, with 11 one in six].
pub const A_FIELD_FEEDS: f64 = 6.0;
