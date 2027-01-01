//! What a watcher makes of it: who belongs together, and who holds which land. Nobody on the island
//! is told any of this, and nothing there depends on it.

use std::collections::{BTreeMap, BTreeSet};

use crate::constants::*;
use crate::simulation::World;
use crate::world::holds::Hold;

/// A group is people who know each other better than others do. Returns a number for each row, the row
/// of one of its members, or -1 where nobody lives.
pub fn groups(w: &World) -> Vec<i32> {
    groups_since(w, &BTreeMap::new())
}

/// The same, where `was` says to which group people belonged at the last look, by uid. Somebody
/// changes over only to a group whose people they know clearly better, so that a village stays the
/// same village while its people get to know others.
fn groups_since(w: &World, was: &BTreeMap<i32, i32>) -> Vec<i32> {
    let a = &w.agents;
    let live: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0).collect();
    let mut of: Vec<i32> = vec![-1; a.len()];
    let mut first: BTreeMap<i32, i32> = BTreeMap::new();
    for &i in &live {
        let old = was.get(&a.uid[i]);
        of[i] = old.map_or(i as i32, |&g| *first.entry(g).or_insert(i as i32));
    }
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
            if was.contains_key(&a.uid[i]) {
                votes[of[i] as usize] *= STAYS;
            }
            // On a draw the lower number wins, so that everyone settles on one.
            let best = ties
                .iter()
                .map(|&(j, _)| of[j])
                .max_by(|&g, &h| votes[g as usize].total_cmp(&votes[h as usize]).then(h.cmp(&g)));
            ties.iter().for_each(|&(j, _)| votes[of[j] as usize] = 0.0);
            votes[of[i] as usize] = 0.0;
            if let Some(g) = best.filter(|&g| g != of[i]) {
                (of[i], changed) = (g, true);
            }
        }
        if !changed {
            break;
        }
    }
    apart(&mut of, &live, &ties);
    of
}

/// How many times better somebody must know the people of another group to go over to it.
const STAYS: f32 = 1.5;

/// Those in a group who no longer know anybody in the rest of it are a group of their own.
fn apart(of: &mut [i32], live: &[usize], ties: &[Vec<(usize, f32)>]) {
    let mut place = vec![0; of.len()];
    live.iter().enumerate().for_each(|(k, &i)| place[i] = k);
    let mut found = vec![-1; of.len()];
    for &i in live.iter().filter(|&&i| of[i] >= 0) {
        if found[i] >= 0 {
            continue;
        }
        found[i] = i as i32;
        let mut next = vec![i];
        while let Some(j) = next.pop() {
            for &(k, _) in ties[place[j]].iter().filter(|&&(k, _)| of[k] == of[i]) {
                if found[k] < 0 {
                    found[k] = i as i32;
                    next.push(k);
                }
            }
        }
    }
    of.copy_from_slice(&found);
}

/// From here on a block counts as held; what is less is on its way there, or on its way back.
pub const HELD: f32 = 0.3;

/// Who has a block, as a watcher sees it: the group whose families have the most of it and how much
/// that is, from 0 to 1, the group with the next most, and which family has the largest part.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Claim {
    pub group: i32,
    pub how: f32,
    pub rival: i32,
    pub part: f32,
    pub family: i32,
    /// The post that stands there: on which tile, the group of whose family, and how plain it is.
    pub post: (i32, i32, f32),
}

/// The land, block by block. A family belongs to the group in which most of its people are. Who has
/// died out holds nothing.
pub fn land(w: &World, groups: &[i32]) -> Vec<Claim> {
    let mut votes: BTreeMap<(i32, i32), usize> = BTreeMap::new();
    for i in (0..groups.len()).filter(|&i| groups[i] >= 0) {
        *votes.entry((w.household_of(i), groups[i])).or_default() += 1;
    }
    let mut of: BTreeMap<i32, (usize, i32)> = BTreeMap::new();
    for (&(family, group), &n) in &votes {
        let best = of.entry(family).or_insert((0, -1));
        if n > best.0 {
            *best = (n, group);
        }
    }
    let claim = |holds: &[Hold; HOLDERS]| {
        let mut sums: Vec<(f32, i32)> = vec![];
        let mut first = (0.0, -1);
        for h in holds.iter().filter(|h| h.how > 0.0) {
            let Some(&(_, group)) = of.get(&h.family) else { continue };
            if h.how > first.0 {
                first = (h.how, h.family);
            }
            match sums.iter_mut().find(|s| s.1 == group) {
                Some(sum) => sum.0 += h.how,
                None => sums.push((h.how, group)),
            }
        }
        sums.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let (how, group) = sums.first().copied().unwrap_or((0.0, -1));
        let (part, rival) = sums.get(1).copied().unwrap_or((0.0, -1));
        Claim { group, how, rival, part, family: first.1, post: (-1, -1, 0.0) }
    };
    let mut all: Vec<Claim> = w.holds.0.iter().map(claim).collect();
    for (c, p) in all.iter_mut().zip(&w.posts).filter(|(_, p)| p.family >= 0) {
        c.post = (p.tile, of.get(&p.family).map_or(-1, |f| f.1), p.sound);
    }
    all
}

/// Follows groups through time, so that one keeps its number while its people come and go. When a
/// group splits, the larger part keeps it; when two become one, the larger one's stays.
#[derive(Default)]
pub struct Watcher {
    /// The number of the group that each person belonged to at the last look, by uid.
    was: BTreeMap<i32, i32>,
    next: i32,
}

/// What a watcher sees: the group and the family of each row of people, or -1, and who has each block.
pub struct Seen {
    pub people: Vec<i32>,
    pub families: Vec<i32>,
    pub blocks: Vec<Claim>,
}

impl Watcher {
    pub fn look(&mut self, w: &World) -> Seen {
        let now = groups_since(w, &self.was);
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
        let mut blocks = land(w, &now);
        for c in &mut blocks {
            (c.group, c.rival) = (named(&c.group), named(&c.rival));
            c.post.1 = named(&c.post.1);
        }
        let family = |i: usize| if people[i] >= 0 { w.household_of(i) } else { -1 };
        Seen { families: (0..people.len()).map(family).collect(), people, blocks }
    }
}
