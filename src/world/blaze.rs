//! Fire that gets away from whoever lit it. It lives on what stands on the ground, passes from tile
//! to tile, and ends where there is nothing dry left to burn.

use super::terrain::SIDES;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// What burns on tile t apart from what people built there, from 0 to 1.
    fn fuel_around(&self, t: usize) -> f64 {
        let leaves = match self.tiles.plant_at[t] {
            f if f >= 0 => self.leaves(f as usize).min(1.0),
            _ => 0.0,
        };
        let all = FUEL_GRASS * self.tiles.grass[t]
            + FUEL_LEAVES * leaves
            + FUEL_TREES * (self.tiles.trees[t] + self.tiles.fallen[t]);
        all.min(1.0)
    }

    /// Everything on tile t that burns, from 0 to 1.
    pub fn fuel(&self, t: usize) -> f64 {
        let wall = self.work_on(t).map_or(0.0, |k| self.works.wood[k].min(1.0));
        let built = match self.core_on(t) {
            Some(h) => self.core_burns(h),
            None => self.roof(t).min(1.0) * (1.0 - self.fireproof(t)),
        };
        let wood = built.max(wall);
        (self.fuel_around(t) + FUEL_WOOD * wood).min(1.0)
    }

    /// Buckets of water that it takes to wet everything on tile t through: one for bare ground.
    pub fn soaks_up(&self, t: usize) -> f64 {
        let Some(h) = self.home_on(t).filter(|_| self.has_buckets) else { return 1.0 };
        let squares = self.homes.wide[h].max(1) as f64 * self.homes.deep[h].max(1) as f64;
        1.0 + SOAKS_UP * self.homes.strength[h] / squares
    }

    /// How dry tile t is, from 0 to 1. Under a roof or on a wall it does not matter what the ground
    /// holds, only what was poured over it or rains on it.
    pub fn dryness(&self, t: usize) -> f64 {
        if self.map.kind[t] <= FRESH || self.weather[0] > 0 {
            return 0.0;
        }
        let built = self.roof(t) > 0.0 || self.work_on(t).is_some();
        let ground = if built { 0.0 } else { self.tiles.moist[t] / TOO_DAMP };
        (1.0 - ground).max(0.0) * (1.0 - self.tiles.doused[t])
    }

    /// Fire takes hold of tile t, if it is not out at once.
    pub fn set_ablaze(&mut self, t: usize) {
        if self.tiles.blaze[t] <= 0.0 && self.fuel(t) * self.dryness(t) > GOES_OUT {
            self.tiles.blaze[t] = CATCHES;
            self.blazes.push(t as u32);
            self.note(Kind::Ablaze, -1, -1, t);
            self.mark(t);
        }
    }

    /// Fire may pass from tile t to those beside it.
    pub(super) fn pass_on(&mut self, t: usize, odds: f64) {
        let (x, y) = self.map.grid.place(t);
        for (sx, sy) in SIDES {
            let Some(n) = self.map.grid.tile(x + sx, y + sy) else { continue };
            let (wx, wy) = SIDES[self.air.side];
            let wind = match sx * wx + sy * wy {
                1 => FANNED,
                -1 => 1.0 / FANNED,
                _ => 1.0,
            };
            let odds = odds * wind * self.fuel(n) * self.dryness(n) * self.sparks_take(n);
            if self.tiles.blaze[n] <= 0.0 && odds > 0.0 && self.rng.unit() < odds {
                self.set_ablaze(n);
            }
        }
    }

    /// Sparks fly from the fires of people, and what is ablaze burns on. Under a roof no spark flies.
    pub fn burn_on(&mut self) {
        if !self.set.has(STOCKS) {
            return;
        }
        for k in 0..self.fires.len() {
            let t = self.fires[k] as usize;
            if self.tiles.home[t] < 0 {
                self.pass_on(t, SPARKS * self.sparks);
                self.singe(t, HEARTH_HEAT);
            }
        }
        for k in 0..self.blazes.len() {
            let t = self.blazes[k] as usize;
            let heat = self.tiles.blaze[t];
            if heat <= 0.0 {
                continue; // somebody put it out
            }
            self.pass_on(t, PASSES_ON * heat);
            self.consume(t, heat);
            let aim = self.fuel(t) * self.dryness(t);
            let heat = heat + FLARES * (aim - heat);
            self.tiles.doused[t] = (self.tiles.doused[t] - BOILS_OFF * heat / self.soaks_up(t)).max(0.0);
            self.tiles.blaze[t] = if heat < GOES_OUT { 0.0 } else { heat };
            self.mark(t);
        }
        let blaze = &self.tiles.blaze;
        self.blazes.retain(|&t| blaze[t as usize] > 0.0);
    }

    /// Grass and leaves on tile t go up in a tick of fire so hot.
    fn singe(&mut self, t: usize, heat: f64) {
        let some = BURNS_GRASS * heat;
        self.tiles.grass[t] *= 1.0 - some;
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            self.plants.biomass[f] -= some * self.leaves(f);
            self.plants.grain[f] *= 1.0 - some;
            self.mark(t);
        }
    }

    /// What a tick of fire so hot takes from tile t, and from whoever is there.
    fn consume(&mut self, t: usize, heat: f64) {
        self.singe(t, heat);
        self.set_trees(t, (self.tiles.trees[t] - BURNS_TREES * heat).max(0.0));
        self.set_fallen(t, (self.tiles.fallen[t] - BURNS_TREES * heat).max(0.0));
        let some = BURNS_GRASS * heat;
        if self.tiles.pile_look[t] >= 0 {
            self.shrink_pile(t, some * self.tiles.pile[t]);
        }
        if let Some(k) = self.work_on(t) {
            self.scorch_work(k, BURNS_WOOD * heat);
        }
        if let Some(h) = self.home_on(t) {
            // What is left of it falls in when homes age.
            let burns = BURNS_WOOD * heat * (1.0 - self.fireproof(t));
            if self.homes.what[h] > 0 {
                self.char_core(h, burns);
            } else {
                self.homes.strength[h] = (self.homes.strength[h] - burns).max(1e-9);
            }
        }
        self.feed_soil(t, ASH * heat);
        if self.has_buckets {
            self.radiate(t, heat);
        }
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && self.tile(i) == t {
                // A home burns in one spot, and whoever is awake steps out of it. Grass and trees burn
                // all around.
                let awake = self.agents.asleep[i] <= 0;
                let hot = if awake { heat.min(self.fuel_around(t)) } else { heat };
                self.agents.hurt[i] += SCORCHES * hot;
                self.agents.asleep[i] = 0;
                if self.agents.hurt[i] >= 1.0 {
                    self.die(i, BURNT);
                }
            }
        }
    }

    /// The heat of a blaze hurts whoever stands beside it.
    fn radiate(&mut self, t: usize, heat: f64) {
        let (x, y) = self.map.grid.centre(t);
        let mut near = [usize::MAX; 16];
        let mut n = 0;
        self.crowd.each(x, y, HOT_WITHIN, |i| {
            if n < near.len() && self.agents.energy[i] > 0.0 && self.tile(i) != t && self.gap_to(i, t) <= HOT_WITHIN {
                near[n] = i;
                n += 1;
            }
        });
        for &i in &near[..n] {
            self.agents.hurt[i] += RADIATES * heat;
            if self.agents.hurt[i] >= 1.0 {
                self.die(i, BURNT);
            }
        }
    }

    /// What was poured out dries off again.
    pub(super) fn dry_off(&mut self, t: usize) {
        self.tiles.doused[t] *= 1.0 - DRIES_OFF * self.every(SOIL_EVERY) as f64;
    }
}
