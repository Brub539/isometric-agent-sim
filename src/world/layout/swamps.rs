//! Swamps: wide, flat, wet ground full of small pools, between a river and the hills. Rain runs together there and
//! finds no way out.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::relief::noise;

/// Tiles from its middle to its edge, the least and the most.
const REACH: [f64; 2] = [9.0, 15.0];
/// Share of it that lies under water, as the height of the noise that says where, and how deep.
const POOLS: f64 = 0.33;
const PIT: f64 = 0.02;
/// Rain that its ground holds at least.
const WET: f64 = 0.8;

/// Lays out one, if there is room. `rain` changes. Returns the tiles of its ground, pools and all.
pub(super) fn swamp(draft: &mut Draft, rain: &mut [f64], beds: &[(u32, u32)], mud: &[u32], rng: &mut Rng) -> Vec<u32> {
    let grid = draft.grid;
    let mut taken = vec![false; draft.f.len()];
    mud.iter().chain(beds.iter().map(|b| &b.0)).for_each(|&t| taken[t as usize] = true);
    for m in draft.made.iter().filter(|m| m.wonder & (WATERFALLS | CANYONS | DESERTS | MOUNTAINS) != 0) {
        Draft::around(grid, m.at, m.reach + 3.0, |t, _| taken[t] = true);
    }
    // Low and level land with much rain.
    let mut best: Option<(f64, usize, f64)> = None;
    for _ in 0..400 {
        let t = rng.below(draft.f.len());
        let r = REACH[0] + (REACH[1] - REACH[0]) * rng.unit();
        if draft.inland[t] < 0.8 * r {
            continue;
        }
        let (mut low, mut high, mut free) = (f64::MAX, 0.0f64, true);
        Draft::around(grid, grid.centre(t), r, |n, _| {
            free &= !taken[n] && draft.basin[n] == 0;
            (low, high) = (low.min(draft.f[n]), high.max(draft.f[n]));
        });
        let score = 0.02 * r + rain[t] - 3.0 * (high - low) - draft.f[t];
        if free && best.is_none_or(|(most, ..)| score > most) {
            best = Some((score, t, r));
        }
    }
    let Some((_, middle, r)) = best else { return vec![] };
    let at = grid.centre(middle);
    let (mut bends, mut pits) = (vec![0.0; draft.f.len()], vec![0.0; draft.f.len()]);
    noise(grid, &mut bends, rng, 9.0, 0.5);
    noise(grid, &mut pits, rng, 3.5, 1.0);
    let mut around = vec![];
    Draft::around(grid, at, 1.25 * r, |t, far| around.push((t, far / r + bends[t] - 0.25)));
    let mut heights: Vec<f64> = around.iter().filter(|a| a.1 < 1.0).map(|a| draft.f[a.0]).filter(|&v| v > 0.0).collect();
    heights.sort_by(f64::total_cmp);
    let Some(&lies) = heights.get(heights.len() / 3) else { return vec![] };
    let lies = lies.max(0.03);
    let mut bog = vec![];
    for (t, far) in around {
        if draft.f[t] <= 0.0 || taken[t] || draft.basin[t] > 0 {
            continue;
        }
        let level = Draft::ease(1.1, 0.85, far);
        let pool = far < 0.85 && pits[t] < POOLS;
        draft.f[t] += (lies - if pool { PIT } else { 0.0 } - draft.f[t]) * level;
        if far < 0.95 {
            rain[t] = rain[t].max(WET);
            bog.push(t as u32);
        }
    }
    draft.made.push(Made { wonder: SWAMPS, at, reach: 0.75 * r });
    bog.sort_unstable();
    bog
}
