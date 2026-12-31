//! Who is related to whom by descent, on both sides, so that people tell all their relatives from
//! strangers. Otherwise they would know only their mother's line, and take the rest of their father's
//! family for strangers.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::agent::senses::Senses;
use crate::settings::*;
use crate::simulation::World;

/// The least share of genes in common that counts as being related: cousins have .125.
const RELATED: f32 = 0.1;
/// And the least that is noted, to work out what children have in common.
const NOTED: f32 = 0.05;

/// Everybody is numbered in the order of their birth, so a number needs no more than this to be spread
/// over a table.
#[derive(Default)]
pub struct Spread(u64);

impl Hasher for Spread {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|&b| self.write_i32(b as i32));
    }
    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0 ^ n as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
}

/// The relatives of everyone, by who they are, and the share of genes in common.
#[derive(Clone, Default)]
pub struct Kin(HashMap<i32, Vec<(i32, f32)>, BuildHasherDefault<Spread>>);

/// In which row whoever is alive stands, by who it is.
#[derive(Clone, Default)]
pub struct Rows {
    /// The row plus one, or 0.
    of: Vec<u32>,
    listed: Vec<i32>,
}

impl Rows {
    pub fn note(&mut self, w: &World) {
        self.listed.drain(..).for_each(|uid| self.of[uid as usize] = 0);
        let a = &w.agents;
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            let at = a.uid[i] as usize;
            if at >= self.of.len() {
                self.of.resize(at + 256, 0);
            }
            self.of[at] = i as u32 + 1;
            self.listed.push(a.uid[i]);
        }
    }

    #[inline]
    pub fn of(&self, uid: i32) -> Option<usize> {
        (*self.of.get(usize::try_from(uid).ok()?)? as usize).checked_sub(1)
    }
}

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
    /// share of genes in common.
    pub fn who_care<'a>(
        &'a self,
        w: &'a World,
        j: usize,
        rows: &'a Rows,
    ) -> impl Iterator<Item = (usize, f32)> + 'a {
        let a = &w.agents;
        let theirs = self.0.get(&a.uid[j]).into_iter().flatten().filter(|m| m.1 >= RELATED);
        theirs.filter_map(move |&(uid, share)| {
            let child = a.mother[j] == uid || a.father[j] == uid;
            Some((rows.of(uid)?, if child { 0.5 } else { share }))
        })
    }

    /// The other way around: those alive whose life matters to i, by their rows, and how much.
    pub fn cares_for(&self, w: &World, i: usize, rows: &Rows, them: &mut Vec<(usize, f32)>) {
        let (a, me) = (&w.agents, w.agents.uid[i]);
        them.clear();
        if rows.of(me) != Some(i) {
            return;
        }
        let mine = self.0.get(&me).into_iter().flatten().filter(|m| m.1 >= RELATED);
        them.extend(mine.filter_map(|&(uid, share)| {
            let j = rows.of(uid)?;
            let child = a.mother[j] == me || a.father[j] == me;
            Some((j, if child { 0.5 } else { share }))
        }));
        them.sort_unstable_by_key(|t| t.0);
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
