//! Deserts: a great piece of land where hardly any rain falls, and in it a few springs that never fail, each with a
//! ring of green around it. Whoever wants to cross has to know the way from one to the next.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::rivers::{drain, gather};

/// Tiles from its middle to its edge, the least and the most.
const REACH: [f64; 2] = [17.0, 30.0];
/// Share of the rain that is left in it.
const RAIN: f64 = 0.12;
/// Tiles of it for each spring, and tiles between two of them.
const LAND_FOR_A_SPRING: f64 = 420.0;
const BETWEEN: f64 = 13.0;
/// Tiles from the middle of the water to its edge, and how deep it lies in the ground.
const WATER: f64 = 1.5;
const PIT: f64 = 0.03;

/// Lays out one, if there is room. `rain` changes. Returns the tile in the middle of each spring.
pub(super) fn desert(draft: &mut Draft, rain: &mut [f64], enough: f64, mud: &[u32], rng: &mut Rng) -> Vec<u32> {
    let grid = draft.grid;
    let d = drain(grid, &draft.f, 0.0);
    let flow = gather(rain, &d);
    let mut keep = vec![false; draft.f.len()];
    mud.iter().for_each(|&t| keep[t as usize] = true);
    for m in draft.made.iter().filter(|m| m.wonder & (WATERFALLS | CANYONS) != 0) {
        Draft::around(grid, m.at, m.reach + 4.0, |t, _| keep[t] = true);
    }
    // What runs to a waterfall or into a great lake should not dry up.
    let mut feeds: Vec<bool> = draft.basin.iter().map(|&b| b > 0).collect();
    for m in draft.made.iter().filter(|m| m.wonder == WATERFALLS) {
        feeds[m.at.1 as usize * grid.w + m.at.0 as usize] = true;
    }
    d.order.iter().for_each(|&t| feeds[t] |= feeds[d.down[t]]);
    // Somewhere far from the sea with few rivers, and as large as can be.
    let mut best: Option<(f64, usize, f64)> = None;
    for _ in 0..300 {
        let t = rng.below(draft.f.len());
        let r = REACH[0] + (REACH[1] - REACH[0]) * rng.unit();
        if draft.inland[t] < 0.55 * r || draft.f[t] <= 0.0 {
            continue;
        }
        let (mut dry, mut wet, mut taken) = (0.0, 0.0, false);
        Draft::around(grid, grid.centre(t), r, |n, _| {
            taken |= keep[n] || draft.basin[n] > 0;
            dry += (draft.f[n] > 0.0) as u8 as f64;
            wet += (draft.f[n] > 0.0 && flow[n] >= enough) as u8 as f64 + 0.2 * feeds[n] as u8 as f64;
        });
        let score = dry - 25.0 * wet - 900.0 * rain[t];
        if !taken && dry > 600.0 && best.is_none_or(|(most, ..)| score > most) {
            best = Some((score, t, r));
        }
    }
    let Some((_, middle, r)) = best else { return vec![] };
    let at = grid.centre(middle);
    let mut bends = vec![0.0; draft.f.len()];
    crate::world::relief::noise(grid, &mut bends, rng, 11.0, 0.5);
    let mut inside = vec![];
    Draft::around(grid, at, 1.3 * r, |t, far| {
        let far = far / r + bends[t] - 0.25;
        rain[t] *= 1.0 - (1.0 - RAIN) * Draft::ease(1.05, 0.8, far);
        if far < 0.7 && draft.f[t] > 0.0 && draft.inland[t] > 5.0 {
            inside.push(t);
        }
    });
    draft.made.push(Made { wonder: DESERTS, at, reach: 0.7 * r });
    let mut springs: Vec<u32> = vec![];
    let most = (inside.len() as f64 / LAND_FOR_A_SPRING).round().max(2.0) as usize;
    for _ in 0..300 {
        if inside.is_empty() || springs.len() >= most {
            break;
        }
        let t = inside[rng.below(inside.len())];
        let c = grid.centre(t);
        let apart = |&s: &u32| {
            let (x, y) = grid.centre(s as usize);
            (x - c.0).hypot(y - c.1) >= BETWEEN
        };
        let (mut low, mut high, mut river) = (f64::MAX, 0.0f64, false);
        Draft::around(grid, c, 4.0, |n, far| {
            river |= flow[n] >= 0.5 * enough;
            if far < 3.0 {
                (low, high) = (low.min(draft.f[n]), high.max(draft.f[n]));
            }
        });
        if river || low <= 0.03 || high - low > 0.08 || !springs.iter().all(apart) {
            continue;
        }
        // A shallow bowl in level ground.
        Draft::around(grid, c, 3.0, |n, far| draft.f[n] = if far < WATER { low - PIT } else { low });
        draft.made.push(Made { wonder: OASES, at: c, reach: 5.0 });
        springs.push(t as u32);
    }
    springs
}
