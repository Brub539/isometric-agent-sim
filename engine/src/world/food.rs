//! Port of isosim/world/food.py.

use super::sunlight::brightness;
use crate::settings::*;
use crate::simulation::World;

impl World {
    #[inline]
    pub fn worth(&self, i: usize, t: usize) -> f64 {
        let d = self.genes[i][DIET];
        if self.map.ttype[t] == GRASS {
            1.25 - 0.5 * d
        } else {
            0.35 + 0.9 * d
        }
    }

    pub fn meal(&self, i: usize, t: usize) -> f64 {
        let mut youth = 1.0 - self.age[i] as f64 / MAX_AGE as f64;
        if youth < 0.5 {
            youth = 0.5;
        }
        FOOD_ENERGY * self.worth(i, t) * youth
    }

    pub fn grow(&mut self, mut amount: f64, always: bool) {
        if self.set.sun && !always {
            amount = amount * brightness(self.tick) / (DAYLIGHT * 2.0 / 3.0);
        }
        let mut n = amount as i64;
        if self.rng.unit() < amount - n as f64 {
            n += 1;
        }
        let mut slot = 0;
        for _ in 0..n {
            while slot < self.foodx.len() && self.foodx[slot] >= 0 {
                slot += 1;
            }
            if slot == self.foodx.len() {
                return;
            }
            for attempt in 0..6 {
                let Some(t) = self.pick_site(attempt) else { continue };
                if !self.map.fertile[t] || self.food_at[t] >= 0 {
                    continue;
                }
                if self.rng.unit() < GROWTH[self.map.ttype[t] as usize] && (always || self.sunlit(t)) {
                    self.plant(slot, t);
                    break;
                }
            }
        }
    }

    fn plant(&mut self, slot: usize, t: usize) {
        self.food_at[t] = slot as i16;
        self.foodx[slot] = (t % self.set.w) as i32;
        self.foody[slot] = (t / self.set.w) as i32;
        self.midx[slot] = self.foodx[slot] as f64 + 0.5;
        self.midy[slot] = self.foody[slot] as f64 + 0.5;
        self.rays.iter_mut().for_each(|r| r.known[slot / 64] &= !(1 << (slot % 64)));
    }

    fn pick_site(&mut self, attempt: usize) -> Option<usize> {
        if attempt == 0 && self.grave >= 0 {
            let t = self.grave as usize;
            self.grave = -1;
            return Some(t);
        }
        if self.rng.unit() < SEED_SPREAD && !self.foodx.is_empty() {
            let f = self.rng.below(self.foodx.len());
            if self.foodx[f] >= 0 {
                let reach = SPREAD_REACH as i32;
                let x = self.foodx[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - reach;
                let y = self.foody[f] + self.rng.below(2 * SPREAD_REACH + 1) as i32 - reach;
                let inside = x >= 0 && x < self.set.w as i32 && y >= 0 && y < self.set.h as i32;
                return inside.then(|| y as usize * self.set.w + x as usize);
            }
        }
        Some(self.map.land[self.rng.below(self.map.land.len())] as usize)
    }
}
