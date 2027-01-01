//! A pail: making it, filling it, and pouring it out, on whatever is there. Pails that stand about are in
//! world/buckets.rs.

use super::senses::Senses;
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    pub fn can_hollow(&self, i: usize) -> bool {
        self.set.has(STOCKS) && self.agents.bucket[i] < 1.0 && self.agents.tool[i] >= CARVES
    }

    /// Weaves a pail out of reeds and seals it. Returns the energy it took.
    pub fn hollow(&mut self, i: usize) -> f64 {
        if !self.can_hollow(i) {
            return 0.0;
        }
        let work = if self.map.reeds_at(self.tile(i)) || !self.has_buckets { PAIL_WORK } else { OF_BARK * PAIL_WORK };
        self.agents.bucket[i] = (self.agents.bucket[i] + work).min(1.0);
        self.blunt(i, CARVING);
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
        self.agents.pail[i] > 0.0
    }

    /// Pours it out where i wants to: over a tile that it can throw it to, into another bucket, or wherever it is
    /// hottest.
    pub(crate) fn pour_out(&mut self, i: usize, t: usize) -> f64 {
        let to = std::mem::replace(&mut self.agents.pail_to[i], AS_IT_IS);
        if to == INTO_ANOTHER && self.has_buckets && self.can_pour(i) {
            return self.pour_into_another(i);
        }
        let aim = usize::try_from(to).ok().filter(|&n| self.has_buckets && self.can_throw_to(i, n));
        self.pour_over(i, aim.unwrap_or_else(|| self.pours_at(t)))
    }

    /// Does the water in its bucket get to tile n from where i stands?
    pub fn can_throw_to(&self, i: usize, n: usize) -> bool {
        self.gap_to(i, n) <= THROWS && !self.out_of_arm(self.ground(i), n)
    }

    pub fn pour(&mut self, i: usize, t: usize) -> f64 {
        self.pour_over(i, self.pours_at(t))
    }

    fn pour_over(&mut self, i: usize, at: usize) -> f64 {
        if !self.can_pour(i) {
            return 0.0;
        }
        let some = std::mem::take(&mut self.agents.pail[i]);
        // The larger the thing the less a bucket does to it.
        let share = some / self.soaks_up(at);
        let burns = self.tiles.blaze[at] > 0.0;
        let ground = &mut self.tiles;
        ground.doused[at] = (ground.doused[at] + share).min(1.0);
        ground.moist[at] = (ground.moist[at] + POURED * some).min(1.0);
        let left = ground.blaze[at] - QUENCHES * share;
        ground.blaze[at] = if self.has_buckets && left < GOES_OUT { 0.0 } else { left.max(0.0) };
        ground.fire[at] = (ground.fire[at] - (FUEL_FULL as f64 * some) as i32).max(0);
        if self.has_buckets {
            self.note(Kind::Poured, self.agents.uid[i], -1, at);
        }
        self.mark(at);
        if let Some(h) = self.home_on(at).filter(|_| burns) {
            self.came_to_fire(i, h);
        }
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
    pub fn heat_around(&self, t: usize) -> f64 {
        if self.blazes.is_empty() {
            return 0.0;
        }
        let mut heat = self.tiles.blaze[t];
        self.map.grid.sides(t, |n| heat = heat.max(self.tiles.blaze[n]));
        heat
    }

    /// What i knows of its home, or of the store of its village, from afar: smoke over it, and the water that is kept
    /// there.
    pub(crate) fn see_smoke_and_water(&self, i: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.has_buckets {
            return;
        }
        if !self.blazes.is_empty() && self.gap_to(i, t) <= SMOKE_SEEN {
            let hottest = self.home_on(t).map_or(0.0, |h| self.tiles_of(self.plot_of(h)).map(|n| self.heat_around(n)).fold(0.0, f64::max));
            place[P_BLAZE] = near * hottest as f32;
        }
        if !self.buckets.sound.is_empty() {
            place[P_WATER] = near * self.water_kept(t).0.min(1.0) as f32;
        }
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
