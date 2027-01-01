//! Grazers beside people: how they come to bear them, what draws them, what they do to gardens, and
//! what they give. Nobody owns an animal, and nothing here asks who somebody is.

use super::animals::ROAMING;
use super::sunlight::brightness;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// What a grazer does besides grazing.
    pub(super) fn live_near_people(&mut self, a: usize) {
        if !self.set.has(HERDS) {
            return;
        }
        let w = &mut self.animals;
        w.milk[a] = (w.milk[a] - 1).max(0);
        w.food[a] = w.food[a].min(ANIMAL_FULL);
        // One that is kept knows where it belongs.
        if w.owner[a] < 0 {
            w.range_x[a] += (w.x[a] - w.range_x[a]) / RANGE_DRIFT;
            w.range_y[a] += (w.y[a] - w.range_y[a]) / RANGE_DRIFT;
        }
        if (self.tick + a as i32) % self.every(LOOKS_EVERY) == 0 {
            self.get_used_to_people(a);
            self.animals.lure[a] = self.what_draws(a);
        }
        self.browse(a);
        self.feed(a);
        self.eat_hay(a);
        let t = self.animal_tile(a);
        let drops = DROPS * self.animals.waste[a];
        self.animals.waste[a] -= drops;
        self.tiles.dung[t] += drops;
    }

    /// The nutrients in what a grazer has eaten come out of the ground it stands on. Whatever it
    /// drops, it has taken from somewhere.
    pub(super) fn swallow_grass(&mut self, a: usize, t: usize, energy: f64) {
        if self.set.has(HERDS) {
            let nutrients = (energy / GRASS_NUTRIENT).min(self.tiles.rich[t]);
            self.tiles.rich[t] -= nutrients;
            self.animals.waste[a] += nutrients;
        }
    }

    /// Dung breaks down into the ground, as far as that has room for it.
    pub(super) fn rot_dung(&mut self, t: usize) {
        let some = (self.every(SOIL_EVERY) as f64 * BREAKS_DOWN * self.tiles.dung[t])
            .min((1.0 - self.tiles.rich[t]).max(0.0));
        if some > 0.0 {
            self.tiles.dung[t] -= some;
            self.tiles.rich[t] += some;
        }
    }

    fn get_used_to_people(&mut self, a: usize) {
        if self.forgets_fear(a) {
            return;
        }
        let someone = self.nearest_person_to(a, USED_TO, false).is_some();
        let young = self.animals.age[a] < GROWN_AT;
        let change = match someone {
            _ if self.animals.mode[a] != ROAMING => 0.0,
            true => SOOTHED * if young { YOUNG_LEARN } else { 1.0 } * if self.lives_with_people(a) { AMONG_PEOPLE } else { 1.0 },
            // Those that are kept see their people every day.
            false if self.animals.owner[a] >= 0 => 0.0,
            false => -FORGETS,
        };
        self.calm_by(a, change * self.every(LOOKS_EVERY) as f64);
    }

    pub(super) fn calm_by(&mut self, a: usize, change: f64) {
        self.animals.calm[a] = (self.animals.calm[a] + change).clamp(0.0, 1.0);
    }

    /// Animal a was struck, and those around it saw that.
    pub fn alarm(&mut self, a: usize) {
        let wild = self.animals.owner[a] < 0;
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        // One that works with people every day has seen that before.
        let steady = self.drafts;
        let World { game_near, animals, .. } = self;
        game_near.each(x, y, ALARM_REACH, |b| {
            if (animals.x[b] - x).hypot(animals.y[b] - y) < ALARM_REACH {
                let works = steady && b != a && animals.owner[b] >= 0 && animals.taught[b] >= BROKEN_IN;
                if animals.calm[b] > 0.0 && !works {
                    animals.calm[b] *= if a == b { 0.0 } else { ALARMED };
                }
            }
        });
        if self.circle.on && wild {
            self.learn_fear(a);
        }
    }

    fn is_feed(&self, look: i8, toxin: f64) -> bool {
        (0..MEAT as i8).contains(&look) && toxin < REFUSES
    }

    /// Where the hour draws a grazer: to the shade in the heat, and to water when the sun is low, as
    /// far as there is any near by [real: grazers feed at dawn and dusk and lie up in the heat].
    fn hour_draws(&self, a: usize) -> Option<usize> {
        if self.animals.mode[a] != ROAMING {
            return None;
        }
        let here = self.animal_tile(a);
        let lit = brightness(self.tick);
        // By night they come out to graze, however warm it is.
        let hot = lit > 0.0 && self.air(here, self.light()) + FULL_SUN * lit > HOT_FOR_GRAZERS;
        let shade = |t: usize| self.map.kind[t] == FOREST;
        let by_water = |t: usize| {
            let mut wet = false;
            self.map.grid.sides(t, |n| wet |= self.tiles.wet[n]);
            wet && !self.tiles.wet[t] && self.map.kind[t] != SEA
        };
        let low = self.sun_side().abs();
        if hot {
            self.nearest_like(here, shade)
        } else if low > 0.65 {
            self.nearest_like(here, by_water)
        } else {
            None
        }
    }

    /// The nearest tile within reach of a grazer's wandering that is like that.
    fn nearest_like(&self, here: usize, like: impl Fn(usize) -> bool) -> Option<usize> {
        let (x, y) = self.map.grid.place(here);
        let ring = |r: i32| {
            let edge = move |dx: i32, dy: i32| dx.abs().max(dy.abs()) == r;
            (-r..=r)
                .flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(move |&(dx, dy)| edge(dx, dy))
        };
        (0..=HOUR_REACH).find_map(|r| {
            ring(r).filter_map(|(dx, dy)| self.map.grid.tile(x + dx, y + dy)).find(|&t| like(t))
        })
    }

    /// The tile that a hungry grazer is drawn to: the nearest with a garden plant, or
    /// with feed on the ground or in somebody's hands, or -1.
    fn what_draws(&self, a: usize) -> i32 {
        if let Some(t) = self.knows_of_hay(a) {
            return t as i32;
        }
        if let Some(t) = self.lick(a).or_else(|| self.hour_draws(a)) {
            return t as i32;
        }
        if self.animals.food[a] >= ANIMAL_BIRTH || self.animals.mode[a] != ROAMING {
            return -1;
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let mut best = (SMELLS * SMELLS, -1);
        let mut see = |tx: f64, ty: f64, t: usize| {
            let d2 = (tx - x).powi(2) + (ty - y).powi(2);
            if d2 < best.0 {
                best = (d2, t as i32);
            }
        };
        let (gx, gy, reach) = (x as i32, y as i32, SMELLS as i32);
        let bare = self.tiles.grass[self.animal_tile(a)] < GRAZED_DOWN;
        for ty in gy - reach..=gy + reach {
            for tx in gx - reach..=gx + reach {
                let Some(t) = self.map.grid.tile(tx, ty) else { continue };
                // One that is kept has learnt to leave them alone.
                let garden = self.animals.owner[a] < 0 && usize::try_from(self.tiles.plant_at[t])
                    .is_ok_and(|f| self.plants.care[f] * self.leaves(f) > TENDER);
                let feed = self.is_feed(self.tiles.pile_look[t], self.tiles.pile_toxin[t]);
                if garden || feed && self.tiles.home[t] < 0 || bare && self.tiles.hay[t] > 1.0 {
                    see(tx as f64 + 0.5, ty as f64 + 0.5, t);
                }
            }
        }
        self.crowd.each(x, y, SMELLS, |i| {
            if self.is_feed(self.agents.held_look[i], self.agents.held_toxin[i]) {
                see(self.agents.x[i], self.agents.y[i], self.tile(i));
            }
        });
        if best.1 < 0 && self.animals.owner[a] >= 0 {
            return self.pasture(a);
        }
        best.1
    }

    /// The stack that the people of a have made for it, if it is hungry and used to them. Half the time it looks for itself,
    /// for there may be a fence in the way.
    fn knows_of_hay(&self, a: usize) -> Option<usize> {
        let w = &self.animals;
        let asks = self.drafts && self.drives && w.owner[a] >= 0 && w.calm[a] >= TAME && w.food[a] < USUAL_STORES;
        if !asks || w.mode[a] != ROAMING || (self.tick / HAY_TRIES + a as i32) % 2 == 0 {
            return None;
        }
        let keeps = |&i: &usize| {
            let g = &self.agents;
            g.house[i] == w.owner[a] && g.energy[i] > 0.0 && g.home[i] >= 0
        };
        let t = (0..self.agents.len()).find(keeps).and_then(|i| self.hay_place(i))?;
        let (x, y) = self.map.grid.centre(t);
        (self.tiles.hay[t] > 1.0 && (x - w.x[a]).hypot(y - w.y[a]) <= FAR_PASTURE).then_some(t)
    }

    /// Tiles from where it belongs to which one that is kept goes out to graze. One that is used to people finds home from
    /// farther away, so nobody has to go with it.
    fn pasture_of(&self, a: usize) -> f64 {
        if self.drives && self.animals.calm[a] >= TAME { FAR_PASTURE } else { PASTURE }
    }

    /// Where one that is kept goes out to when there is hardly any grass left where it stands, or -1: the tile with most
    /// of it, and not far from where it belongs.
    fn pasture(&self, a: usize) -> i32 {
        let here = self.animal_tile(a);
        if self.tiles.grass[here] >= GRAZED_DOWN {
            return -1;
        }
        let (x, y) = self.map.grid.place(here);
        let (hx, hy) = (self.animals.range_x[a], self.animals.range_y[a]);
        let mut best = (GRAZED_DOWN, -1);
        for r in 1..=3 {
            for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
                let Some(t) = self.map.grid.tile(x + dx * r * r, y + dy * r * r) else { continue };
                let (u, v) = self.map.grid.centre(t);
                let worth = self.tiles.grass[t] - 0.02 * (r * r) as f64;
                if worth > best.0 && (u - hx).hypot(v - hy) <= self.pasture_of(a) && !self.swims(t) {
                    best = (worth, t as i32);
                }
            }
        }
        best.1
    }

    /// Goes where feed draws it, or back into its range. Says whether it did.
    pub(super) fn is_drawn(&mut self, a: usize) -> bool {
        if !self.set.has(HERDS) || !self.is_livestock(a) {
            return false;
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let (gx, gy, close) = match usize::try_from(self.animals.lure[a]) {
            Ok(t) => {
                let (gx, gy) = self.map.grid.centre(t);
                (gx, gy, 0.4)
            }
            _ => (
                self.animals.range_x[a],
                self.animals.range_y[a],
                if self.animals.owner[a] < 0 { RANGE } else { self.pasture_of(a) },
            ),
        };
        let (dx, dy) = (gx - x, gy - y);
        let far = dx.hypot(dy);
        if far <= close {
            return self.animals.lure[a] >= 0;
        }
        self.advance(a, dx / far * 2.0 * ROAM, dy / far * 2.0 * ROAM)
    }

    /// Animal a eats from the plant where it stands. Wild plants are tough, and the better one has
    /// been tended the more tender it is.
    fn browse(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let young = self.tiles.trees[t];
        if young > 0.0 && young < CLEARED && self.map.kind[t] != MARSH {
            self.set_trees(t, (young - NIBBLES * self.grown(a)).max(0.0));
        }
        let Ok(f) = usize::try_from(self.tiles.plant_at[t]) else { return };
        let bite = (BROWSING * self.plants.care[f] * self.grown(a)).min(self.leaves(f));
        if bite <= 0.0 || self.animals.food[a] >= ANIMAL_FULL {
            return;
        }
        self.plants.biomass[f] -= bite;
        self.animals.food[a] += bite * PLANT_ENERGY;
        self.animals.waste[a] += bite * self.nutrients_in(f);
        self.mark(t);
    }

    /// And from what lies there in the open.
    fn feed(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let feed = self.is_feed(self.tiles.pile_look[t], self.tiles.pile_toxin[t]);
        if !feed || self.tiles.home[t] >= 0 || self.animals.food[a] >= ANIMAL_FULL {
            return;
        }
        let bite = (FEEDING * self.grown(a)).min(self.tiles.pile[t]);
        self.ledger[12] += bite * self.tiles.pile_dry[t];
        self.shrink_pile(t, bite);
        self.animals.food[a] += bite * PLANT_ENERGY * FEED_WORTH;
        // A heap doesn't tell a crop from wild food, so nothing gives back more than a crop took.
        self.animals.waste[a] += bite * HARVEST_NUTRIENT / CROP_FOOD;
        if self.nearest_person_to(a, USED_TO, false).is_some() {
            self.calm_by(a, FED_CALM);
        }
    }

    /// Does it belong to a family, and is not being driven by others?
    fn lives_with_people(&self, a: usize) -> bool {
        self.drives && self.animals.owner[a] >= 0 && self.animals.pressed[a] < 0
    }

    /// Tiles at which people make it run: none for one that is used to them.
    pub(super) fn shies_at(&self, a: usize) -> f64 {
        if self.drafts && self.lives_with_people(a) && self.animals.taught[a] >= BROKEN_IN {
            return 0.0;
        }
        let used = if self.lives_with_people(a) { SHIES_LESS } else { 1.0 };
        used * NOTICE[self.animals.kind[a] as usize] * self.animals.sight[a] * (1.0 - self.animals.calm[a].max(0.0))
    }

    /// Meat on it next to a usual one of its age.
    pub fn fatness(&self, a: usize) -> f64 {
        if !self.set.has(HERDS) || !self.is_livestock(a) {
            return 1.0;
        }
        LEAN + (1.0 - LEAN) * self.animals.food[a] / USUAL_STORES
    }

    /// Does animal a have milk, and stand still for it?
    pub fn gives_milk(&self, a: usize) -> bool {
        let w = &self.animals;
        w.kind[a] == GRAZER && w.milk[a] > 0 && w.calm[a] >= TAME && w.food[a] > MILK_FLOOR
    }

    /// How fast grass grows on t in the warmth of these days.
    pub(super) fn grass_rate(&self, t: usize) -> f64 {
        if self.set.has(HERDS) {
            GRASS_SUMMER * self.growing_warmth(t)
        } else {
            GRASS_RATE
        }
    }

    /// How many times faster than plants the food on t rots.
    pub(super) fn spoils(&self, t: usize) -> f64 {
        let meat = self.set.has(HERDS) && self.tiles.pile_look[t] >= MEAT as i8;
        1.0 + if meat { SPOILS * self.growing_warmth(t) } else { 0.0 }
    }
}
