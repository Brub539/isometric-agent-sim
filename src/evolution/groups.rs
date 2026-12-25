//! What a watcher makes of it: who belongs together, and who holds which land. Nobody on the island
//! is told any of this, and nothing there depends on it.

use crate::constants::*;
use crate::simulation::World;

/// A group is people who know each other better than others do. Returns a number for each row, the row
/// of one of its members, or -1 where nobody lives.
pub fn groups(w: &World) -> Vec<i32> {
    let a = &w.agents;
    let live: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0).collect();
    let mut of: Vec<i32> = vec![-1; a.len()];
    live.iter().for_each(|&i| of[i] = i as i32);
    let ties: Vec<Vec<(usize, f32)>> = live
        .iter()
        .map(|&i| {
            let tie = |&j: &usize| (j, w.knows(i, j));
            live.iter().filter(|&&j| j != i).map(tie).filter(|t| t.1 >= KNOWN).collect()
        })
        .collect();
    let mut votes = vec![0.0f32; a.len()];
    for _ in 0..12 {
        let mut changed = false;
        for (&i, ties) in live.iter().zip(&ties) {
            ties.iter().for_each(|&(j, how)| votes[of[j] as usize] += how);
            // On a draw the lower number wins, so that everyone settles on one.
            let best = ties
                .iter()
                .map(|&(j, _)| of[j])
                .max_by(|&g, &h| votes[g as usize].total_cmp(&votes[h as usize]).then(h.cmp(&g)));
            ties.iter().for_each(|&(j, _)| votes[of[j] as usize] = 0.0);
            if let Some(g) = best.filter(|&g| g != of[i]) {
                (of[i], changed) = (g, true);
            }
        }
        if !changed {
            break;
        }
    }
    of
}

/// Share of the signs in a block that must be of one group for the block to count as held.
const HOLDS: f32 = 0.75;
/// Freshness of all signs together below which a block counts as nobody's.
const FAINT: f32 = 0.15;

/// For each block the group whose signs it shows, -1 where there are none and -2 where several groups
/// share it.
pub fn land(w: &World, groups: &[i32]) -> Vec<i32> {
    let s = &w.signs;
    let holder = |b: usize| {
        let t = b / s.cols * BLOCK * w.set.w + b % s.cols * BLOCK;
        let trails: Vec<(i32, f32)> = w.trails_at(t).map(|(i, f)| (groups[i], f)).collect();
        let all: f32 = trails.iter().map(|t| t.1).sum();
        if all < FAINT {
            return -1;
        }
        let of = |g: i32| trails.iter().filter(|t| t.0 == g).map(|t| t.1).sum::<f32>();
        trails.iter().map(|t| t.0).find(|&g| of(g) >= HOLDS * all).unwrap_or(-2)
    };
    (0..s.cols * s.rows).map(holder).collect()
}
