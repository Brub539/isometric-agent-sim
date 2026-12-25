//! Plants: they grow, seed, die and evolve. How many there are is up to the land.

use super::sunlight::MEAN_LIGHT;
use crate::constants::*;
use crate::simulation::World;

/// What a plant passes on to its seedlings.
#[derive(Clone, Copy)]
pub struct Seed {
    pub look: u8,
    pub toxin: f64,
    pub bitter: f64,
}

impl World {
    /// The first plants: each look stands for one of the eight kinds, and which is a matter of
    /// chance.
    pub fn begin_plants(&mut self) {
        let mut deck = KINDS;
        if self.set.has(HIDDEN_FACTS) {
            for k in (1..LOOKS).rev() {
                deck.swap(k, self.rng.below(k + 1));
            }
        }
        for k in 0..self.map.land.len() {
            if self.rng.unit() < 0.5 {
                let look = self.rng.below(LOOKS) as u8;
                let (toxin, bitter) = deck[look as usize];
                let grown = SPROUT + (1.0 - SPROUT) * self.rng.unit();
                self.sprout(self.map.land[k] as usize, Seed { look, toxin, bitter }, grown);
            }
        }
    }

    /// How well the light, the water and the nutrients of a tile let a plant grow, around 0.5.
    fn growing(&self, t: usize, lit: f64) -> f64 {
        let light = if self.sunlit(t) { lit } else { 0.3 * lit } / MEAN_LIGHT;
        let soil =
            if self.set.has(SOIL) { self.tiles.moist[t].min(self.tiles.rich[t]) } else { 0.6 };
        light * self.growing_warmth(t) * PLENTY * soil * soil
    }

    pub fn tend_plants(&mut self) {
        let lit = self.light();
        let every = PLANT_EVERY as usize;
        let last = self.plants.len();
        for f in (self.tick as usize % every..last).step_by(every) {
            let b = self.plants.biomass[f];
            if b <= 0.0 {
                continue;
            }
            let t = self.plants.tile[f] as usize;
            if self.rng.unit() < PLANT_EVERY as f64 / PLANT_LIFE {
                self.uproot(f);
                continue;
            }
            self.grow(f, PLANT_EVERY as f64 * self.growing(t, lit));
            let frost = (1.0 - 4.0 * self.growing_warmth(t)).max(0.0);
            let leaves = (self.plants.biomass[f] - ROOTS).max(0.0);
            self.plants.biomass[f] -= FROST_BITES * PLANT_EVERY as f64 * frost * leaves;
            self.plants.care[f] *= 1.0 - PLANT_EVERY as f64 / CARE_LASTS;
            if self.rng.unit() < SEEDS * PLANT_EVERY as f64 * b * lit / MEAN_LIGHT {
                self.cast_seed(f);
            }
        }
        if self.rng.unit() < WILD_SEEDS * self.map.land.len() as f64 {
            let seed = Seed {
                look: self.rng.below(LOOKS) as u8,
                toxin: self.rng.unit(),
                bitter: self.rng.unit(),
            };
            let t = self.random_land();
            self.settle_seed(t, seed);
        }
    }

    /// Grows plant f by so many ticks' worth of growth at the best rate, and takes the nutrients
    /// for it.
    pub fn grow(&mut self, f: usize, ticks: f64) {
        let t = self.plants.tile[f] as usize;
        let b = self.plants.biomass[f];
        let price = POISON_PRICE * self.plants.toxin[f] + BITTER_PRICE * self.plants.bitter[f];
        let more =
            PLANT_RATE * ticks * (1.0 - price) * b * (1.0 - b / (1.0 + BRED * self.plants.care[f]));
        self.plants.biomass[f] = b + more;
        self.tiles.rich[t] = (self.tiles.rich[t] - HARVEST_NUTRIENT * more).max(0.0);
        self.mark(t);
    }

    fn cast_seed(&mut self, f: usize) {
        let g = self.map.grid;
        let (x, y) = g.place(self.plants.tile[f] as usize);
        let mut hop = || self.rng.below(2 * SPREAD_REACH + 1) as i32 - SPREAD_REACH as i32;
        let near = g.tile(x + hop(), y + hop());
        let far = self.rng.unit() < FAR_SEEDS;
        let there = if far { Some(self.random_land()) } else { near };
        let Some(t) = there else { return };
        let mut seed = self.seed_of(f);
        if self.set.has(ARMS_RACE) {
            seed.toxin = (seed.toxin + PLANT_MUTATION * self.rng.normal()).clamp(0.0, 1.0);
            seed.bitter = (seed.bitter + PLANT_MUTATION * self.rng.normal()).clamp(0.0, 1.0);
            if self.rng.unit() < LOOK_MUTATION {
                seed.look = self.rng.below(LOOKS) as u8;
            }
        }
        self.settle_seed(t, seed);
    }

    pub fn seed_of(&self, f: usize) -> Seed {
        let (look, toxin) = (self.plants.look[f], self.plants.toxin[f]);
        Seed { look, toxin, bitter: self.plants.bitter[f] }
    }

    /// Can anything take root here?
    pub fn vacant(&self, t: usize) -> bool {
        self.tiles.plant_at[t] < 0
            && GROWTH[self.map.kind[t] as usize] > 0.0
            && self.tiles.fire[t] <= 0
            && self.tiles.home[t] < 0
            && !self.map.cave[t]
    }

    fn settle_seed(&mut self, t: usize, seed: Seed) {
        if !self.vacant(t) {
            return;
        }
        let mut odds = GROWTH[self.map.kind[t] as usize] * (self.tiles.moist[t] + 0.3);
        if self.set.has(RARITY) {
            let share = self.looks[seed.look as usize] as f64
                / self.looks.iter().sum::<i32>().max(1) as f64;
            odds *= 1.0 - CROWDING * share;
        }
        if self.rng.unit() < odds {
            self.sprout(t, seed, SPROUT);
        }
    }

    pub fn sprout(&mut self, t: usize, seed: Seed, biomass: f64) {
        let f = self.free_plants.pop().map_or_else(|| self.plants.push(), |f| f as usize);
        self.plants.tile[f] = t as u32;
        self.plants.look[f] = seed.look;
        self.plants.biomass[f] = biomass;
        self.plants.care[f] = 0.0;
        self.plants.toxin[f] = seed.toxin;
        self.plants.bitter[f] = seed.bitter;
        self.tiles.plant_at[t] = f as i32;
        self.looks[seed.look as usize] += 1;
        self.mark(t);
    }

    pub fn uproot(&mut self, f: usize) {
        let t = self.plants.tile[f] as usize;
        self.plants.biomass[f] = 0.0;
        self.looks[self.plants.look[f] as usize] -= 1;
        self.free_plants.push(f as u32);
        self.tiles.plant_at[t] = -1;
        self.mark(t);
    }

    pub fn random_land(&mut self) -> usize {
        self.map.land[self.rng.below(self.map.land.len())] as usize
    }
}
