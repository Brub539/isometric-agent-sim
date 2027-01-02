//! What a body does on its own in one tick: ageing, warmth, digestion, thirst and healing.

use crate::constants::*;
use crate::simulation::World;
use crate::world::sunlight::brightness;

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
        // A small body burns more for its size [real: Kleiber 1932], and carries more fat for it.
        let fat = FAT * (0.25 + 0.75 * grown).powf(-0.25);
        self.agents.cap[i] = mass * fat * (45.0 + 55.0 * (x * q * q * q * q / 0.08192));
    }

    /// Kleiber: the resting rate goes with mass to the power 3/4.
    fn resting_rate(&self, i: usize) -> f64 {
        let genes = &self.agents.genes[i];
        let root = self.agents.mass[i].sqrt();
        let upkeep = LIMB_UPKEEP * genes[HACNS1]
            + GUT_UPKEEP * genes[DIET]
            + IMMUNE_UPKEEP * genes[RESISTANCE];
        let fever = if self.agents.sick[i] > 0 { FEVER } else { 0.0 };
        self.burns * BASAL_COST * root * root.sqrt() * (1.0 + upkeep + fever + self.agents.thinking[i])
    }

    /// Air temperature as it feels to i on tile t.
    pub fn feels(&self, i: usize, t: usize, lit: f64) -> f64 {
        if self.is_below(i) {
            let still = matches!(self.agents.last_action[i], REST | SLEEP);
            return CAVE_AIR + if still { 0.0 } else { WORK_WARMS } - WET_CHILL * self.agents.soaked[i];
        }
        let fire = self.fire_near(self.agents.x[i], self.agents.y[i]);
        let wet = if self.in_water(i, t) { 1.0 } else { self.agents.soaked[i] };
        let cabin = self.under_roof(i);
        // Whoever lies on the bare ground loses heat to it. Under a roof there is bedding.
        let lies = self.agents.asleep[i] > 0 && !self.agents.carried[i];
        let ground = if lies { BARE_GROUND * (1.0 - self.roof(t)).max(0.0) * (1.0 - cabin) } else { 0.0 };
        let air = self.air(t, lit) - ground;
        // Walls and bedding keep warmth in when it is cold, and the sun out when it is hot.
        let walls = gives(&HOME_WARMTH, self.roof(t).max(CABIN * cabin)).min((20.0 - air).max(0.0));
        let still = matches!(self.agents.last_action[i], REST | SLEEP);
        let works = if self.agents.asleep[i] <= 0 && !still { WORK_WARMS } else { 0.0 };
        self.sunshine(t) + works + air + walls
            + if self.roof(t) > 0.0 { 0.0 } else { self.lee(t) }
            + if fire { FIRE_WARMTH + gives(&HEARTH, self.roof(t)) } else { 0.0 }
            - WET_CHILL * wet * (1.0 - self.map.steam.get(t).map_or(0.0, |&warm| warm as f64))
            - WIND_CHILL * self.pours_on(t) * (1.0 - cabin) * (1.0 - self.lee(t) / (LEE + 3.0 * LEE_ASIDE))
    }

    /// How much of its usual work i gets done in this heat [real: about half in the sun of a hot noon,
    /// Foster et al. 2021].
    pub fn vigour(&self, i: usize) -> f64 {
        let over = self.feels(i, self.tile(i), self.light()) - self.critical(i) - COMFORT;
        1.0 / (1.0 + HEAT_SLOWS * over.max(0.0))
    }

    pub fn swims(&self, t: usize) -> bool {
        (self.map.kind[t] == SEA && !self.map.is_firm(t) || self.tiles.wet[t]) && !self.map.floored(t)
    }

    /// How much of a storm reaches tile t, from 0 to 1. Trees break half of it, a hut all.
    pub fn pours_on(&self, t: usize) -> f64 {
        if self.weather[0] <= 0 || !self.set.has(EXPOSED) {
            return 0.0;
        }
        let trees = if self.map.kind[t] == FOREST { 0.5 } else { 0.0 };
        1.0 - (self.roof(t) / HUT).clamp(trees, 1.0)
    }

    /// What tiredness takes away, from 0 to 1. It is hardly felt until late.
    pub fn weary(&self, i: usize) -> f64 {
        let tired = self.agents.tired[i];
        if self.set.has(SLEEPING) {
            tired * tired
        } else {
            tired
        }
    }

    /// Swimming and rain wet the skin, and air and fire dry it.
    fn get_wet(&mut self, i: usize, t: usize) {
        if !self.set.has(EXPOSED) {
            return;
        }
        let pours = self.pours_on(t) * (1.0 - self.under_roof(i));
        if let Some(b) = self.aboard(i).filter(|_| pours > 0.0) {
            self.boats.missed[b][ROOF] += 0.02 * pours;
        }
        let change = if self.in_water(i, t) {
            1.0
        } else if pours > 0.0 {
            pours / SOAKING
        } else if self.fire_near(self.agents.x[i], self.agents.y[i]) {
            -1.0 / DRYING_BY_FIRE
        } else {
            -1.0 / DRYING
        };
        self.agents.soaked[i] = (self.agents.soaked[i] + change).clamp(0.0, 1.0);
    }

    /// Whoever is tired enough falls asleep.
    pub fn can_sleep(&self, i: usize, t: usize) -> bool {
        let drowsy = if self.light() < 0.05 { DROWSY_IN_THE_DARK } else { DROWSY };
        self.set.has(SLEEPING) && !self.in_water(i, t) && self.agents.tired[i] >= drowsy
    }

    /// Being awake tires, and only sleep makes up for it: well where it is warm and dry, badly where
    /// one shivers. Whoever is tired out falls asleep on the spot. Cold, thirst, hunger, a
    /// blow or one on the door wake up; so does having slept enough.
    fn sleep(&mut self, i: usize, t: usize, extra: f64) {
        if !self.set.has(SLEEPING) {
            return;
        }
        if self.agents.carried[i] {
            self.agents.tired[i] = 0.0;
            return;
        }
        if self.agents.asleep[i] <= 0 {
            self.agents.tired[i] = (self.agents.tired[i] + WEARYING).min(1.0);
            if self.agents.tired[i] >= 1.0 && !self.in_water(i, t) {
                self.agents.asleep[i] = SLEEP_CYCLE;
            }
            return;
        }
        let pours = self.pours_on(t);
        let good = (1.0 - (1.0 - COLD_SLEEP) * extra / SHIVER) * (1.0 - (1.0 - WET_SLEEP) * pours);
        self.agents.tired[i] = (self.agents.tired[i] - SLEEPS_OFF * good).max(0.0);
        let a = &self.agents;
        let raided = self.home_on(t).is_some_and(|h| self.raided(h));
        let needs = a.core[i] < 0.5 * (BODY_TEMPERATURE + COLD_CORE)
            || a.water[i] <= 0.0
            || a.energy[i] < 0.1 * a.cap[i]
            || raided;
        // In the dark people sleep on when they are rested.
        let rested = a.tired[i] <= 0.0 && self.light() >= 0.05;
        // A whole cycle has gone by, and the next one begins.
        let whole = a.asleep[i] == 1;
        let left = if whole { SLEEP_CYCLE } else { a.asleep[i] - 1 };
        self.agents.asleep[i] = if needs || rested { 0 } else { left };
        if whole {
            self.settle(i, t);
        }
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
            self.agents.water[i] -= self.dries * SWEAT * (air - low - COMFORT);
            // Heat tires whoever is awake in it.
            if self.agents.asleep[i] <= 0 {
                let more = WEARYING * (air - low - COMFORT) / 10.0;
                self.agents.tired[i] = (self.agents.tired[i] + more).min(1.0);
            }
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

    /// What act a costs i on top of `work`, which is the same for all work, and how it tires.
    pub fn toil(&mut self, i: usize, a: u8, work: f64) -> f64 {
        if !self.toils || work <= 0.0 {
            return 0.0;
        }
        let hard = match a {
            FARM | BUILD | LAY | PROP | SHORE | RAIL | INTER | SET_RAIL | MOW | SET_TREE => FIELD_WORK,
            HEW | DIG | CUT_HOLE => HEAVY_WORK,
            CUT => ROCK_WORK,
            _ => return 0.0,
        };
        if hard == HEAVY_WORK {
            self.agents.tired[i] = (self.agents.tired[i] + TIRING).min(1.0);
        }
        (hard * WORK_COST - work).max(0.0)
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
        self.get_wet(i, t);
        let extra = self.keep_warm(i, t, lit);
        self.sleep(i, t, extra);
        let night = 1.0 - brightness(self.tick);
        let asleep = NAP_COST + (ASLEEP_COST - NAP_COST) * night;
        let still = if self.agents.asleep[i] > 0 { asleep } else { 1.0 };
        let mut cost = rate * (still + extra);
        if self.agents.pregnant[i] > 0 {
            cost += MOTHER_COST / PREGNANCY as f64;
            self.agents.pregnant[i] = (self.agents.pregnant[i] - 1).max(1);
        }
        cost -= self.digest(i);
        self.agents.energy[i] = (self.agents.energy[i] - cost).min(self.agents.cap[i]);
        self.nurse(i);
        self.has_lunch(i);
        self.suffer(i)
    }

    /// Thirst, cold, poison and illness wound; time heals. Returns what killed it, or LIVING.
    fn suffer(&mut self, i: usize) -> u8 {
        let (mut harm, mut why) = (0.0, LIVING);
        if self.set.has(THIRSTY) {
            self.agents.water[i] -= self.dries * WATER_LOSS;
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
        let cared = if self.tick < self.agents.cared_until[i] { self.agents.cared[i] } else { 0.0 };
        if poison > 0.0 {
            (harm, why) = (harm + POISON_HARM * poison * (1.0 - cared), POISONED);
            self.agents.energy[i] -= POISON_COST * poison;
            self.agents.poison[i] = (poison - POISON_OUT * (1.0 + CARE_CLEARS * cared)).max(0.0);
        }
        if self.agents.sick[i] > 0 {
            let resistance = 1.0 - 0.8 * self.agents.genes[i][RESISTANCE];
            (harm, why) = (harm + SICK_HARM * resistance * self.agents.fever[i] * (1.0 - cared), ILLNESS);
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
            let speed = match self.agents.asleep[i] > 0 {
                _ if !self.set.has(SLEEPING) => 1.0,
                true => HEALS_ASLEEP,
                false => HEALS_AWAKE,
            };
            self.agents.hurt[i] = (self.agents.hurt[i] - speed * HEALING).max(0.0);
        }
        LIVING
    }
}
