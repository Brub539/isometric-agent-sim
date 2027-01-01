//! Where the greatest river meets the sea it has laid down flat land in a fan, and runs through it in several arms.
//! There is no better soil anywhere, and none that is under water sooner.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::rivers::{drain, gather};

/// Tiles from where the river parts to its old mouth, and how far the new land reaches out into the sea.
const PARTS: usize = 15;
const OUT: f64 = 9.0;
/// Half of the angle of the fan, as the tangent, and the ways of its arms in the same measure.
const FAN: f64 = 0.95;
const ARMS: [f64; 3] = [-0.62, 0.05, 0.66];
/// Only what lies lower than this has the mud of the river.
const LOW: f64 = 0.06;
/// Tiles from the middle of an arm to its bank.
const ARM: f64 = 0.95;

/// Lays out one. Adds its arms to `beds`, each tile with the one of the river whose water it has, and returns the
/// tiles of its land.
pub(super) fn delta(draft: &mut Draft, rain: &[f64], enough: f64, beds: &mut Vec<(u32, u32)>, rng: &mut Rng) -> Vec<u32> {
    let grid = draft.grid;
    let d = drain(grid, &draft.f, 0.0);
    let flow = gather(rain, &d);
    let mut from = vec![usize::MAX; draft.f.len()];
    for &t in &d.order {
        let down = d.down[t];
        if from[down] == usize::MAX || flow[t] > flow[from[down]] {
            from[down] = t;
        }
    }
    let mouths = d.order.iter().copied().filter(|&t| draft.f[d.down[t]] <= 0.0 && flow[t] > 3.0 * enough);
    let mut mouths: Vec<usize> = mouths.collect();
    mouths.sort_by(|&a, &b| flow[b].total_cmp(&flow[a]));
    for mouth in mouths {
        let mut apex = mouth;
        for _ in 0..PARTS {
            if from[apex] != usize::MAX {
                apex = from[apex];
            }
        }
        let ((ax, ay), (mx, my)) = (grid.centre(apex), grid.centre(mouth));
        let long = (mx - ax).hypot(my - ay);
        // Not among hills, and with room in the sea.
        if long < 8.0 || draft.f[apex] > 0.22 || draft.basin[apex] > 0 || flow[apex] < 0.5 * flow[mouth] {
            continue;
        }
        let (ux, uy) = ((mx - ax) / long, (my - ay) / long);
        let reach = long + OUT;
        let edge = |v: f64, n: usize| v > 6.0 && v < n as f64 - 6.0;
        if !edge(ax + ux * reach, grid.w) || !edge(ay + uy * reach, grid.h) {
            continue;
        }
        let mut bends = vec![0.0; draft.f.len()];
        crate::world::relief::noise(grid, &mut bends, rng, 6.0, 1.0);
        let mut land = vec![];
        let mut arms = vec![];
        for t in 0..draft.f.len() {
            let (x, y) = grid.centre(t);
            let along = (x - ax) * ux + (y - ay) * uy;
            let aside = (y - ay) * ux - (x - ax) * uy;
            if along < 0.0 || along > reach + 3.0 {
                continue;
            }
            let part = aside / (along + 2.0);
            let far = along.hypot(aside) + 5.0 * (bends[t] - 0.5) + 2.5 * part * part;
            if part.abs() > FAN || far > reach || draft.basin[t] > 0 {
                continue;
            }
            // Flat, and hardly above the sea. Its edges run out into what was there.
            let flat = 0.010 + 0.022 * (1.0 - along / reach);
            let mix = Draft::ease(FAN, 0.72 * FAN, part.abs()) * Draft::ease(0.0, 5.0, along);
            let was = draft.f[t];
            draft.f[t] = if was <= 0.0 { flat } else { was + (flat.min(was) - was) * mix };
            if mix > 0.4 && draft.f[t] < LOW {
                land.push(t as u32);
            }
            let wind = 1.6 * (bends[t] - 0.5) * (along / reach);
            for (k, arm) in ARMS.iter().enumerate() {
                if along > 1.0 && (aside - arm * along + (k as f64 - 1.0) * wind).abs() < ARM {
                    arms.push((t as u32, apex as u32));
                }
            }
        }
        // The river itself parts here, and its arms have its water: they lie as low as it does.
        let old = std::iter::successors(Some(apex), |&t| Some(d.down[t]).filter(|&n| n != t)).take(PARTS + 1);
        for t in arms.iter().map(|a| a.0 as usize).chain(old) {
            draft.f[t] = draft.f[t].min(0.009);
        }
        draft.made.push(Made { wonder: DELTAS, at: (mx, my), reach: 0.7 * reach });
        beds.retain(|&(t, _)| !arms.iter().any(|&(a, _)| a == t));
        beds.extend(arms.into_iter().filter(|&(t, _)| t as usize != apex));
        return land;
    }
    vec![]
}
