//! Water, nutrients and grass on every tile, and food that lies about and rots.

use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;

impl World {
    pub fn begin_soil(&mut self) {
        for t in 0..self.map.kind.len() {
            let dry = self.map.kind[t] > FRESH;
            self.tiles.wet[t] = self.map.kind[t] == FRESH;
            self.tiles.moist[t] = self.map.rain[t];
            self.tiles.rich[t] = if dry { 0.35 + 0.5 * self.map.rain[t] } else { 0.0 };
            self.tiles.grass[t] = if self.has_grass(t) { 0.5 } else { 0.0 };
            self.begin_wild_food(t);
            self.mark(t);
        }
        for k in 0..self.map.mud.len() {
            let t = self.map.mud[k] as usize;
            if self.map.kind[t] > FRESH {
                self.tiles.rich[t] = 1.0;
            }
        }
    }

    #[inline]
    pub fn has_grass(&self, t: usize) -> bool {
        matches!(self.map.kind[t], GRASS | FOREST | MARSH)
    }

    /// Rain, water, nutrients that come back, grass that grows.
    pub fn renew_soil(&mut self) {
        if self.tick % self.every(SOIL_EVERY) != 0 {
            return;
        }
        self.renew_water();
        self.settle_earth();
        self.slopes_give_way();
        let (wetness, ticks) = (self.wetness(), self.every(SOIL_EVERY) as f64);
        for t in 0..self.map.kind.len() {
            let aim = self.seeps_in(t, wetness).min(1.0).max(if self.tiles.shelter[t] >= 1.0 { COVER_HOLDS } else { 0.0 });
            self.tiles.moist[t] += ticks * SOAKS * (aim - self.tiles.moist[t]);
            if self.map.kind[t] > FRESH {
                self.tiles.rich[t] += ticks * RENEWAL * (1.0 - self.tiles.rich[t]);
                self.rot_dung(t);
                self.rot_hay(t);
                self.grow_over(t, ticks);
                if self.set.has(STOCKS) {
                    self.dry_off(t);
                    self.wear_plot(t);
                    self.grow_trees(t);
                }
                self.grow_grass(t);
                self.grow_wild_food(t);
            }
        }
    }

    /// How wet the ground on tile t would become: from the rain of these days, or out of a river or lake
    /// near by for as long as there is water in it.
    fn seeps_in(&self, t: usize, wetness: f64) -> f64 {
        if self.map.props[t] >= BED {
            return BED_MOIST;
        }
        let rain = UPLAND * self.map.first.rain[t] * wetness;
        let Ok(k) = usize::try_from(self.map.spring[t]).map(|n| self.map.pool[n] as usize) else {
            return rain;
        };
        let full = (2.0 * self.waters[k] / self.map.pools[k].tiles.len() as f64).min(1.0);
        rain.max(self.map.bank[t] * wetness.max(1.0) * full)
    }

    fn grow_grass(&mut self, t: usize) {
        if !self.has_grass(t) {
            self.tiles.grass[t] = 0.0;
            return;
        }
        let g = self.tiles.grass[t].max(0.02);
        let rate = (1.0 - self.tiles.tilled[t])
            * (1.0 - self.tiles.worn[t])
            * (1.0 - 0.7 * self.tiles.foul[t])
            * self.grass_rate(t)
            * self.every(SOIL_EVERY) as f64
            * self.tiles.moist[t]
            / 0.5;
        self.tiles.grass[t] = (g + rate * g * (1.0 - g)).min(1.0);
    }

    pub fn feed_soil(&mut self, t: usize, amount: f64) {
        self.tiles.rich[t] = (self.tiles.rich[t] + amount).min(1.0);
    }

    /// Lays food down. Where food of another look lies, only the larger heap is worth keeping, but
    /// a store takes everything in, and one poisonous load spoils it all.
    pub fn lay(&mut self, t: usize, food: Food) {
        self.lay_for(t, food, Whose::Nobody);
    }

    /// The same, for its owner. Under a roof everything is the household's, and of two heaps in the open that
    /// become one the larger decides whose it is.
    pub fn lay_for(&mut self, t: usize, food: Food, whose: Whose) {
        let whose = self.home_on(t).map_or(whose, |h| self.whose_home(h));
        let mut all = food;
        let pile = self.tiles.pile[t];
        if self.tiles.pile_look[t] == food.look as i8 || pile > 0.0 && self.tiles.home[t] >= 0 {
            all = if pile > food.amount {
                self.pile_on(t).with(food)
            } else {
                all.with(self.pile_on(t))
            };
        } else if self.tiles.pile_look[t] >= 0 && self.tiles.pile[t] > food.amount {
            self.ledger[10] += food.amount * food.dry;
            return;
        } else {
            self.ledger[10] += pile * self.tiles.pile_dry[t];
        }
        if self.tiles.pile_look[t] < 0 || pile <= food.amount {
            self.tiles.pile_whose[t] = whose.code();
        }
        self.tiles.pile_look[t] = all.look as i8;
        self.tiles.pile[t] = all.amount;
        self.tiles.pile_toxin[t] = all.toxin;
        self.tiles.pile_bitter[t] = all.bitter;
        self.tiles.pile_foul[t] = all.foul;
        self.tiles.pile_dry[t] = all.dry;
        self.mark(t);
    }

    pub fn pile_on(&self, t: usize) -> Food {
        Food {
            look: self.tiles.pile_look[t] as u8,
            amount: self.tiles.pile[t],
            toxin: self.tiles.pile_toxin[t],
            bitter: self.tiles.pile_bitter[t],
            foul: self.tiles.pile_foul[t],
            dry: self.tiles.pile_dry[t],
        }
    }

    pub fn shrink_pile(&mut self, t: usize, amount: f64) {
        self.tiles.pile[t] -= amount;
        if self.tiles.pile[t] < WITHERED {
            self.tiles.pile[t] = 0.0;
            self.tiles.pile_look[t] = -1;
            self.tiles.pile_whose[t] = 0;
            self.mark(t);
        }
    }

    /// Share of the rot that is kept away from food on t.
    fn keeps(&self, t: usize) -> f64 {
        if self.is_granary(t) {
            return self.facts[GRANARY_KEEPS];
        }
        let (kept, barrels) = (gives(&KEEPS, self.roof(t)), self.in_barrels(t));
        (kept + (BARREL_KEEPS - kept).max(0.0) * barrels).max(self.cellar_keeps(t))
    }

    pub fn rot_piles(&mut self) {
        let every = self.every(PILE_EVERY) as usize;
        for t in (self.tick as usize % every..self.tiles.pile.len()).step_by(every) {
            if self.tiles.pile_look[t] >= 0 && !self.swims_there(t) {
                let (pile, dry) = (self.tiles.pile[t], self.tiles.pile_dry[t]);
                let salted = self.salted(t, every as f64);
                let lost = every as f64 * ROT * self.spoils(t) * salted * (1.0 - self.keeps(t)) * self.dry_spoils(t, dry);
                // What is not dry goes first.
                self.ledger[4] += lost * dry;
                self.tiles.pile_dry[t] = (dry * pile / (pile - 0.5 * lost).max(1e-9)).min(1.0);
                self.shrink_pile(t, lost);
                let spills = every as f64 * self.spills(t) * self.spoils(t);
                if spills > 0.0 && self.tiles.pile_look[t] >= 0 {
                    self.ledger[11] += spills.min(self.tiles.pile[t]) * self.tiles.pile_dry[t];
                    self.shrink_pile(t, spills);
                }
            }
        }
    }

    pub fn burn_down(&mut self) {
        for k in 0..self.fires.len() {
            let t = self.fires[k] as usize;
            self.tiles.fire[t] =
                if self.weather[0] > 0 && !self.sheltered(t) { 0 } else { self.tiles.fire[t] - 1 };
            if self.tiles.fire[t] <= 0 {
                self.mark(t);
            }
        }
        let fire = &self.tiles.fire;
        self.fires.retain(|&t| fire[t as usize] > 0);
    }
}
