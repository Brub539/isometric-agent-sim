//! Plants: they grow, seed, die and evolve. How many there are is up to the land.

use super::sunlight::MEAN_LIGHT;
use crate::constants::*;
use crate::simulation::World;

/// Where a plant came from when that is not another one: it was here before the first people, or
/// someone sowed it.
pub const FIRST: i32 = -1;
pub const SOWN: i32 = -2;

/// What a plant passes on to its seedlings.
#[derive(Clone, Copy)]
pub struct Seed {
    pub look: u8,
    pub toxin: f64,
    pub bitter: f64,
}

impl World {
    /// The first plants stand in patches of one look, thick on good ground and thin on poor. Each
    /// look stands for one of the eight kinds, and which is a matter of chance.
    pub fn begin_plants(&mut self) {
        let mut deck = KINDS;
        if self.set.has(HIDDEN_FACTS) {
            for k in (1..LOOKS).rev() {
                deck.swap(k, self.rng.below(k + 1));
            }
        }
        let land = self.map.land.clone();
        let patch = |world: &mut Self, k: usize| {
            let t = land[world.rng.below(land.len())] as usize;
            (world.map.grid.place(t), k % LOOKS)
        };
        let count = land.len().div_ceil(PATCH);
        let patches: Vec<_> = (0..count).map(|k| patch(self, k)).collect();
        for &t in &land {
            let t = t as usize;
            let (x, y) = self.map.grid.place(t);
            let near = |p: &&((i32, i32), usize)| (p.0 .0 - x).pow(2) + (p.0 .1 - y).pow(2);
            let look = patches.iter().min_by_key(near).unwrap().1;
            if self.vacant(t) && self.rng.unit() < self.welcome(t) {
                let (toxin, bitter) = deck[look];
                let grown = SPROUT + (1.0 - SPROUT) * self.tiles.rich[t] * self.rng.unit();
                self.sprout(t, Seed { look: look as u8, toxin, bitter }, grown, FIRST);
            }
        }
    }

    /// Odds that a seed takes root on t, if nothing else is against it.
    fn welcome(&self, t: usize) -> f64 {
        self.growth(t) * (self.tiles.moist[t] + 0.3)
    }

    /// How well the light, the water and the nutrients of a tile let a plant grow, around 0.5.
    fn growing(&self, t: usize, lit: f64) -> f64 {
        let light = if self.sunlit(t) { lit } else { 0.3 * lit } / MEAN_LIGHT;
        let soil =
            if self.set.has(SOIL) { self.tiles.moist[t].min(self.tiles.rich[t]) } else { 0.6 };
        let loose = 1.0 + LOOSE * self.tiles.tilled[t];
        light * self.warmth_for_plants(t) * PLENTY * soil * soil * loose * (1.0 - self.tiles.foul[t])
    }

    /// The same under a cover, which a bed of dung warms.
    fn warmth_for_plants(&self, t: usize) -> f64 {
        let more = if self.tiles.shelter[t] < 1.0 { 0.0 } else { COVER_WARMS * self.winter_kept_off(t) };
        (self.growing_warmth(t) + more).min(1.0)
    }

    pub fn tend_plants(&mut self) {
        let lit = self.light();
        let every = self.every(PLANT_EVERY) as usize;
        let ticks = every as f64;
        let all_rest = WINTER_REST * ((-self.season() - 0.2) / 0.5).clamp(0.0, 1.0);
        let last = self.plants.len();
        for f in (self.tick as usize % every..last).step_by(every) {
            let b = self.plants.biomass[f];
            if b <= 0.0 {
                continue;
            }
            let t = self.plants.tile[f] as usize;
            let rests = all_rest * (1.0 - self.winter_kept_off(t));
            // What bears grain lives until that is ripe.
            if self.rng.unit() < ticks / PLANT_LIFE && self.plants.grain[f] < WITHERED {
                self.uproot(f);
                continue;
            }
            let grows = ticks * self.growing(t, lit) * (1.0 - rests);
            self.grow(f, grows);
            self.swell(f, grows);
            self.shed(f, ticks);
            let frost = (1.0 - 4.0 * self.warmth_for_plants(t)).max(0.0);
            let leaves = (self.plants.biomass[f] - ROOTS - FROSTPROOF).max(0.0);
            let bites = (FROST_BITES * self.winter * ticks * frost).min(1.0);
            self.plants.biomass[f] -= bites * leaves;
            if rests > 0.0 {
                let left = (self.plants.biomass[f] - ROOTS).max(0.0);
                self.plants.biomass[f] -= (WITHERS * ticks * rests).min(1.0) * left;
                self.mark(t);
            }
            self.blight(f, ticks);
            self.plants.care[f] *= 1.0 - self.weeds_come(t) * ticks / CARE_LASTS;
            if self.rng.unit() < SEEDS * ticks * b * lit / MEAN_LIGHT {
                self.cast_seed(f);
            }
        }
    }

    /// Grows plant f by so many ticks' worth of growth at the best rate, and takes the nutrients
    /// for it.
    pub fn grow(&mut self, f: usize, ticks: f64) {
        let t = self.plants.tile[f] as usize;
        let b = self.plants.biomass[f];
        let price = POISON_PRICE * self.plants.toxin[f] + BITTER_PRICE * self.plants.bitter[f];
        // What a crop gains goes into its ears, where fields have a harvest.
        let ears = if self.harvests && !self.bears_greens(t) { self.crop(f) * (1.0 - self.summer) } else { 0.0 };
        let most = 1.0 + BRED * self.plants.care[f] * (1.0 - ears);
        let more = PLANT_RATE * ticks * (1.0 - price) * b * (1.0 - b / most);
        // On the best ground at noon one step can overshoot, and then swing out of all bounds.
        let more = more.clamp((most - b).min(0.0), (most - b).max(0.0));
        self.plants.biomass[f] = b + more;
        self.draw_nutrients(t, self.nutrients_in_leaves(f) * more);
        self.mark(t);
        if self.harvests {
            self.fill_ears(f, ticks);
        }
    }

    /// Nutrients bound in one unit of plant f's food. The better the care and the working of the
    /// ground, the fewer it takes.
    pub fn nutrients_in(&self, f: usize) -> f64 {
        let t = self.plants.tile[f] as usize;
        let crop = self.plants.care[f] * self.tiles.tilled[t];
        HARVEST_NUTRIENT / (1.0 + (CROP_FOOD - 1.0) * crop)
    }

    /// The same for what plant f gains in leaves now. With a harvest these are a crop only as far as fields feed people in summer:
    /// the rest of what care saves goes into the ears.
    pub fn nutrients_in_leaves(&self, f: usize) -> f64 {
        let green = if self.harvests && !self.bears_greens(self.plants.tile[f] as usize) { self.summer } else { 1.0 };
        HARVEST_NUTRIENT + green * (self.nutrients_in(f) - HARVEST_NUTRIENT)
    }

    fn cast_seed(&mut self, f: usize) {
        let g = self.map.grid;
        let from = self.plants.tile[f];
        let (x, y) = g.place(from as usize);
        let far = self.rng.unit() < WINDBORNE;
        let reach = if far { WIND_REACH } else { SPREAD_REACH };
        let mut hop = || self.rng.below(2 * reach + 1) as i32 - reach as i32;
        // What flies far goes with the wind.
        let blown = if far && self.boating { self.air.now.map(|v| (v * WIND_REACH as f64 / 2.0).round() as i32) } else { [0; 2] };
        let Some(mut t) = g.tile(x + hop() + blown[0], y + hop() + blown[1]) else { return };
        // Loose earth next to it catches what falls.
        if !far && self.is_field(from as usize) {
            t = self.loose_beside(from as usize, t);
        }
        let mut seed = self.seed_of(f);
        if self.set.has(ARMS_RACE) {
            seed.toxin = (seed.toxin + PLANT_MUTATION * self.rng.normal()).clamp(0.0, 1.0);
            seed.bitter = (seed.bitter + PLANT_MUTATION * self.rng.normal()).clamp(0.0, 1.0);
            if self.rng.unit() < LOOK_MUTATION {
                seed.look = self.rng.below(LOOKS) as u8;
            }
        }
        self.settle_seed(t, seed, from as i32);
    }

    pub fn seed_of(&self, f: usize) -> Seed {
        let (look, toxin) = (self.plants.look[f], self.plants.toxin[f]);
        Seed { look, toxin, bitter: self.plants.bitter[f] }
    }

    /// Can anything take root here?
    pub fn vacant(&self, t: usize) -> bool {
        self.tiles.plant_at[t] < 0
            && self.growth(t) > 0.0
            && self.tiles.fire[t] <= 0
            && self.tiles.worn[t] < TROD
            && self.tiles.blaze[t] <= 0.0
            && self.tiles.foul[t] < BARREN
            && !self.tiles.rest[t]
            && self.work_on(t).is_none_or(|k| self.works.gate[k])
            && !(self.on_grid && (self.tiles.home[t] >= 0 || self.site_on(t).is_some()))
            && !self.before_a_door(t)
            && !self.on_track(t)
            && !self.kept_clear(t)
    }

    fn settle_seed(&mut self, t: usize, seed: Seed, from: i32) {
        if !self.vacant(t) {
            return;
        }
        // Seedlings come up in the growing season.
        let mut odds = self.welcome(t) * self.growing_warmth(t);
        if self.set.has(RARITY) {
            let share = self.looks[seed.look as usize] as f64
                / self.looks.iter().sum::<i32>().max(1) as f64;
            odds *= 1.0 - CROWDING * share;
        }
        if self.rng.unit() < odds {
            self.sprout(t, seed, SPROUT, from);
        }
    }

    /// A plant comes up on t. `from`: the tile of its parent, or SOWN, or FIRST.
    pub fn sprout(&mut self, t: usize, seed: Seed, biomass: f64, from: i32) {
        let f = self.free_plants.pop().map_or_else(|| self.plants.push(), |f| f as usize);
        self.plants.tile[f] = t as u32;
        self.plants.look[f] = seed.look;
        self.plants.from[f] = from;
        self.plants.biomass[f] = biomass;
        (self.plants.care[f], self.plants.grain[f]) = (0.0, 0.0);
        self.plants.toxin[f] = seed.toxin;
        self.plants.bitter[f] = seed.bitter;
        self.tiles.plant_at[t] = f as i32;
        self.looks[seed.look as usize] += 1;
        self.mark(t);
    }

    pub fn uproot(&mut self, f: usize) {
        let t = self.plants.tile[f] as usize;
        self.lose_grain(f, self.plants.grain[f]);
        self.plants.biomass[f] = 0.0;
        self.looks[self.plants.look[f] as usize] -= 1;
        self.free_plants.push(f as u32);
        self.tiles.plant_at[t] = -1;
        self.mark(t);
    }
}
