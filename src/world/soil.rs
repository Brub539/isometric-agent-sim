//! Water, nutrients and grass on every tile, and food that lies about and rots.

use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

impl World {
    pub fn begin_soil(&mut self) {
        for t in 0..self.map.kind.len() {
            let dry = self.map.kind[t] > FRESH;
            self.tiles.wet[t] = self.map.kind[t] == FRESH;
            self.tiles.moist[t] = self.map.rain[t];
            self.tiles.rich[t] = if dry { 0.35 + 0.5 * self.map.rain[t] } else { 0.0 };
            self.tiles.grass[t] = if self.has_grass(t) { 0.5 } else { 0.0 };
            self.mark(t);
        }
    }

    #[inline]
    pub fn has_grass(&self, t: usize) -> bool {
        matches!(self.map.kind[t], GRASS | FOREST | MARSH)
    }

    /// Rain, water, nutrients that come back, grass that grows.
    pub fn renew_soil(&mut self) {
        if self.tick % SOIL_EVERY != 0 {
            return;
        }
        self.renew_water();
        let wetness = self.wetness();
        for t in 0..self.map.kind.len() {
            let aim = (self.map.rain[t] * wetness).min(1.0);
            self.tiles.moist[t] += 0.12 * (aim - self.tiles.moist[t]);
            if self.map.kind[t] > FRESH {
                self.tiles.rich[t] += RENEWAL * (1.0 - self.tiles.rich[t]);
                self.grow_grass(t);
            }
        }
    }

    fn grow_grass(&mut self, t: usize) {
        if !self.has_grass(t) {
            self.tiles.grass[t] = 0.0;
            return;
        }
        let g = self.tiles.grass[t].max(0.02);
        let rate = GRASS_RATE * SOIL_EVERY as f64 * self.tiles.moist[t] / 0.5;
        self.tiles.grass[t] = (g + rate * g * (1.0 - g)).min(1.0);
    }

    pub fn feed_soil(&mut self, t: usize, amount: f64) {
        self.tiles.rich[t] = (self.tiles.rich[t] + amount).min(1.0);
    }

    /// Lays food down. Where food of another look lies, only the larger heap is worth keeping, but
    /// a store takes everything in, and one poisonous load spoils it all.
    pub fn lay(&mut self, t: usize, food: Food) {
        let mut all = food;
        let pile = self.tiles.pile[t];
        if self.tiles.pile_look[t] == food.look as i8 || pile > 0.0 && self.tiles.home[t] >= 0 {
            all = if pile > food.amount {
                self.pile_on(t).with(food)
            } else {
                all.with(self.pile_on(t))
            };
        } else if self.tiles.pile_look[t] >= 0 && self.tiles.pile[t] > food.amount {
            return;
        }
        self.tiles.pile_look[t] = all.look as i8;
        self.tiles.pile[t] = all.amount;
        self.tiles.pile_toxin[t] = all.toxin;
        self.tiles.pile_bitter[t] = all.bitter;
        self.mark(t);
    }

    pub fn pile_on(&self, t: usize) -> Food {
        Food {
            look: self.tiles.pile_look[t] as u8,
            amount: self.tiles.pile[t],
            toxin: self.tiles.pile_toxin[t],
            bitter: self.tiles.pile_bitter[t],
        }
    }

    pub fn shrink_pile(&mut self, t: usize, amount: f64) {
        self.tiles.pile[t] -= amount;
        if self.tiles.pile[t] < WITHERED {
            self.tiles.pile[t] = 0.0;
            self.tiles.pile_look[t] = -1;
            self.mark(t);
        }
    }

    /// Share of the rot that is kept away from food on t.
    fn keeps(&self, t: usize) -> f64 {
        KEEPS * self.roof(t)
    }

    pub fn rot_piles(&mut self) {
        const EVERY: usize = 10;
        for t in (self.tick as usize % EVERY..self.tiles.pile.len()).step_by(EVERY) {
            if self.tiles.pile_look[t] >= 0 {
                self.shrink_pile(t, EVERY as f64 * ROT * (1.0 - self.keeps(t)));
            }
        }
    }

    /// Fires burn down. Whoever is at home puts wood from the pile on before the hearth goes out.
    pub fn burn_down(&mut self) {
        for k in 0..self.fires.len() {
            let t = self.fires[k] as usize;
            if let Some(h) = self.home_on(t).filter(|&h| self.homes.wood[h] >= 1.0) {
                let mut manned = false;
                self.each_inside(h, |_| manned = true);
                if manned && self.tiles.fire[t] <= 1 {
                    self.homes.wood[h] -= 1.0;
                    self.tiles.fire[t] += FUEL;
                }
            }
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
