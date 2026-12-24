//! TODO

use super::sunlight::MEAN_LIGHT;
use crate::settings::*;
use crate::simulation::World;

impl World {
    #[inline]
    fn limit(&self, t: usize, lit: f64) -> f64 {
        let b = if self.sunlit(t) { lit / MEAN_LIGHT } else { 0.3 * lit / MEAN_LIGHT };
        if !self.set.has(SOIL) {
            return 0.6 * b;
        }
        let low = if self.tiles.moist[t] < self.tiles.rich[t] { self.tiles.moist[t] } else { self.tiles.rich[t] };
        low * b
    }

    fn seasonal(&self, look: usize) -> f64 {
        if !self.set.has(SEASONS) {
            return 1.0;
        }
        if self.tick % YEAR * 4 / YEAR == (self.facts.rhythm[look] % 4) as i32 { IN_SEASON } else { OUT_OF_SEASON }
    }

    pub fn tend_plants(&mut self) {
        let lit = self.light();
        let mut f = (self.tick % PLANT_EVERY) as usize;
        while f < self.plants.x.len() {
            if self.plants.x[f] >= 0 {
                let t = self.plants.y[f] as usize * self.set.w + self.plants.x[f] as usize;
                if self.tiles.burning[t] > 0 || self.rng.unit() < PLANT_EVERY as f64 / PLANT_LIFE as f64 {
                    self.uproot(f, t);
                } else {
                    let b = self.plants.biomass[f];
                    let more = PLANT_RATE * PLANT_EVERY as f64 * self.limit(t, lit) * self.seasonal(self.plants.look[f] as usize) * b * (1.0 - b);
                    self.plants.biomass[f] = b + more;
                    self.mark(t);
                    if self.set.has(SOIL) {
                        let left = self.tiles.rich[t] - HARVEST_NUTRIENT * more;
                        self.tiles.rich[t] = if left > 0.0 { left } else { 0.0 };
                    }
                }
            }
            f += PLANT_EVERY as usize;
        }
    }

    pub fn uproot(&mut self, f: usize, t: usize) {
        self.tiles.plant_at[t] = -1;
        self.plants.x[f] = -1;
        self.plants.biomass[f] = 0.0;
        self.sown.count[self.plants.look[f] as usize] -= 1;
        self.sown.free[f / 64] |= 1 << (f % 64);
        self.mark(t);
    }

    /// The lowest empty plant slot.
    pub fn free_plant(&self) -> Option<usize> {
        self.sown.free.iter().position(|&w| w != 0).map(|k| k * 64 + self.sown.free[k].trailing_zeros() as usize)
    }

    pub fn put_plant(&mut self, f: usize, t: usize, look: u8, biomass: f64) {
        self.tiles.plant_at[t] = f as i32;
        self.plants.x[f] = (t % self.set.w) as i32;
        self.plants.y[f] = (t / self.set.w) as i32;
        self.plants.look[f] = look;
        self.sown.count[look as usize] += 1;
        self.plants.biomass[f] = biomass;
        self.sown.free[f / 64] &= !(1 << (f % 64));
        self.mark(t);
    }

    pub fn sow(&mut self, mut amount: f64, grown: bool) {
        let slots = self.plants.x.len();
        if !grown {
            amount = amount * self.light() / MEAN_LIGHT;
        }
        let mut n = amount as usize;
        if self.rng.unit() < amount - n as f64 {
            n += 1;
        }
        for _ in 0..n {
            let Some(slot) = self.free_plant() else { return };
            for _ in 0..6 {
                let (t, look) = self.pick_site();
                let Some(t) = t else { continue };
                if !self.map.fertile[t] || self.tiles.plant_at[t] >= 0 || self.tiles.burning[t] > 0 {
                    continue;
                }
                let kind = self.map.kind[t] as usize;
                let mut odds = GROWTH[kind] * (1.0 - CROWDING * self.sown.count[look as usize] as f64 / slots as f64);
                if self.set.has(SOIL) && !grown {
                    odds *= self.tiles.moist[t] + 0.3;
                }
                if self.rng.unit() < odds {
                    let b = if grown { SPROUT + (1.0 - SPROUT) * self.rng.unit() } else { SPROUT };
                    self.put_plant(slot, t, look, b);
                    break;
                }
            }
        }
    }

    fn pick_site(&mut self) -> (Option<usize>, u8) {
        if self.rng.unit() < SEED_SPREAD {
            let f = self.rng.below(self.plants.x.len());
            if self.plants.x[f] >= 0 {
                let x = self.plants.x[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - SPREAD_REACH as i32;
                let y = self.plants.y[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - SPREAD_REACH as i32;
                let (w, h) = (self.set.w as i32, self.set.h as i32);
                let on_map = x >= 0 && x < w && y >= 0 && y < h;
                return (on_map.then_some((y * w + x) as usize), self.plants.look[f]);
            }
        }
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        (Some(t), self.rng.below(LOOKS) as u8)
    }

    pub fn pile_up(&mut self, t: usize, look: u8, amount: f64, quality: f64) {
        if self.tiles.pile_look[t] == look as i8 {
            self.tiles.pile_quality[t] = (self.tiles.pile[t] * self.tiles.pile_quality[t] + amount * quality) / (self.tiles.pile[t] + amount);
            self.tiles.pile[t] += amount;
        } else {
            self.tiles.pile_look[t] = look as i8;
            self.tiles.pile[t] = amount;
            self.tiles.pile_quality[t] = quality;
            self.mark(t);
        }
    }

    pub fn clear_pile(&mut self, t: usize) {
        self.tiles.pile_look[t] = -1;
        self.tiles.pile[t] = 0.0;
        self.mark(t);
    }

    pub fn rot_piles(&mut self) {
        let mut t = (self.tick % 10) as usize;
        while t < self.tiles.pile.len() {
            if self.tiles.pile_look[t] >= 0 {
                self.tiles.pile[t] -= 10.0 * ROT * (1.0 - self.tiles.shelter[t]);
                if self.tiles.pile[t] < WITHERED {
                    self.clear_pile(t);
                }
            }
            t += 10;
        }
    }
}
