//! Fields ripen all at once. A plant that is cared for in worked ground puts what it gains by that into grain, which nobody
//! can eat while it is green. At the end of summer all of it is ripe in the same days, far more than can be eaten
//! there and then; what still stands when the frosts begin falls and is lost. Dry grain keeps for a year under a roof,
//! and spoils in the wet.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// How ripe grain is in these days, from 0 when it begins to grow to 1.
    pub fn ripeness(&self) -> f64 {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        if year < RIPE_FROM {
            year / RIPE_FROM
        } else if year < RIPE_TO {
            1.0
        } else {
            0.0
        }
    }

    pub fn is_ripe(&self) -> bool {
        self.ripeness() >= 1.0
    }

    /// The part of plant f that people can take: its leaves, and its grain once that is ripe.
    #[inline]
    pub fn food_on(&self, f: usize) -> f64 {
        let leaves = self.leaves(f);
        let grain = self.plants.grain[f];
        if grain > WITHERED && self.is_ripe() {
            leaves + grain
        } else {
            leaves
        }
    }

    /// Does ripe grain stand on tile t, more than there are leaves?
    pub fn grain_on(&self, t: usize) -> bool {
        self.harvests && usize::try_from(self.tiles.plant_at[t]).is_ok_and(|f| self.grain_share(f) > MOSTLY)
    }

    /// How much of plant f a gatherer finds to be grain, from 0 to 1.
    pub(crate) fn grain_share(&self, f: usize) -> f64 {
        let all = self.food_on(f);
        if all > self.leaves(f) {
            self.plants.grain[f] / all
        } else {
            0.0
        }
    }

    /// How much grain stands or lies on t, green or ripe, and how ripe it is.
    pub(crate) fn see_grain(&self, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.harvests {
            return;
        }
        let stands = usize::try_from(self.tiles.plant_at[t]).map_or(0.0, |f| self.plants.grain[f]);
        let lies = self.tiles.pile[t] * self.tiles.pile_dry[t];
        if stands + lies <= WITHERED {
            return;
        }
        place[P_GRAIN] = near * ((stands + lies) / EARS).min(1.0) as f32;
        place[P_RIPE] = near * if stands > lies { self.ripeness() as f32 } else { 1.0 };
    }

    /// How much of a crop plant f is: cared for, and in worked ground.
    pub fn crop(&self, f: usize) -> f64 {
        self.plants.care[f] * self.tiles.tilled[self.plants.tile[f] as usize]
    }

    /// The ears fill, for so many ticks' worth of growth at the best rate, or fall once their time is over.
    pub(super) fn fill_ears(&mut self, f: usize, ticks: f64) {
        let t = self.plants.tile[f] as usize;
        let grain = self.plants.grain[f];
        // Ears fill from spring until they are ripe.
        if (self.tick % YEAR) as f64 >= RIPE_FROM * YEAR as f64 {
            return;
        }
        let crop = self.crop(f);
        let most = EARS * crop;
        let more = EARS_FILL * ticks * crop * self.plants.biomass[f].min(1.0) * (1.0 - grain / most.max(1e-9)).max(0.0);
        if more <= 0.0 {
            return;
        }
        self.plants.grain[f] = grain + more;
        self.draw_nutrients(t, HARVEST_NUTRIENT / CROP_FOOD * more);
        self.mark(t);
    }

    /// What nobody has cut falls after its time and goes back to the ground.
    pub(super) fn shed(&mut self, f: usize, ticks: f64) {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        if self.plants.grain[f] <= 0.0 || !(RIPE_TO..RIPE_TO + 0.1).contains(&year) {
            return;
        }
        let falls = (self.plants.grain[f] * (SHEDS * ticks).min(1.0)).max(WITHERED).min(self.plants.grain[f]);
        self.lose_grain(f, falls);
    }

    pub(super) fn lose_grain(&mut self, f: usize, falls: f64) {
        let t = self.plants.tile[f] as usize;
        self.plants.grain[f] -= falls;
        self.feed_soil(t, HARVEST_NUTRIENT / CROP_FOOD * falls);
        self.mark(t);
    }

    /// Takes some of what grows on plant f, leaves and grain alike.
    pub(crate) fn pick(&mut self, f: usize, amount: f64) {
        let grain = amount * self.grain_share(f);
        self.plants.grain[f] = (self.plants.grain[f] - grain).max(0.0);
        self.plants.biomass[f] -= amount - grain;
    }

    /// The same for tests and trials.
    pub fn pick_by_hand(&mut self, f: usize, amount: f64) {
        self.pick(f, amount);
        self.mark(self.plants.tile[f] as usize);
    }

    /// How fast food that is so dry goes bad on tile t, next to leaves.
    pub(super) fn dry_spoils(&self, t: usize, dry: f64) -> f64 {
        let grain = if self.sheltered(t) { DRY_ROTS } else { DAMP_ROTS };
        1.0 - dry * (1.0 - grain)
    }
}
