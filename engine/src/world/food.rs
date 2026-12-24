//! Port of isosim/world/food.py.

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
        let low = if self.moist[t] < self.rich[t] { self.moist[t] } else { self.rich[t] };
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
        while f < self.plantx.len() {
            if self.plantx[f] >= 0 {
                let t = self.planty[f] as usize * self.set.w + self.plantx[f] as usize;
                if self.burning[t] > 0 || self.rng.unit() < PLANT_EVERY as f64 / PLANT_LIFE as f64 {
                    self.uproot(f, t);
                } else {
                    let b = self.biomass[f];
                    let more = PLANT_RATE * PLANT_EVERY as f64 * self.limit(t, lit) * self.seasonal(self.look[f] as usize) * b * (1.0 - b);
                    self.biomass[f] = b + more;
                    self.mark(t);
                    if self.set.has(SOIL) {
                        let left = self.rich[t] - HARVEST_NUTRIENT * more;
                        self.rich[t] = if left > 0.0 { left } else { 0.0 };
                    }
                }
            }
            f += PLANT_EVERY as usize;
        }
    }

    pub fn uproot(&mut self, f: usize, t: usize) {
        self.plant_at[t] = -1;
        self.plantx[f] = -1;
        self.biomass[f] = 0.0;
        self.count[self.look[f] as usize] -= 1;
        self.free[f / 64] |= 1 << (f % 64);
        self.mark(t);
    }

    /// The lowest empty plant slot.
    pub fn free_plant(&self) -> Option<usize> {
        self.free.iter().position(|&w| w != 0).map(|k| k * 64 + self.free[k].trailing_zeros() as usize)
    }

    pub fn put_plant(&mut self, f: usize, t: usize, look: u8, biomass: f64) {
        self.plant_at[t] = f as i32;
        self.plantx[f] = (t % self.set.w) as i32;
        self.planty[f] = (t / self.set.w) as i32;
        self.look[f] = look;
        self.count[look as usize] += 1;
        self.biomass[f] = biomass;
        self.free[f / 64] &= !(1 << (f % 64));
        self.mark(t);
    }

    pub fn sow(&mut self, mut amount: f64, grown: bool) {
        let slots = self.plantx.len();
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
                if !self.map.fertile[t] || self.plant_at[t] >= 0 || self.burning[t] > 0 {
                    continue;
                }
                let kind = self.map.kind[t] as usize;
                let mut odds = GROWTH[kind] * (1.0 - CROWDING * self.count[look as usize] as f64 / slots as f64);
                if self.set.has(SOIL) && !grown {
                    odds *= self.moist[t] + 0.3;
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
            let f = self.rng.below(self.plantx.len());
            if self.plantx[f] >= 0 {
                let x = self.plantx[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - SPREAD_REACH as i32;
                let y = self.planty[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - SPREAD_REACH as i32;
                let (w, h) = (self.set.w as i32, self.set.h as i32);
                let on_map = x >= 0 && x < w && y >= 0 && y < h;
                return (on_map.then_some((y * w + x) as usize), self.look[f]);
            }
        }
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        (Some(t), self.rng.below(LOOKS) as u8)
    }

    pub fn pile_up(&mut self, t: usize, look: u8, amount: f64, quality: f64) {
        if self.pile_look[t] == look as i8 {
            self.pile_quality[t] = (self.pile[t] * self.pile_quality[t] + amount * quality) / (self.pile[t] + amount);
            self.pile[t] += amount;
        } else {
            self.pile_look[t] = look as i8;
            self.pile[t] = amount;
            self.pile_quality[t] = quality;
            self.mark(t);
        }
    }

    pub fn clear_pile(&mut self, t: usize) {
        self.pile_look[t] = -1;
        self.pile[t] = 0.0;
        self.mark(t);
    }

    pub fn rot_piles(&mut self) {
        let mut t = (self.tick % 10) as usize;
        while t < self.pile.len() {
            if self.pile_look[t] >= 0 {
                self.pile[t] -= 10.0 * ROT * (1.0 - self.shelter[t]);
                if self.pile[t] < WITHERED {
                    self.clear_pile(t);
                }
            }
            t += 10;
        }
    }
}
