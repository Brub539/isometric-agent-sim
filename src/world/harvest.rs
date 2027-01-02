//! Fields ripen all at once. A plant that is cared for in worked ground puts what it gains by that into grain, which nobody
//! can eat while it is green. At the end of summer all of it is ripe in the same days, far more than can be eaten
//! there and then; what still stands when the frosts begin falls and is lost. Dry grain keeps for a year under a roof,
//! and spoils in the wet.

use crate::constants::*;
use crate::agent::hands::{Food, Source};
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
        let crop = self.crop(f) * (1.0 - self.summer);
        let most = self.yields * EARS * crop;
        let more = self.yields * EARS_FILL * ticks * crop * self.plants.biomass[f].min(1.0) * (1.0 - grain / most.max(1e-9)).max(0.0);
        if more <= 0.0 {
            return;
        }
        self.ledger[1] += more;
        self.plants.grain[f] = grain + more;
        self.draw_nutrients(t, HARVEST_NUTRIENT / CROP_FOOD / self.yields * more);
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
        self.ledger[3] += falls;
        self.plants.grain[f] -= falls;
        self.feed_soil(t, HARVEST_NUTRIENT / CROP_FOOD / self.yields * falls);
        self.mark(t);
    }

    /// Takes some of what grows on plant f, leaves and grain alike.
    pub(crate) fn pick(&mut self, f: usize, amount: f64) {
        let grain = amount * self.grain_share(f);
        self.plants.grain[f] = (self.plants.grain[f] - grain).max(0.0);
        self.plants.biomass[f] -= amount - grain;
        self.leave_straw(self.plants.tile[f] as usize, grain);
        self.note_greens(f, amount - grain);
        self.ledger[0] += amount - grain;
        self.ledger[2] += grain;
    }

    /// Takes leaves and lets the grain stand.
    pub(crate) fn pick_leaves(&mut self, f: usize, amount: f64) {
        self.plants.biomass[f] -= amount;
        self.note_greens(f, amount);
        self.ledger[0] += amount;
    }

    /// What is picked under a cover in winter.
    fn note_greens(&mut self, f: usize, amount: f64) {
        if self.bears_greens(self.plants.tile[f] as usize) {
            self.ledger[18] += amount;
        }
    }

    /// Takes grain and leaves the leaves.
    pub(crate) fn pick_grain(&mut self, f: usize, amount: f64) {
        self.plants.grain[f] = (self.plants.grain[f] - amount).max(0.0);
        self.ledger[2] += amount;
        self.leave_straw(self.plants.tile[f] as usize, amount);
    }

    /// Who gathers from a ripe plant cuts the ears, and leaves go with them only once those are gone.
    pub(crate) fn cuts_ears(&self, i: usize, from: Source, food: Food) -> Food {
        match from {
            Source::Plant(f) if self.keeps_grain && food.dry > 0.0 && food.dry < 1.0 && self.plants.grain[f] > 0.05 && (self.agents.held[i] <= 0.0 || self.agents.held_dry[i] > MOSTLY) => {
                Food { amount: self.plants.grain[f], dry: 1.0, ..food }
            }
            _ => food,
        }
    }

    /// Does so much grain lie in the home on tile t that it lasts everybody who lives there until the end of winter?
    pub(crate) fn lasts_till_spring(&self, t: usize) -> bool {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        let days = (WINTER_ENDS - year).rem_euclid(1.0) * (YEAR / DAY) as f64;
        let mouths = self.mouths.get(t).map_or(1.0, |&n| n.max(1) as f64);
        self.tiles.pile[t] * self.tiles.pile_dry[t] > self.burns * A_MOUTH_A_DAY * days * mouths
    }

    /// Is i so low that it eats what is kept for winter? Children sooner than others.
    pub fn needs_grain(&self, i: usize) -> bool {
        let a = &self.agents;
        let low = if a.age[i] < ADULT { self.needs + 0.1 } else { self.needs };
        // What doesn't fit in at home would spoil anyway.
        // In spring and summer nothing has to last any more.
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        if !(RIPE_FROM..WINTER_ENDS).contains(&year) {
            return true;
        }
        // Nor does anybody save who has more than the house will need until spring, or than fits in.
        let plenty = || usize::try_from(a.home[i]).is_ok_and(|t| self.tiles.pile_dry[t] > MOSTLY && self.home_on(t).is_some() && (self.room_left(t) < 0.0 || self.lasts_till_spring(t)));
        !self.keeps_grain || !self.harvests || plenty() || (a.energy[i] + a.broth[i]) / a.cap[i] < low
    }

    /// Would i eat what it holds? Nobody eats the grain on the way home who can do without.
    pub fn may_eat_held(&self, i: usize) -> bool {
        self.agents.held_dry[i] <= MOSTLY || self.needs_grain(i)
    }

    /// What i would eat of what lies or grows on tile t: no grain, as long as it can do without.
    pub fn edible(&self, i: usize, t: usize) -> Option<(Source, Food)> {
        let (from, food) = self.within_reach(i, t).filter(|(from, _)| *from != Source::Hands)?;
        if food.dry <= 0.0 || self.needs_grain(i) {
            return Some((from, food));
        }
        match from {
            // In the days of the harvest there is more on the stalk than can be carried home.
            Source::Plant(f) if self.plants.grain[f] > FREE_TO_EAT => Some((from, food)),
            Source::Plant(f) => (self.leaves(f) > 0.02).then(|| (from, Food { amount: self.leaves(f), dry: 0.0, ..food })),
            _ => (food.dry <= MOSTLY).then_some((from, food)),
        }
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

    /// What there is to do for i in the fields now, for whoever tells everybody to farm: to tend what grows near its home
    /// from spring on, and to bring the grain home once it is ripe. None if it is at that, or in no state for it.
    fn field_work(&self, i: usize) -> Option<(u8, usize)> {
        let a = &self.agents;
        let well = (a.energy[i] + a.broth[i]) / a.cap[i] >= 0.4 && a.water[i] >= 0.4 * WATER_FULL && a.tired[i] <= 0.7;
        if a.energy[i] <= 0.0 || a.age[i] < ADULT || a.asleep[i] > 0 || !well || self.light() < 0.3 {
            return None;
        }
        let at = |goal: u8| a.goal[i] == goal && a.goal_at[i] >= 0;
        let home = usize::try_from(a.home[i]).ok();
        let (x, y) = self.map.grid.place(home.unwrap_or(self.tile(i)));
        let (u, v) = self.map.grid.place(self.tile(i));
        let far = |f: usize, both: bool| {
            let (p, q) = self.map.grid.place(self.plants.tile[f] as usize);
            (x - p).pow(2) + (y - q).pow(2) + if both { (u - p).pow(2) + (v - q).pow(2) } else { 0 }
        };
        let grows = (0..self.plants.len()).filter(|&f| self.plants.biomass[f] > 0.1);
        if self.is_ripe() {
            if at(PUT_BY) || at(GATHER) && a.held[i] <= 0.7 * self.arms_full(i) {
                return None;
            }
            if a.held[i] > 0.7 * self.arms_full(i) {
                return home.map(|t| (PUT_BY, t));
            }
            let f = grows.filter(|&f| self.plants.grain[f] > 0.3).min_by_key(|&f| far(f, true))?;
            return Some((GATHER, self.plants.tile[f] as usize));
        }
        if at(TEND) || self.tick % YEAR > (RIPE_FROM * YEAR as f64) as i32 {
            return None;
        }
        let f = grows.filter(|&f| self.plants.care[f] < 0.7 && !self.among_graves(self.plants.tile[f] as usize)).min_by_key(|&f| far(f, false)).filter(|&f| far(f, false) < 60)?;
        Some((TEND, self.plants.tile[f] as usize))
    }

    /// Whoever watches has told everybody to farm: those with time go to the fields.
    pub fn send_to_fields(&mut self) {
        for i in 0..self.agents.len() {
            if let Some((goal, t)) = self.field_work(i).filter(|_| self.told_to_farm && self.harvests) {
                self.order(i, goal, t, None);
            }
        }
    }
}
