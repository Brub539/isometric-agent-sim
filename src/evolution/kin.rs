//! Who is related to whom by descent, on both sides, so that people tell all their relatives from
//! strangers. Otherwise they would know only their mother's line, and take the rest of their father's
//! family for strangers.

use std::collections::{HashMap, HashSet};

use crate::agent::senses::Senses;
use crate::settings::*;
use crate::simulation::World;

/// The least share of genes in common that counts as being related: cousins have .125.
const RELATED: f32 = 0.1;
/// And the least that is noted, to work out what children have in common.
const NOTED: f32 = 0.05;

/// The relatives of everyone, by who they are, and the share of genes in common.
#[derive(Clone, Default)]
pub struct Kin(HashMap<i32, Vec<(i32, f32)>>);

impl Kin {
    /// Those who have landed, from this row on: parents before their children.
    pub fn land(&mut self, w: &World, first: usize) {
        let above = |mut i: usize| {
            let mut n = 0;
            while let Ok(m) = usize::try_from(w.agents.mother_row[i]) {
                (i, n) = (m, n + 1);
            }
            n
        };
        let mut rows: Vec<usize> = (first..w.agents.len()).collect();
        rows.sort_by_key(|&i| above(i));
        rows.into_iter().for_each(|i| self.descend(w, i));
    }

    /// Notes to whom i is related through its parents. A child has half of what each of them has in
    /// common with anyone.
    pub fn descend(&mut self, w: &World, i: usize) {
        let a = &w.agents;
        let mut mine: Vec<(i32, f32)> = vec![];
        for p in [a.mother[i], a.father[i]].into_iter().filter(|&p| p >= 0) {
            let theirs = self.0.get(&p).into_iter().flatten().copied();
            for (uid, share) in std::iter::once((p, 1.0)).chain(theirs) {
                match mine.iter_mut().find(|m| m.0 == uid) {
                    Some(m) => m.1 += 0.5 * share,
                    None => mine.push((uid, 0.5 * share)),
                }
            }
        }
        mine.retain(|m| m.1 >= NOTED);
        for &(uid, share) in &mine {
            self.0.entry(uid).or_default().push((a.uid[i], share));
        }
        self.0.insert(a.uid[i], mine);
    }

    /// Once a day the dead are dropped, but for the fathers of children still to be born, through whom
    /// these are related to others.
    pub fn forget_the_dead(&mut self, w: &World) {
        if w.tick % DAY != 0 {
            return;
        }
        let a = &w.agents;
        let alive = |&i: &usize| a.energy[i] > 0.0;
        let bearing = (0..a.len()).filter(alive).filter(|&i| a.pregnant[i] > 0).map(|i| a.sire[i]);
        let keep: HashSet<i32> = (0..a.len()).filter(alive).map(|i| a.uid[i]).chain(bearing).collect();
        self.0.retain(|uid, theirs| {
            theirs.retain(|m| keep.contains(&m.0));
            keep.contains(uid)
        });
    }

    /// Those alive to whom the life of j matters, and how much: grown children half, all others by the
    /// share of genes in common, times this weight.
    pub fn who_care<'a>(
        &'a self,
        w: &'a World,
        j: usize,
        rows: &'a HashMap<i32, usize>,
        weight: f32,
    ) -> impl Iterator<Item = (usize, f32)> + 'a {
        let a = &w.agents;
        let theirs = self.0.get(&a.uid[j]).into_iter().flatten().filter(|m| m.1 >= RELATED);
        theirs.filter_map(move |&(uid, share)| {
            let child = a.mother[j] == uid || a.father[j] == uid;
            let i = *rows.get(&uid)?;
            Some((i, if child { 0.5 } else { share * weight }))
        })
    }

    /// How near of kin those are whom the hands of i would reach, and those at the places it could go
    /// to: 1 for a child, a parent or a full sibling, a half for a sibling's child, a quarter for a
    /// cousin.
    pub fn feel(&self, w: &World, i: usize, s: &mut Senses) {
        let Some(mine) = self.0.get(&w.agents.uid[i]) else { return };
        let near = |row: i32| {
            let Ok(j) = usize::try_from(row) else { return 0.0 };
            let share = mine.iter().find(|m| m.0 == w.agents.uid[j]).map_or(0.0, |m| m.1);
            if share >= RELATED {
                (2.0 * share).min(1.0)
            } else {
                0.0
            }
        };
        (s.me[S_FEEDS_KIN], s.me[S_FACES_KIN]) = (near(s.feeds), near(s.faces));
        for (place, &who) in s.places.iter_mut().zip(&s.who) {
            place[P_KIN] = place[P_FORAGER] * near(who);
        }
    }
}
