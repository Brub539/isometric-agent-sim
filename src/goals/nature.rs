//! What makes one person do a job otherwise than the next: practice, and what they are like.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Bold, patient and careful, each from 0 to 1: halfway between the parents, give or take, and for those
    /// without any it is chance.
    pub fn give_nature(&mut self, i: usize, parents: Option<(usize, usize)>) {
        let each = [0; 3].map(|_| (self.rng.unit(), self.rng.unit()));
        let a = &mut self.agents;
        for ((one, other), trait_of) in each.into_iter().zip([&mut a.bold, &mut a.patient, &mut a.careful]) {
            trait_of[i] = match parents {
                None => one,
                Some((p, q)) => 0.5 * (trait_of[p] + trait_of[q]) + 0.5 * (one + other - 1.0),
            }
            .clamp(0.0, 1.0);
        }
        for sort in 0..SORTS {
            let own = self.rng.unit() + self.rng.unit() - 1.0;
            let a = &mut self.agents;
            let from = parents.map_or(0.0, |(p, q)| 0.5 * (a.bent[p][sort] + a.bent[q][sort]));
            a.bent[i][sort] = (if parents.is_some() { from + 0.6 * own } else { own }).clamp(-1.0, 1.0);
        }
    }

    /// How fast i does this kind of work, next to somebody rested and neither good nor bad at it. Its tool
    /// and its strength come on top.
    pub fn pace_at(&self, i: usize, trade: usize) -> f64 {
        let a = &self.agents;
        let ground = self.on_own_ground(i, KNOWS_GROUND);
        if !self.set.has(NATURE) {
            return ground;
        }
        ground * between(PRACTICE, a.practice[i][trade])
            * between(HASTE, a.careful[i])
            * (1.0 - TIRED_WORKS * self.weary(i))
    }

    /// How well i knows a trade, from 0 to 1.
    pub fn knack(&self, i: usize, trade: usize) -> f64 {
        if self.set.has(NATURE) {
            self.agents.practice[i][trade]
        } else {
            1.0
        }
    }

    /// A tick of doing it. Beside somebody one knows who does it better one learns faster.
    pub(crate) fn practise(&mut self, i: usize, trade: usize) {
        let mine = self.agents.practice[i][trade];
        let mut taught = false;
        // Looked at now and then, and what was missed is made up for.
        let looks = (self.tick + self.agents.uid[i]) % 8 == 0;
        if looks {
            self.each_near(i, TEACHES_FROM, |j| {
                let better = self.agents.practice[j][trade] > mine + 0.2;
                taught |= better && self.knows(i, j) >= KNOWN && self.agents.asleep[j] <= 0;
            });
        }
        let more = if taught { 1.0 + 8.0 * (TAUGHT - 1.0) } else { 1.0 };
        self.agents.practice[i][trade] = (mine + more * (1.0 - mine) / LEARNT_IN).min(1.0);
    }

    /// What nobody does is forgotten.
    pub(crate) fn forget_trades(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.tick % every != 0 {
            return;
        }
        let left = 1.0 - every as f64 / FORGOTTEN_IN;
        self.agents.practice.iter_mut().flatten().for_each(|p| *p *= left);
    }
}
