//! What a watcher makes of it: who belongs together, and who holds which land. Nobody on the island
//! is told any of this, and nothing there depends on it.

use std::collections::{BTreeMap, BTreeSet};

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

/// Follows groups through time, so that one keeps its number while its people come and go. When a
/// group splits, the larger part keeps it; when two become one, the larger one's stays.
#[derive(Default)]
pub struct Watcher {
    /// The number of the group that each person belonged to at the last look, by uid.
    was: BTreeMap<i32, i32>,
    next: i32,
}

/// What a watcher sees: the group of each row of people, or -1; the group that holds each block, -1
/// for nobody and -2 for several; and how fresh the signs in each block are.
pub struct Seen {
    pub people: Vec<i32>,
    pub blocks: Vec<i32>,
    pub fresh: Vec<f32>,
}

impl Watcher {
    pub fn look(&mut self, w: &World) -> Seen {
        let now = groups(w);
        let mut sizes: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        now.iter().enumerate().filter(|(_, &g)| g >= 0).for_each(|(i, &g)| {
            sizes.entry(g).or_default().push(i);
        });
        // Each pair of an old and a new group, by how many people they share, the most first.
        let mut shared: Vec<(usize, i32, i32)> = vec![];
        for (&g, rows) in &sizes {
            let mut from: BTreeMap<i32, usize> = BTreeMap::new();
            let old = rows.iter().filter_map(|&i| self.was.get(&w.agents.uid[i]));
            old.for_each(|&o| *from.entry(o).or_default() += 1);
            shared.extend(from.into_iter().map(|(o, n)| (n, o, g)));
        }
        shared.sort_by(|a, b| b.cmp(a));
        let mut number: BTreeMap<i32, i32> = BTreeMap::new();
        let mut taken = BTreeSet::new();
        for (_, old, g) in shared {
            if !number.contains_key(&g) && taken.insert(old) {
                number.insert(g, old);
            }
        }
        for &g in sizes.keys() {
            number.entry(g).or_insert_with(|| {
                self.next += 1;
                self.next - 1
            });
        }
        let named = |g: &i32| number.get(g).copied().unwrap_or(*g);
        let people: Vec<i32> = now.iter().map(named).collect();
        let living = (0..people.len()).filter(|&i| people[i] >= 0);
        self.was = living.map(|i| (w.agents.uid[i], people[i])).collect();
        let blocks = land(w, &now).iter().map(named).collect();
        let s = &w.signs;
        let corner = |b: usize| b / s.cols * BLOCK * w.set.w + b % s.cols * BLOCK;
        let fresh = |b: usize| w.trails_at(corner(b)).fold(0.0, |m: f32, t| m.max(t.1));
        Seen { people, blocks, fresh: (0..s.cols * s.rows).map(fresh).collect() }
    }
}
