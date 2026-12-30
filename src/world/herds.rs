//! Grazers beside people: how they come to bear them, what draws them, what they do to gardens, and
//! what they give. Nobody owns an animal, and nothing here asks who somebody is.

use super::animals::ROAMING;
use super::sunlight::{brightness, LIEUP, SUN};
use crate::constants::*;
use crate::simulation::World;
use crate::world::pits::knob;

/// Only for tests: 1 when animals know who keeps them.
static KEEPER: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| knob("KEEPER", 1.0) > 0.0);

impl World {
    /// Who keeps grazer a, if they are alive.
    fn keeper_of(&self, a: usize) -> Option<usize> {
        let k = usize::try_from(self.animals.keeper_row[a]).ok()?;
        let there = self.agents.uid[k] == self.animals.keeper[a] && self.agents.energy[k] > 0.0;
        there.then_some(k)
    }

    /// Does grazer a take i for its keeper, or for one of the household?
    fn is_keeper(&self, a: usize, i: usize) -> bool {
        self.keeper_of(a).is_some_and(|k| {
            let home = self.agents.home[k];
            k == i || home >= 0 && home == self.agents.home[i] || self.parent_of(k, i)
        })
    }

    /// How calm grazer a is with i.
    pub fn calm_with(&self, a: usize, i: usize) -> f64 {
        let strange = *KEEPER && !self.is_keeper(a, i);
        self.animals.calm[a] * if strange { WITH_STRANGERS } else { 1.0 }
    }

    /// Somebody of its keeper's household near grazer a, or else the nearest person.
    fn company_of(&self, a: usize) -> Option<(bool, usize)> {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let near = |i: usize| {
            let there = self.agents.energy[i] > 0.0 && !self.agents.carried[i];
            there && (self.agents.x[i] - x).hypot(self.agents.y[i] - y) < USED_TO
        };
        let mut known = None;
        self.crowd.each(x, y, USED_TO, |i| {
            if known.is_none() && near(i) && self.is_keeper(a, i) {
                known = Some((true, i));
            }
        });
        known.or_else(|| self.nearest_person_to(a, USED_TO, false).map(|(_, i)| (false, i)))
    }

    /// Someone near does it good. With its keeper it grows calmer, a stranger first has to win it over.
    fn warm_to(&mut self, a: usize, (known, i): (bool, usize), change: f64) {
        if !*KEEPER || known {
            self.calm_by(a, change);
        } else if self.keeper_of(a).is_none() || self.animals.calm[a] < TAKES_TO {
            (self.animals.keeper[a], self.animals.keeper_row[a]) = (self.agents.uid[i], i as i32);
            self.calm_by(a, change);
        }
    }

    /// What a grazer does besides grazing.
    pub(super) fn live_near_people(&mut self, a: usize) {
        if !self.set.has(HERDS) {
            return;
        }
        let w = &mut self.animals;
        w.milk[a] = (w.milk[a] - 1).max(0);
        w.food[a] = w.food[a].min(ANIMAL_FULL);
        w.range_x[a] += (w.x[a] - w.range_x[a]) / RANGE_DRIFT;
        w.range_y[a] += (w.y[a] - w.range_y[a]) / RANGE_DRIFT;
        self.follow_keeper(a);
        if (self.tick + a as i32) % self.every(LOOKS_EVERY) == 0 {
            self.get_used_to_people(a);
            self.animals.lure[a] = self.what_draws(a);
        }
        self.browse(a);
        self.feed(a);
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
        if self.animals.mode[a] != ROAMING {
            return;
        }
        let ticks = self.every(LOOKS_EVERY) as f64;
        let young = if self.animals.age[a] < GROWN_AT { YOUNG_LEARN } else { 1.0 };
        match self.company_of(a) {
            Some(who) => self.warm_to(a, who, SOOTHED * young * ticks),
            None => self.calm_by(a, -FORGETS * ticks),
        }
    }

    /// A tame one keeps close to whoever keeps it.
    fn follow_keeper(&mut self, a: usize) {
        if !*KEEPER || self.animals.calm[a] < TAME {
            return;
        }
        let Some(k) = self.keeper_of(a) else { return };
        let w = &mut self.animals;
        let (dx, dy) = (self.agents.x[k] - w.range_x[a], self.agents.y[k] - w.range_y[a]);
        if dx.hypot(dy) < KEEPER_NEAR {
            w.range_x[a] += dx / KEEPER_DRIFT;
            w.range_y[a] += dy / KEEPER_DRIFT;
        }
    }

    fn calm_by(&mut self, a: usize, change: f64) {
        self.animals.calm[a] = (self.animals.calm[a] + change).clamp(0.0, 1.0);
    }

    /// Animal a was struck, and those around it saw that.
    pub fn alarm(&mut self, a: usize) {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let World { game_near, animals, .. } = self;
        game_near.each(x, y, ALARM_REACH, |b| {
            if (animals.x[b] - x).hypot(animals.y[b] - y) < ALARM_REACH {
                animals.calm[b] *= if a == b { 0.0 } else { ALARMED };
            }
        });
    }

    fn is_feed(&self, look: i8, toxin: f64) -> bool {
        (0..MEAT as i8).contains(&look) && toxin < REFUSES
    }

    /// Where the hour draws a grazer: to the shade in the heat, and to water when the sun is low, as
    /// far as there is any near by [real: grazers feed at dawn and dusk and lie up in the heat].
    fn hour_draws(&self, a: usize) -> Option<usize> {
        if !*LIEUP || self.animals.mode[a] != ROAMING {
            return None;
        }
        let here = self.animal_tile(a);
        let hot = self.air(here, self.light()) + *SUN * brightness(self.tick) > HOT_FOR_GRAZERS;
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
            (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy))).filter(move |&(dx, dy)| edge(dx, dy))
        };
        (0..=HOUR_REACH).find_map(|r| {
            ring(r).filter_map(|(dx, dy)| self.map.grid.tile(x + dx, y + dy)).find(|&t| like(t))
        })
    }

    /// The tile that a hungry grazer is drawn to: the nearest with a garden plant, or
    /// with feed on the ground or in somebody's hands, or -1.
    fn what_draws(&self, a: usize) -> i32 {
        if let Some(t) = self.hour_draws(a) {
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
        for ty in gy - reach..=gy + reach {
            for tx in gx - reach..=gx + reach {
                let Some(t) = self.map.grid.tile(tx, ty) else { continue };
                let garden = usize::try_from(self.tiles.plant_at[t])
                    .is_ok_and(|f| self.plants.care[f] * self.leaves(f) > TENDER);
                let feed = self.is_feed(self.tiles.pile_look[t], self.tiles.pile_toxin[t]);
                if garden || feed && self.tiles.home[t] < 0 {
                    see(tx as f64 + 0.5, ty as f64 + 0.5, t);
                }
            }
        }
        self.crowd.each(x, y, SMELLS, |i| {
            if self.is_feed(self.agents.held_look[i], self.agents.held_toxin[i]) {
                see(self.agents.x[i], self.agents.y[i], self.tile(i));
            }
        });
        best.1
    }

    /// Goes where feed draws it, or back into its range. Says whether it did.
    pub(super) fn is_drawn(&mut self, a: usize) -> bool {
        if !self.set.has(HERDS) || self.animals.kind[a] != GRAZER {
            return false;
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let (gx, gy, close) = match usize::try_from(self.animals.lure[a]) {
            Ok(t) => {
                let (gx, gy) = self.map.grid.centre(t);
                (gx, gy, 0.4)
            }
            _ => (self.animals.range_x[a], self.animals.range_y[a], RANGE),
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
        self.shrink_pile(t, bite);
        self.animals.food[a] += bite * PLANT_ENERGY * FEED_WORTH;
        // A heap doesn't tell a crop from wild food, so nothing gives back more than a crop took.
        self.animals.waste[a] += bite * HARVEST_NUTRIENT / CROP_FOOD;
        match self.company_of(a) {
            // Feed wins an animal over from whoever kept it so far.
            Some((false, _)) if *KEEPER && self.animals.calm[a] >= TAKES_TO => {
                self.calm_by(a, -FED_CALM)
            }
            Some(who) => self.warm_to(a, who, FED_CALM),
            None => {}
        }
    }

    /// The nearest person that makes grazer a run: nobody it is used to.
    pub(super) fn shies_from(&self, a: usize) -> Option<(f64, usize)> {
        let reach = NOTICE[GRAZER as usize] * self.animals.sight[a];
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let mut found: Option<(f64, usize)> = None;
        self.crowd.each(x, y, reach, |i| {
            let d2 = (self.agents.x[i] - x).powi(2) + (self.agents.y[i] - y).powi(2);
            let there = self.agents.energy[i] > 0.0 && !self.agents.carried[i];
            if there && d2 < reach * reach && found.is_none_or(|best| (d2, i) < best) {
                let bears = reach * (1.0 - self.calm_with(a, i));
                if d2 < bears * bears {
                    found = Some((d2, i));
                }
            }
        });
        found
    }

    /// Meat on it next to a usual one of its age.
    pub fn fatness(&self, a: usize) -> f64 {
        if !self.set.has(HERDS) || self.animals.kind[a] != GRAZER {
            return 1.0;
        }
        LEAN + (1.0 - LEAN) * self.animals.food[a] / USUAL_STORES
    }

    /// Does animal a have milk, and stand still for i?
    pub fn gives_milk(&self, a: usize, i: usize) -> bool {
        let w = &self.animals;
        w.kind[a] == GRAZER && w.milk[a] > 0 && self.calm_with(a, i) >= TAME && w.food[a] > MILK_FLOOR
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
        let meat = self.set.has(HERDS) && self.tiles.pile_look[t] == MEAT as i8;
        1.0 + if meat { SPOILS * self.growing_warmth(t) } else { 0.0 }
    }
}
