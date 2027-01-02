//! Pots of clay. Somebody digs clay at the water's edge, bakes a batch of pots beside a hearth, and every home of its village that has
//! none gets one. What is eaten at a home with a pot is boiled there. A kettle of copper does the same and lasts longer, see
//! below/kettles.rs.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// In `agents.seeks`, for whoever has just baked a batch.
pub const POTTED: u8 = 120;

impl World {
    pub(crate) fn has_no_pot(&self, h: usize) -> bool {
        let hut = self.homes.what[h] == 0 && self.homes.strength[h] >= WINDBREAK;
        hut && self.homes.pot[h] <= 0.0 && !(self.kettles && self.homes.kettle[h] > 0.0)
    }

    /// The homes that a batch of pots from home h would go to: itself first, then the store and the homes of village v, the nearest first.
    fn lack_pots(&self, h: usize, v: Option<usize>) -> Vec<usize> {
        let (x, y) = self.map.grid.place(self.homes.tile[h] as usize);
        let mut lived = vec![false; self.homes.len()];
        for i in (0..self.agents.len()).filter(|&i| self.agents.energy[i] > 0.0 && v.is_some() && self.village_of(i) == v) {
            if let Some(k) = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t)) {
                lived[k] = true;
            }
        }
        let ours = |k: usize| k == h || lived[k] || v.is_some_and(|v| self.storehouse(v) == Some(k));
        let far = |k: usize| {
            let (a, b) = self.map.grid.place(self.homes.tile[k] as usize);
            (a - x).pow(2) + (b - y).pow(2)
        };
        let mut all: Vec<usize> = (0..self.homes.len()).filter(|&k| ours(k) && self.has_no_pot(k)).collect();
        all.retain(|&k| far(k) as f64 <= VILLAGE_REACH * VILLAGE_REACH);
        all.sort_by_key(|&k| (far(k), k));
        all
    }

    /// Does village v want pots baked?
    pub(crate) fn lacks_pots(&self, v: usize) -> bool {
        self.pots && self.has_way(v, POTS_WAY) && self.storehouse(v).is_some_and(|h| self.lack_pots(h, Some(v)).len() >= POTS_WANTED)
    }

    /// Would i bake pots rather than make a barrel, at home h? For its village when it is hired for that, or for its own.
    pub(crate) fn wants_pots(&self, i: usize, h: usize) -> bool {
        if !self.pots {
            return false;
        }
        match self.job_of(i) {
            Some(k) => self.jobs.goal[k] == COOPER && self.jobs.good[k] == Good::Clay as u8,
            // Whoever is told to make a barrel makes that.
            None => !self.agents.ordered[i] && self.may_go(self.agents.village[i], POTS_WAY) && self.has_no_pot(h),
        }
    }

    pub(crate) fn can_dig_clay(&self, i: usize, t: usize) -> bool {
        self.agents.clay[i] < 1.0 && self.is_shore(t) && self.drinks_from(i, t).is_some()
    }

    pub(crate) fn dig_clay(&mut self, i: usize) -> f64 {
        let pace = self.pace_at(i, WOODWORK);
        let a = &mut self.agents;
        a.clay[i] = (a.clay[i] + pace / CLAY_DUG).min(1.0);
        a.worked[i] = true;
        WORK_COST
    }

    pub(crate) fn can_bake(&self, i: usize, t: usize) -> bool {
        self.agents.clay[i] >= 1.0 && self.home_on(t).is_some_and(|h| self.belongs(i, h) && self.homes.what[h] == 0 && (self.homes.wood[h] >= KILN_TAKES || self.agents.baked[i] > 0.0))
    }

    /// Works on a batch in the hearth of the home on tile t, and hands them round when they are done.
    pub(crate) fn bake(&mut self, i: usize, t: usize) -> f64 {
        let Some(h) = self.home_on(t) else { return 0.0 };
        if self.agents.baked[i] <= 0.0 {
            self.homes.wood[h] -= KILN_TAKES;
        }
        self.agents.baked[i] += self.pace_at(i, WOODWORK) / POTS_BAKED;
        self.agents.worked[i] = true;
        self.practise(i, WOODWORK);
        if self.agents.baked[i] >= 1.0 {
            (self.agents.baked[i], self.agents.clay[i], self.agents.seeks[i]) = (0.0, 0.0, POTTED);
            let who = self.lack_pots(h, self.village_of(i));
            let n = who.len().min(POTS_A_BATCH);
            who.into_iter().take(n).for_each(|k| self.homes.pot[k] = 1.0);
            self.note(Kind::Potted, self.agents.uid[i], n as i32, t);
        }
        WORK_COST
    }
}
