//! A pail: making it, filling it, and pouring it out, on whatever is there. And beating out flames
//! with bare hands.

use super::senses::Senses;
use crate::constants::*;
use crate::simulation::World;

impl World {
    pub fn can_hollow(&self, i: usize) -> bool {
        self.set.has(STOCKS) && self.agents.bucket[i] < 1.0 && self.agents.tool[i] >= CARVES
    }

    /// Hollows a pail out of the load of wood it carries, which is used up when the pail is done.
    /// Returns the energy it took.
    pub fn hollow(&mut self, i: usize) -> f64 {
        if !self.can_hollow(i) {
            return 0.0;
        }
        self.agents.bucket[i] = (self.agents.bucket[i] + PAIL_WORK).min(1.0);
        if self.agents.bucket[i] >= 1.0 {
            self.agents.load[i] = 0.0;
        }
        self.agents.tool[i] = (self.agents.tool[i] - CARVING).max(0.0);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// A poor pail holds little. A pail and a load of wood or stone do not go together.
    pub fn can_dip(&self, i: usize, t: usize) -> bool {
        self.agents.bucket[i] > self.agents.pail[i] + PAIL_WORK / 2.0
            && self.agents.load[i] <= 0.0
            && self.drinks_from(i, t).is_some()
    }

    pub fn dip(&mut self, i: usize, t: usize) -> f64 {
        let Some(pool) = self.drinks_from(i, t).filter(|_| self.can_dip(i, t)) else { return 0.0 };
        let some = self.agents.bucket[i] - self.agents.pail[i];
        self.draw(pool, PAILFUL * some);
        self.agents.pail[i] += some;
        self.agents.bucket[i] -= PAIL_WEAR;
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Where i would pour: over the hottest thing within arm's reach, also out of a window or over a
    /// wall it stands behind, or else at its feet. First comes what is ablaze, then a fire, then wood
    /// that a fire beside it eats into.
    pub fn pours_at(&self, t: usize) -> usize {
        let hot = |n: usize| {
            if self.tiles.blaze[n] > 0.0 {
                2.0 + self.tiles.blaze[n]
            } else if self.tiles.fire[n] > 0 {
                2.0
            } else {
                self.is_singed(n) as u8 as f64 * (1.0 - self.tiles.doused[n])
            }
        };
        let mut at = t;
        self.map.grid.sides(t, |n| {
            if hot(n) > hot(at) && self.at_hand(t, n) {
                at = n;
            }
        });
        at
    }

    /// Does a wooden wall stand on tile t with a fire beside it?
    fn is_singed(&self, t: usize) -> bool {
        let mut fire = false;
        self.map.grid.sides(t, |n| fire |= self.tiles.fire[n] > 0);
        fire && self.work_on(t).is_some_and(|k| self.works.wood[k] > 0.0)
    }

    pub fn can_pour(&self, i: usize) -> bool {
        self.agents.pail[i] > 0.0 || self.set.has(STOCKS) && self.heat_around(self.tile(i)) > 0.0
    }

    pub fn pour(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_pour(i) {
            return 0.0;
        }
        let at = self.pours_at(t);
        if self.agents.pail[i] <= 0.0 {
            self.tiles.blaze[at] = (self.tiles.blaze[at] - BEATS_DOWN).max(0.0);
            self.agents.worked[i] = true;
            return WORK_COST;
        }
        let some = std::mem::take(&mut self.agents.pail[i]);
        let ground = &mut self.tiles;
        ground.doused[at] = (ground.doused[at] + some).min(1.0);
        ground.moist[at] = (ground.moist[at] + POURED * some).min(1.0);
        ground.blaze[at] = (ground.blaze[at] - QUENCHES * some).max(0.0);
        ground.fire[at] = (ground.fire[at] - (FUEL_FULL as f64 * some) as i32).max(0);
        self.mark(at);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Drinks out of the pail.
    pub(super) fn sip(&mut self, i: usize) {
        let gulp = DRINK.min(WATER_FULL - self.agents.water[i]);
        let gulp = gulp.min(PAILFUL * self.agents.pail[i]);
        if gulp > 0.0 {
            self.agents.water[i] += gulp;
            self.agents.pail[i] = (self.agents.pail[i] - gulp / PAILFUL).max(0.0);
            self.agents.worked[i] = true;
        }
    }

    /// The hottest fire that got away on tile t or beside it.
    pub(super) fn heat_around(&self, t: usize) -> f64 {
        if self.blazes.is_empty() {
            return 0.0;
        }
        let mut heat = self.tiles.blaze[t];
        self.map.grid.sides(t, |n| heat = heat.max(self.tiles.blaze[n]));
        heat
    }

    pub(super) fn feel_pail(&self, i: usize, out: &mut Senses) {
        if self.set.has(STOCKS) {
            out.me[S_PAIL] = self.agents.bucket[i] as f32;
            out.me[S_CARRIES] = self.agents.pail[i] as f32;
            out.me[S_SHOOT] = self.agents.shoot[i] as u8 as f32;
            out.me[S_BLAZE] = self.heat_around(self.tile(i)) as f32;
        }
    }
}
