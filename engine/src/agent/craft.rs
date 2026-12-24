//! TODO

use crate::settings::*;
use crate::simulation::World;

impl World {
    fn can_treat(&self, i: usize, t: usize, how: u8) -> bool {
        match how {
            SOAK => self.can_drink(t),
            CRACK => true,
            _ => self.hearths > 0 && self.fire_near(self.agents.x[i], self.agents.y[i]),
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
        if self.agents.held[i] <= 0.0 || !self.can_treat(i, t, how) {
            return 0.0;
        }
        if self.answers_to(self.agents.held_look[i] as u8) == how {
            let q = self.agents.held_quality[i] + WORK;
            self.agents.held_quality[i] = if q < 1.0 { q } else { 1.0 };
        } else {
            let left = self.agents.held[i] - SPOIL;
            self.agents.held[i] = if left >= WITHERED { left } else { 0.0 };
        }
        WORK_COST
    }

    pub fn light_fire(&mut self, t: usize) -> f64 {
        if self.map.kind[t] == SEA || self.tiles.wet[t] {
            return 0.0;
        }
        if self.tiles.hearth[t] > 0 {
            self.tiles.hearth[t] = (self.tiles.hearth[t] + FUEL).min(FUEL_FULL);
        } else if self.weather[0] == 0 {
            let odds = if self.map.kind[t] == self.facts.tinder { CATCH } else { CATCH_RARELY };
            if self.rng.unit() < odds {
                self.tiles.hearth[t] = FUEL;
                self.hearths += 1;
                self.mark(t);
            }
        }
        WORK_COST
    }

    pub fn plant(&mut self, i: usize, t: usize) -> f64 {
        let look = self.agents.held_look[i];
        if self.agents.held[i] < SEEDLING || look == MEAT as i8 || !self.map.fertile[t] || self.tiles.plant_at[t] >= 0 || self.tiles.burning[t] > 0 {
            return 0.0;
        }
        let left = self.agents.held[i] - SEEDLING;
        self.agents.held[i] = if left >= WITHERED { left } else { 0.0 };
        if self.rng.unit() < GROWTH[self.map.kind[t] as usize] * (self.tiles.moist[t] + 0.3) {
            if let Some(f) = self.free_plant() {
                self.put_plant(f, t, look as u8, SPROUT);
                self.planted += 1;
            }
        }
        WORK_COST
    }

    pub fn build(&mut self, i: usize, t: usize) -> f64 {
        if self.map.kind[t] == SEA || self.tiles.wet[t] {
            return 0.0;
        }
        let v = self.tiles.shelter[t] + BUILDING * self.agents.mass[i];
        self.tiles.shelter[t] = if v < 1.0 { v } else { 1.0 };
        self.mark(t);
        WORK_COST
    }

    pub fn wear(&mut self) {
        if self.hearths > 0 {
            let mut burning = 0;
            for t in 0..self.tiles.hearth.len() {
                if self.tiles.hearth[t] > 0 {
                    self.tiles.hearth[t] -= 1;
                    if self.tiles.hearth[t] > 0 {
                        burning += 1;
                    } else {
                        self.mark(t);
                    }
                }
            }
            self.hearths = burning;
        }
        let mut t = (self.tick % 10) as usize;
        while t < self.tiles.shelter.len() {
            if self.tiles.shelter[t] > 0.0 {
                let left = self.tiles.shelter[t] - 10.0 * CRUMBLE;
                self.tiles.shelter[t] = if left > 0.0 { left } else { 0.0 };
                self.mark(t);
            }
            t += 10;
        }
    }
}
