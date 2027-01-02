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
        if !self.trades {
            return;
        }
        // To keep things in order takes no gift.
        for trade in (0..TRADES).filter(|&t| t != UPKEEP) {
            // The gift for the later trades is drawn from who it is, so that worlds without them go on as they always did.
            let own = if trade >= MINING {
                let lot = (self.agents.uid[i] as u64 ^ self.agents.genes[i][0].to_bits()).wrapping_mul(0x9E37_79B9_7F4A_7C15 ^ ((trade - MINING) as u64).wrapping_mul(0x5851_F42D_4C95_7F2C)) >> 40;
                2.0 * lot as f64 / (1u64 << 24) as f64 - 1.0
            } else {
                2.0 * self.rng.unit() - 1.0
            };
            let gift = &mut self.agents.gift;
            let from = parents.map_or(own, |(p, q)| 0.5 * (gift[p][trade] + gift[q][trade]) + 0.7 * own);
            gift[i][trade] = from.clamp(-1.0, 1.0);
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
        let pace = self.skill_pace(i, trade) * self.with_a_hand(i);
        ground * pace
            * between(HASTE, a.careful[i])
            * (1.0 - TIRED_WORKS * self.weary(i))
    }

    /// How much faster or slower i works for what it has learnt of this trade.
    pub fn skill_pace(&self, i: usize, trade: usize) -> f64 {
        let skill = self.agents.practice[i][trade];
        if self.trades { TRADE_PACE[0] + TRADE_PACE[1] * skill.powf(1.5) } else { between(PRACTICE, skill) }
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
    pub fn practise(&mut self, i: usize, trade: usize) {
        let mine = self.agents.practice[i][trade];
        let (mut taught, better_by) = (false, if self.trades { BETTER } else { 0.2 });
        // Looked at now and then, and what was missed is made up for.
        let looks = (self.tick + self.agents.uid[i]) % 8 == 0;
        if looks {
            self.each_near(i, TEACHES_FROM, |j| {
                let better = self.agents.practice[j][trade] > mine + better_by;
                taught |= better && self.knows(i, j) >= KNOWN && self.agents.asleep[j] <= 0;
            });
        }
        let mut more = if taught { 1.0 + 8.0 * (TAUGHT - 1.0) } else { 1.0 };
        if self.trades && self.is_taught(i, trade) {
            more = HELPER_LEARNS;
        }
        more *= self.workshop_teaches(i, trade);
        let gift = if self.trades { GIFTED.powf(self.agents.gift[i][trade]) } else { 1.0 };
        let learnt_in = if self.trades { TRADE_IN } else { LEARNT_IN };
        let own = self.agents.trade[i] == trade as i8;
        if own {
            self.agents.worked_at[i] = self.tick;
        }
        // Everybody learns the simple things. What is beyond them takes that one makes it one's trade.
        let most = if own { 1.0 } else { BY_THE_WAY };
        if mine < most {
            self.agents.practice[i][trade] = (mine + more * (1.0 - mine) * gift / learnt_in).min(most);
        }
        // Everybody builds a hut once, and is no builder for that. Whoever feeds others from fields or herds is what it does.
        let feeds = matches!(trade, FIELDWORK | HUNTING);
        if feeds && self.agents.trade[i] < 0 && self.agents.age[i] >= HIRED_FROM && mine >= 0.95 * BY_THE_WAY {
            self.take_up_trade(i, trade);
        }
    }

    /// From now on this is the trade of i.
    pub fn take_up_trade(&mut self, i: usize, trade: usize) {
        if self.agents.trade[i] != trade as i8 {
            self.agents.trade_since[i] = self.tick;
        }
        (self.agents.trade[i], self.agents.worked_at[i]) = (trade as i8, self.tick);
    }

    /// The trade of i, if it has one.
    pub fn trade(&self, i: usize) -> Option<usize> {
        usize::try_from(self.agents.trade[i]).ok()
    }

    /// Does i know its own trade so well that others can learn from it?
    pub fn is_master(&self, i: usize) -> bool {
        self.trade(i).is_some_and(|trade| self.agents.practice[i][trade] >= MASTER)
    }

    /// What nobody does is forgotten, and whoever has not worked at a trade for long has none any more.
    pub(crate) fn forget_trades(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.tick % every != 0 {
            return;
        }
        let left = 1.0 - every as f64 / if self.trades { TRADE_LOST_IN } else { FORGOTTEN_IN };
        for i in 0..self.agents.len() {
            if self.agents.trade[i] >= 0 && self.tick - self.agents.worked_at[i] > LEAVES_TRADE {
                self.agents.trade[i] = -1;
            }
        }
        self.agents.practice.iter_mut().flatten().for_each(|p| *p *= left);
    }
}
