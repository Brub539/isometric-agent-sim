//! What a body does on its own in one tick: ageing, warmth, digestion, thirst and healing.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Mass and room for fat, by age and genes.
    pub fn resize(&mut self, i: usize) {
        let age = self.agents.age[i];
        let grown = (age as f64 / ADULT as f64).min(1.0);
        let mass = (0.6 + 0.8 * self.agents.genes[i][SIZE]) * (0.25 + 0.75 * grown);
        // Stores peak in the prime of life, near 26 years, and dwindle after it.
        let x = (age as f64 / (80 * LIFE_YEAR) as f64).min(1.0);
        let q = 1.0 - x;
        self.agents.mass[i] = mass;
        self.agents.cap[i] = mass * (45.0 + 55.0 * (x * q * q * q * q / 0.08192));
    }

    /// Kleiber: the resting rate goes with mass to the power 3/4.
    fn resting_rate(&self, i: usize) -> f64 {
        let genes = &self.agents.genes[i];
        let root = self.agents.mass[i].sqrt();
        let upkeep = LIMB_UPKEEP * genes[HACNS1]
            + GUT_UPKEEP * genes[DIET]
            + IMMUNE_UPKEEP * genes[RESISTANCE];
        let fever = if self.agents.sick[i] > 0 { FEVER } else { 0.0 };
        BASAL_COST * root * root.sqrt() * (1.0 + upkeep + fever + self.agents.thinking[i])
    }

    /// Air temperature as it feels to i on tile t.
    pub fn feels(&self, i: usize, t: usize, lit: f64) -> f64 {
        let fire = self.fire_near(self.agents.x[i], self.agents.y[i]);
        let wet = self.map.kind[t] == SEA || self.tiles.wet[t];
        self.air(t, lit)
            + HOME_WARMTH * self.roof(t)
            + if fire { FIRE_WARMTH + HEARTH * self.roof(t) } else { 0.0 }
            - if wet { WET_CHILL } else { 0.0 }
    }

    /// Below this it has to make extra heat.
    #[inline]
    pub fn critical(&self, i: usize) -> f64 {
        BARE_CRITICAL - COAT_GAIN * self.agents.genes[i][COAT]
    }

    /// Returns the extra heat it makes, in multiples of the resting rate.
    fn keep_warm(&mut self, i: usize, t: usize, lit: f64) -> f64 {
        if !self.set.has(TEMPERATURE) {
            return 0.0;
        }
        let (air, low) = (self.feels(i, t, lit), self.critical(i));
        let mut core = self.agents.core[i];
        let mut extra = 0.0;
        if air < low {
            let alone = 1.0 - HUDDLE_WARMTH * self.agents.company[i];
            let need = (low - air) / (BODY_TEMPERATURE - low) * alone;
            extra = need.min(SHIVER);
            core -= CHILLING * (need - extra);
        } else if air > low + COMFORT {
            self.agents.water[i] -= SWEAT * (air - low - COMFORT);
        }
        if core < BODY_TEMPERATURE {
            core += WARMING;
        }
        self.agents.core[i] = core.min(BODY_TEMPERATURE);
        extra
    }

    /// Returns the energy that the gut hands over.
    fn digest(&mut self, i: usize) -> f64 {
        let gut = self.agents.gut[i];
        if gut <= 0.0 {
            return 0.0;
        }
        let part = (DIGEST * self.agents.mass[i] / gut).min(1.0);
        let energy = self.agents.broth[i] * part;
        self.agents.gut[i] = if part < 1.0 { gut * (1.0 - part) } else { 0.0 };
        self.agents.broth[i] -= energy;
        self.agents.eaten[i] += energy;
        energy
    }

    /// Everything a body does on its own in one tick. Returns why it died, or LIVING.
    pub fn live(&mut self, i: usize, t: usize, lit: f64) -> u8 {
        self.agents.age[i] += 1;
        self.agents.rest[i] = (self.agents.rest[i] - 1).max(0);
        self.resize(i);
        if self.set.has(AGEING) {
            self.agents.frailty[i] = (self.agents.frailty[i] * GOMPERTZ_GROWTH).min(OLDEST_ODDS);
            if self.agents.age[i] >= MAX_AGE || self.rng.unit() < self.agents.frailty[i] {
                return OLD;
            }
        }
        let rate = self.resting_rate(i);
        let mut cost = rate * (1.0 + self.keep_warm(i, t, lit));
        if self.agents.pregnant[i] > 0 {
            cost += MOTHER_COST / PREGNANCY as f64;
            self.agents.pregnant[i] = (self.agents.pregnant[i] - 1).max(1);
        }
        cost -= self.digest(i);
        self.agents.energy[i] = (self.agents.energy[i] - cost).min(self.agents.cap[i]);
        self.nurse(i);
        self.suffer(i)
    }

    /// Thirst, cold, poison and illness wound; time heals. Returns what killed it, or LIVING.
    fn suffer(&mut self, i: usize) -> u8 {
        let (mut harm, mut why) = (0.0, LIVING);
        if self.set.has(THIRSTY) {
            self.agents.water[i] -= WATER_LOSS;
            if self.agents.water[i] < 0.0 {
                self.agents.water[i] = 0.0;
                (harm, why) = (PARCHED, THIRST);
            }
        } else {
            self.agents.water[i] = WATER_FULL;
        }
        if self.agents.core[i] < COLD_CORE {
            (harm, why) = (harm + 0.004 * (COLD_CORE - self.agents.core[i]), EXPOSURE);
        }
        let poison = self.agents.poison[i];
        if poison > 0.0 {
            (harm, why) = (harm + POISON_HARM * poison, POISONED);
            self.agents.energy[i] -= POISON_COST * poison;
            self.agents.poison[i] = (poison - POISON_OUT).max(0.0);
        }
        if self.agents.sick[i] > 0 {
            let resistance = 1.0 - 0.8 * self.agents.genes[i][RESISTANCE];
            (harm, why) = (harm + SICK_HARM * resistance, ILLNESS);
            self.agents.sick[i] -= 1;
            if self.agents.sick[i] == 0 {
                self.agents.immune[i] = IMMUNE_FOR;
            }
        } else {
            self.agents.immune[i] = (self.agents.immune[i] - 1).max(0);
        }
        self.agents.hurt[i] += harm;
        if self.agents.hurt[i] >= 1.0 {
            return why;
        }
        if harm == 0.0 && self.agents.energy[i] > 0.2 * self.agents.cap[i] {
            self.agents.hurt[i] = (self.agents.hurt[i] - HEALING).max(0.0);
        }
        LIVING
    }
}
