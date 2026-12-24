//! Port of isosim/agent/craft.py.

use crate::settings::*;
use crate::simulation::World;

impl World {
    fn can_treat(&self, i: usize, t: usize, how: u8) -> bool {
        match how {
            SOAK => self.can_drink(t),
            CRACK => true,
            _ => self.hearths > 0 && self.fire_near(self.px[i], self.py[i]),
        }
    }

    pub fn answers_to(&self, look: u8) -> u8 {
        if look == MEAT {
            return COOK;
        }
        match self.facts.treat[look as usize] {
            0 => 0,
            k => CRACK + k - 1,
        }
    }

    pub fn treat(&mut self, i: usize, t: usize, how: u8) -> f64 {
        if self.held[i] <= 0.0 || !self.can_treat(i, t, how) {
            return 0.0;
        }
        if self.answers_to(self.held_look[i] as u8) == how {
            let q = self.held_quality[i] + WORK;
            self.held_quality[i] = if q < 1.0 { q } else { 1.0 };
        } else {
            let left = self.held[i] - SPOIL;
            self.held[i] = if left >= WITHERED { left } else { 0.0 };
        }
        WORK_COST
    }

    pub fn light_fire(&mut self, t: usize) -> f64 {
        if self.map.kind[t] == SEA || self.wet[t] {
            return 0.0;
        }
        if self.hearth[t] > 0 {
            self.hearth[t] = (self.hearth[t] + FUEL).min(FUEL_FULL);
        } else if self.weather[0] == 0 {
            let odds = if self.map.kind[t] == self.facts.tinder { CATCH } else { CATCH_RARELY };
            if self.rng.unit() < odds {
                self.hearth[t] = FUEL;
                self.hearths += 1;
                self.mark(t);
            }
        }
        WORK_COST
    }

    pub fn plant(&mut self, i: usize, t: usize) -> f64 {
        let look = self.held_look[i];
        if self.held[i] < SEEDLING || look == MEAT as i8 || !self.map.fertile[t] || self.plant_at[t] >= 0 || self.burning[t] > 0 {
            return 0.0;
        }
        let left = self.held[i] - SEEDLING;
        self.held[i] = if left >= WITHERED { left } else { 0.0 };
        if self.rng.unit() < GROWTH[self.map.kind[t] as usize] * (self.moist[t] + 0.3) {
            if let Some(f) = self.free_plant() {
                self.put_plant(f, t, look as u8, SPROUT);
                self.planted += 1;
            }
        }
        WORK_COST
    }

    pub fn build(&mut self, i: usize, t: usize) -> f64 {
        if self.map.kind[t] == SEA || self.wet[t] {
            return 0.0;
        }
        let v = self.shelter[t] + BUILDING * self.mass[i];
        self.shelter[t] = if v < 1.0 { v } else { 1.0 };
        self.mark(t);
        WORK_COST
    }

    pub fn wear(&mut self) {
        if self.hearths > 0 {
            let mut burning = 0;
            for t in 0..self.hearth.len() {
                if self.hearth[t] > 0 {
                    self.hearth[t] -= 1;
                    if self.hearth[t] > 0 {
                        burning += 1;
                    } else {
                        self.mark(t);
                    }
                }
            }
            self.hearths = burning;
        }
        let mut t = (self.tick % 10) as usize;
        while t < self.shelter.len() {
            if self.shelter[t] > 0.0 {
                let left = self.shelter[t] - 10.0 * CRUMBLE;
                self.shelter[t] = if left > 0.0 { left } else { 0.0 };
                self.mark(t);
            }
            t += 10;
        }
    }
}
