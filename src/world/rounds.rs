//! Rounds: standing work. Whoever did a piece of village work well is the one who does it there from then on, be it the
//! wood for a hut, the grain of a field or the water by the store. When the same is wanted there again that one is asked
//! first, and goes to it before anything else of the trade, without anybody deciding it anew. Nobody is given a round and
//! nobody is held to it: it ends when somebody stays away for two days, leaves the village or takes up another trade.

use super::goods::Spot;
use crate::constants::*;
use crate::simulation::World;

/// Work of one kind at one place in a village, and who sees to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    /// The number of the village, that goal, good and tile.
    pub of: (i32, u8, u8, u32),
    pub uid: i32,
    /// When it was last done, and how often in a row by this one.
    pub tick: i32,
    pub times: i32,
}

impl World {
    /// What job k is about, whoever does it: for work in a field the first square of the field.
    fn round_of(&self, k: usize) -> Option<(i32, u8, u8, u32)> {
        let j = &self.jobs;
        let (goal, good) = (j.goal[k], j.good[k]);
        let from = Spot::from(j.from[k]).and_then(|s| self.tile_of(s)).filter(|_| goal == CARRY && good == Good::Food as u8);
        let field = if goal == TEND { Some(j.tile[k] as usize) } else { from };
        let tile = field.map_or(j.tile[k], |t| self.block_of_field(t).min().unwrap_or(t) as u32);
        // Looking after a field and bringing in what it bears is one round.
        let (goal, good) = if field.is_some() { (TEND, 0) } else { (goal, good) };
        let lasts = (matches!(goal, TEND | CARRY | BRING_WATER | PLANT_TREES | COOPER | MASON) || j.upkeep[k]) && self.keeps_rounds;
        lasts.then(|| (self.villages.number[j.village[k] as usize], goal, good, tile))
    }

    /// Who sees to this as a rule, as long as that one still does.
    pub fn keeper_of(&self, k: usize) -> Option<usize> {
        let of = self.round_of(k)?;
        let round = self.rounds.iter().find(|r| r.of == of && self.tick - r.tick < ROUND_LASTS)?;
        let i = self.row_of(round.uid).filter(|&i| self.agents.energy[i] > 0.0)?;
        (self.agents.village[i] == self.jobs.village[k] && self.trade(i) == self.trade_for(k)).then_some(i)
    }

    /// i has done job k, which makes it its round.
    pub(crate) fn keeps_round(&mut self, k: usize, uid: i32) {
        let Some(of) = self.round_of(k) else { return };
        let tick = self.tick;
        match self.rounds.iter_mut().find(|r| r.of == of) {
            Some(r) if r.uid == uid => (r.tick, r.times) = (tick, r.times + 1),
            // Somebody who helps out once does not take it away from whoever does it well.
            Some(r) if tick - r.tick < ROUND_LASTS / 4 => {}
            Some(r) => *r = Round { of, uid, tick, times: 1 },
            None => self.rounds.push(Round { of, uid, tick, times: 1 }),
        }
    }

    pub(crate) fn forget_rounds(&mut self) {
        let tick = self.tick;
        self.rounds.retain(|r| tick - r.tick < ROUND_LASTS);
    }
}
