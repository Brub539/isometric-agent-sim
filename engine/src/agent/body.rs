//! TODO

use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn resize(&mut self, i: usize) {
        let age = self.agents.age[i];
        let mut m = 0.6 + 0.8 * self.agents.genes[i][SIZE];
        if age < ADULT {
            m = m * (0.25 + 0.75 * age as f64 / ADULT as f64);
        }
        let x = age as f64 / MAX_AGE as f64;
        let q = 1.0 - x;
        self.agents.mass[i] = m;
        self.agents.cap[i] = m * (45.0 + 55.0 * (x * q * q * q * q / 0.08192));
    }

    fn basal(&self, i: usize) -> f64 {
        let r = self.agents.mass[i].sqrt();
        let mut rate = 1.0 + LIMB_UPKEEP * self.agents.genes[i][HACNS1] + IMMUNE_UPKEEP * self.agents.genes[i][RESISTANCE] + self.agents.thinking[i];
        if self.agents.sick[i] > 0 {
            rate += FEVER;
        }
        BASAL_COST * r * r.sqrt() * rate
    }

    pub fn feels(&self, i: usize, t: usize, lit: f64) -> f64 {
        let mut v = self.air(t, lit);
        if self.hearths > 0 && self.fire_near(self.agents.x[i], self.agents.y[i]) {
            v += FIRE_WARMTH;
        }
        if self.map.kind[t] == SEA || self.tiles.wet[t] { v - WET_CHILL } else { v }
    }

    #[inline]
    pub fn critical(&self, i: usize) -> f64 {
        BARE_CRITICAL - COAT_GAIN * self.agents.genes[i][COAT]
    }

    fn keep_warm(&mut self, i: usize, t: usize, lit: f64, rate: f64) -> f64 {
        if !self.set.has(TEMPERATURE) {
            return 0.0;
        }
        let (v, low) = (self.feels(i, t, lit), self.critical(i));
        let mut core = self.agents.core[i];
        let mut extra = 0.0;
        if v < low {
            let need = (low - v) / (BODY_TEMPERATURE - low) * (1.0 - HUDDLE_WARMTH * self.agents.company[i]) * (1.0 - SHELTER_WARMTH * self.tiles.shelter[t]);
            extra = if need < SHIVER { need } else { SHIVER };
            core -= 0.03 * (need - extra);
        } else if v > low + COMFORT && self.set.has(THIRSTY) {
            self.agents.water[i] -= SWEAT * (v - low - COMFORT) * (1.0 - SHELTER_WARMTH * self.tiles.shelter[t]);
        }
        if core < BODY_TEMPERATURE {
            core += 0.02;
        }
        self.agents.core[i] = if core < BODY_TEMPERATURE { core } else { BODY_TEMPERATURE };
        rate * extra
    }

    pub fn mother_near(&self, i: usize) -> Option<usize> {
        let m = self.agents.mother_slot[i];
        (m >= 0 && self.agents.energy[m as usize] > 0.0 && self.agents.uid[m as usize] == self.agents.mother[i]).then_some(m as usize)
    }

    fn nurse(&mut self, i: usize) {
        if self.agents.age[i] >= NURSING {
            return;
        }
        let Some(m) = self.mother_near(i) else { return };
        if self.agents.energy[m] < 0.2 * self.agents.cap[m] || self.apart2(i, m) > MOTHER_REACH * MOTHER_REACH {
            return;
        }
        if self.agents.energy[i] < self.agents.cap[i] {
            self.agents.energy[i] = (self.agents.energy[i] + MILK).min(self.agents.cap[i]);
            self.agents.energy[m] -= 1.2 * MILK;
        }
        if self.agents.water[i] < WATER_FULL && self.agents.water[m] > 0.3 {
            self.agents.water[i] = (self.agents.water[i] + 0.3).min(WATER_FULL);
            self.agents.water[m] -= 0.3;
        }
    }

    /// Everything a body does on its own in one tick. Returns why it died, or 0.
    pub fn live(&mut self, i: usize, t: usize, lit: f64) -> u8 {
        self.agents.age[i] += 1;
        if self.agents.rest[i] > 0 {
            self.agents.rest[i] -= 1;
        }
        self.resize(i);
        self.agents.frailty[i] *= GOMPERTZ_GROWTH;
        if (self.set.has(AGEING) && self.rng.unit() < self.agents.frailty[i]) || self.agents.age[i] >= MAX_AGE {
            return OLD;
        }
        let rate = self.basal(i);
        let mut cost = rate + self.keep_warm(i, t, lit, rate);
        if self.agents.pregnant[i] > 0 {
            cost += MOTHER_COST / PREGNANCY as f64;
            if self.agents.pregnant[i] > 1 {
                self.agents.pregnant[i] -= 1;
            }
        }

        if self.agents.gut[i] > 0.0 {
            let part = DIGEST * self.agents.mass[i];
            let e;
            if part >= self.agents.gut[i] {
                e = self.agents.broth[i];
                (self.agents.gut[i], self.agents.broth[i]) = (0.0, 0.0);
            } else {
                e = self.agents.broth[i] * (part / self.agents.gut[i]);
                self.agents.gut[i] -= part;
                self.agents.broth[i] -= e;
            }
            self.agents.gained[i] = e;
            self.agents.eaten[i] += e;
            cost -= e;
        }
        let e = self.agents.energy[i] - cost;
        self.agents.energy[i] = if e > self.agents.cap[i] { self.agents.cap[i] } else { e };
        self.nurse(i);

        let (mut harm, mut why) = (0.0, 0);
        if self.set.has(THIRSTY) {
            self.agents.water[i] -= WATER_LOSS;
            if self.agents.water[i] < 0.0 {
                self.agents.water[i] = 0.0;
                (harm, why) = (harm + PARCHED, THIRST);
            }
        }
        if self.agents.core[i] < COLD_CORE {
            (harm, why) = (harm + 0.004 * (COLD_CORE - self.agents.core[i]), EXPOSURE);
        }
        if self.agents.poison[i] > 0.0 {
            (harm, why) = (harm + POISON_HARM * self.agents.poison[i], POISONED);
            self.agents.energy[i] -= POISON_COST * self.agents.poison[i];
            let left = self.agents.poison[i] - POISON_OUT;
            self.agents.poison[i] = if left > 0.0 { left } else { 0.0 };
        }
        if self.agents.sick[i] > 0 {
            (harm, why) = (harm + SICK_HARM * (1.0 - 0.8 * self.agents.genes[i][RESISTANCE]), ILLNESS);
            self.agents.sick[i] -= 1;
            if self.agents.sick[i] == 0 {
                self.agents.immune[i] = IMMUNE_FOR;
            }
        } else if self.agents.immune[i] > 0 {
            self.agents.immune[i] -= 1;
        }
        if harm > 0.0 {
            self.agents.hurt[i] += harm;
            if self.agents.hurt[i] >= 1.0 {
                return why;
            }
        } else if self.agents.hurt[i] > 0.0 && self.agents.energy[i] > 0.2 * self.agents.cap[i] {
            let left = self.agents.hurt[i] - HEALING;
            self.agents.hurt[i] = if left > 0.0 { left } else { 0.0 };
        }
        0
    }
}
