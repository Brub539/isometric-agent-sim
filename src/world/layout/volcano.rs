//! A volcano: a cone that stands by itself, with a flat top where its crater is. And springs of hot water, at its foot
//! and in the hills. What a volcano does is in world/volcano.rs.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::relief::noise;

/// Tiles from its middle to its foot, the least and the most, and to the rim of its crater.
const REACH: (f64, f64) = (11.0, 15.0);
const CRATER: f64 = 2.2;
/// How high it stands over the land around.
const HIGH: f64 = 0.95;
/// Hot springs on a map at most, tiles between two of them, from the middle of the water to its edge, and how deep it lies.
const SPRINGS: usize = 4;
const BETWEEN: f64 = 30.0;
const WATER: f64 = 1.6;
const PIT: f64 = 0.03;

/// Raises one, if there is room for it between the sea, the ranges and the lakes.
pub(super) fn volcano(draft: &mut Draft, rng: &mut Rng) {
    let grid = draft.grid;
    let r = REACH.0 + (REACH.1 - REACH.0) * rng.unit();
    let mut best: Option<(f64, usize)> = None;
    for _ in 0..500 {
        let t = rng.below(draft.f.len());
        if draft.inland[t] < 0.8 * r {
            continue;
        }
        let mut free = true;
        Draft::around(grid, grid.centre(t), r + 4.0, |n, _| free &= draft.basin[n] == 0 && draft.f[n] < 0.5);
        // Near a shore rather than in the middle of everything, so that the land behind it stays one.
        let score = rng.unit() - 0.04 * (draft.inland[t] - 1.1 * r).abs();
        if free && best.is_none_or(|(most, _)| score > most) {
            best = Some((score, t));
        }
    }
    let Some((_, middle)) = best else { return };
    let at = grid.centre(middle);
    let mut gullies = vec![0.0; draft.f.len()];
    noise(grid, &mut gullies, rng, 5.0, 1.0);
    Draft::around(grid, at, 1.3 * r, |t, far| {
        if draft.f[t] <= 0.0 {
            return;
        }
        let up = ((r - far.max(CRATER)) / (r - CRATER) + 0.16 * (gullies[t] - 0.5) * (far / r).min(1.0)).clamp(0.0, 1.0);
        let (low, high) = (draft.f[t], draft.f[t].min(0.25) + HIGH * up);
        draft.f[t] = low.max(high);
    });
    // Nothing else is laid out on it.
    for t in 0..draft.f.len() {
        let (x, y) = grid.centre(t);
        draft.inland[t] = draft.inland[t].min(((x - at.0).hypot(y - at.1) - r).max(0.0));
    }
    draft.made.push(Made { wonder: VOLCANO, at, reach: r });
}

/// Lays out hot springs: the first ones at the foot of the volcano, the others high up. `taken`: where none can be.
/// Returns the tile in the middle of each.
pub(super) fn hot_springs(draft: &mut Draft, rain: &[f64], taken: &[bool], rng: &mut Rng) -> Vec<u32> {
    let grid = draft.grid;
    let fire = draft.made.iter().find(|m| m.wonder == VOLCANO).copied();
    let mut found: Vec<(f64, usize)> = vec![];
    for _ in 0..900 {
        let t = rng.below(draft.f.len());
        let c = grid.centre(t);
        let off = fire.map_or(f64::MAX, |m| (c.0 - m.at.0).hypot(c.1 - m.at.1) - m.reach);
        let (mut free, mut low, mut high, mut sea) = (off > 1.0, f64::MAX, 0.0f64, false);
        Draft::around(grid, c, 4.0, |n, far| {
            free &= !taken[n] && draft.basin[n] == 0;
            sea |= draft.f[n] <= 0.0;
            if far < 3.0 {
                (low, high) = (low.min(draft.f[n]), high.max(draft.f[n]));
            }
        });
        if !free || sea || high - low > 0.14 {
            continue;
        }
        // Somewhere with enough rain for something to grow.
        let score = if off < 9.0 { 3.0 } else { 0.0 } + 2.0 * low + 0.4 * rng.unit() - if rain[t] < 0.35 { 1.0 } else { 0.0 };
        found.push((score, t));
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut springs: Vec<u32> = vec![];
    for (_, t) in found {
        let c = grid.centre(t);
        let apart = |&s: &u32| {
            let (x, y) = grid.centre(s as usize);
            (x - c.0).hypot(y - c.1) >= BETWEEN
        };
        if springs.len() >= SPRINGS || !springs.iter().all(apart) {
            continue;
        }
        let mut low = f64::MAX;
        Draft::around(grid, c, 3.0, |n, _| low = low.min(draft.f[n]));
        let low = low.max(PIT + 0.03);
        Draft::around(grid, c, 3.0, |n, far| draft.f[n] = if far < WATER { low - PIT } else { low });
        draft.made.push(Made { wonder: HOT_SPRINGS, at: c, reach: 5.0 });
        springs.push(t as u32);
    }
    springs
}
