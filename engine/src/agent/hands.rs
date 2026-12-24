//! TODO

use crate::settings::*;
use crate::simulation::World;
use crate::world::animals::{CHASING, RESTING_};
use crate::world::terrain::sides;

/// What EAT would eat: where it is, its look, biomass and quality.
#[derive(Clone, Copy, PartialEq)]
pub enum Where {
    Plant,
    Pile,
    Hands,
}

impl World {
    #[inline]
    pub fn nature_of(&self, look: u8) -> usize {
        if look == MEAT { MEAT as usize } else { self.facts.nature[look as usize] as usize }
    }

    /// The part of plant f that can be eaten.
    #[inline]
    pub fn leaves(&self, f: usize) -> f64 {
        let v = self.plants.biomass[f] - ROOTS;
        if v > WITHERED { v } else { 0.0 }
    }

    #[inline]
    pub fn within_reach(&self, i: usize, t: usize) -> Option<(Where, u8, f64, f64)> {
        let f = self.tiles.plant_at[t];
        if f >= 0 && self.leaves(f as usize) > 0.0 {
            return Some((Where::Plant, self.plants.look[f as usize], self.leaves(f as usize), 0.0));
        }
        if self.tiles.pile_look[t] >= 0 {
            return Some((Where::Pile, self.tiles.pile_look[t] as u8, self.tiles.pile[t], self.tiles.pile_quality[t]));
        }
        (self.agents.held[i] > 0.0).then(|| (Where::Hands, self.agents.held_look[i] as u8, self.agents.held[i], self.agents.held_quality[i]))
    }

    fn remove(&mut self, i: usize, t: usize, from: Where, amount: f64) {
        match from {
            Where::Plant => {
                self.plants.biomass[self.tiles.plant_at[t] as usize] -= amount;
                self.mark(t);
            }
            Where::Pile => {
                self.tiles.pile[t] -= amount;
                if self.tiles.pile[t] < WITHERED {
                    self.clear_pile(t);
                }
            }
            Where::Hands => self.use_held(i, amount),
        }
    }

    fn use_held(&mut self, i: usize, amount: f64) {
        self.agents.held[i] -= amount;
        if self.agents.held[i] < WITHERED {
            self.agents.held[i] = 0.0;
        }
    }

    fn swallow(&mut self, i: usize, look: u8, bite: f64, quality: f64) {
        let (n, d) = (self.nature_of(look), self.agents.genes[i][DIET]);
        let [mut energy, mut poison, bitter, cure, water] = NATURES[n];
        energy = energy * (1.0 + BETTER * quality) * World::digests(d, n as u8);
        poison = poison * (1.0 - SAFER * quality);
        self.agents.gut[i] += bite;
        self.agents.broth[i] += bite * PLANT_ENERGY * energy;
        self.agents.poison[i] += bite * poison * (1.0 - DETOX * d);
        self.agents.bitter[i] = bitter;
        self.agents.sweet[i] = if energy < 1.0 { energy } else { 1.0 };
        if water > 0.0 {
            let w = self.agents.water[i] + bite * water;
            self.agents.water[i] = if w < WATER_FULL { w } else { WATER_FULL };
        }
        if cure > 0.0 {
            let c = bite * cure;
            let v = self.agents.poison[i] - 2.0 * c;
            self.agents.poison[i] = if v > 0.0 { v } else { 0.0 };
            let v = self.agents.hurt[i] - 0.4 * c;
            self.agents.hurt[i] = if v > 0.0 { v } else { 0.0 };
            if self.agents.sick[i] > 1 {
                let left = self.agents.sick[i] - (500.0 * c) as i32;
                self.agents.sick[i] = if left > 1 { left } else { 1 };
            }
        }
    }

    pub fn eat(&mut self, i: usize, t: usize) {
        let Some((from, look, b, quality)) = self.within_reach(i, t) else { return };
        let room = GUT * self.agents.mass[i] - self.agents.gut[i];
        if room <= 0.0 {
            return;
        }
        let mut bite = SEARCH_RATE * b / (1.0 + SEARCH_RATE * HANDLING * b);
        if bite > room {
            bite = room;
        }
        self.remove(i, t, from, bite);
        self.swallow(i, look, bite, quality);
        self.meals.push((i as u32, look, bite as f32));
        self.agents.ate[i] = look as i8;
    }

    pub fn can_drink(&self, t: usize) -> bool {
        let mut ok = self.tiles.wet[t];
        sides(self.set.w, self.set.h, t, |n| ok |= self.tiles.wet[n]);
        ok
    }

    pub fn drink(&mut self, i: usize, t: usize) {
        if self.can_drink(t) {
            let w = self.agents.water[i] + DRINK;
            self.agents.water[i] = if w < WATER_FULL { w } else { WATER_FULL };
        }
    }

    pub fn take(&mut self, i: usize, t: usize) {
        let Some((from, look, b, quality)) = self.within_reach(i, t) else { return };
        let room = HANDS * self.agents.mass[i] - self.agents.held[i];
        if from == Where::Hands || room <= 0.0 || (self.agents.held[i] > 0.0 && self.agents.held_look[i] != look as i8) {
            return;
        }
        let mut amount = if b > 0.2 { 0.2 } else { b };
        if amount > room {
            amount = room;
        }
        self.remove(i, t, from, amount);
        self.agents.held_quality[i] = (self.agents.held[i] * self.agents.held_quality[i] + amount * quality) / (self.agents.held[i] + amount);
        self.agents.held[i] += amount;
        self.agents.held_look[i] = look as i8;
    }

    pub fn drop_held(&mut self, i: usize, t: usize) {
        if self.agents.held[i] > 0.0 {
            self.pile_up(t, self.agents.held_look[i] as u8, self.agents.held[i], self.agents.held_quality[i]);
            self.agents.held[i] = 0.0;
        }
    }

    fn nearest_forager(&self, i: usize) -> Option<usize> {
        let (mut best, mut found) = (REACH * REACH, None);
        for j in 0..self.agents.x.len() {
            if j != i && self.agents.energy[j] > 0.0 {
                let d2 = self.apart2(i, j);
                if d2 < best {
                    (best, found) = (d2, Some(j));
                }
            }
        }
        found
    }

    fn nearest_animal(&self, i: usize) -> Option<usize> {
        let (mut best, mut found) = (REACH * REACH, None);
        for a in 0..self.animals.x.len() {
            if self.animals.food[a] > 0.0 {
                let (ex, ey) = (self.animals.x[a] - self.agents.x[i], self.animals.y[a] - self.agents.y[i]);
                let d2 = ex * ex + ey * ey;
                if d2 < best {
                    (best, found) = (d2, Some(a));
                }
            }
        }
        found
    }

    pub fn give(&mut self, i: usize) {
        if !self.set.has(SOCIAL) || self.agents.held[i] <= 0.0 {
            return;
        }
        let Some(j) = self.nearest_forager(i) else { return };
        let room = GUT * self.agents.mass[j] - self.agents.gut[j];
        let mut amount = if self.agents.held[i] > 0.2 { 0.2 } else { self.agents.held[i] };
        if amount > room {
            amount = room;
        }
        if amount <= 0.0 {
            return;
        }
        self.swallow(j, self.agents.held_look[i] as u8, amount, self.agents.held_quality[i]);
        self.use_held(i, amount);
        self.agents.helped[j] = self.agents.uid[i];
        self.agents.gifts[i] += amount;
    }

    /// Returns the slot of a forager that this killed, and the energy spent.
    pub fn hit(&mut self, i: usize) -> (Option<usize>, f64) {
        let power = self.agents.mass[i] * (1.0 - 0.5 * self.agents.tired[i]);
        if let Some(a) = self.nearest_animal(i).filter(|_| self.set.has(ANIMALS)) {
            let kind = self.animals.kind[a] as usize;
            self.animals.hurt[a] += STRIKE * power;
            if self.animals.hurt[a] >= TOUGH[kind] {
                self.animals.food[a] = 0.0;
                if MEAT_ON[kind] > 0.0 {
                    self.pile_up(self.animal_tile(a), MEAT, MEAT_ON[kind], 0.0);
                }
            } else if kind == BOAR as usize {
                if self.animals.mode[a] != CHASING {
                    (self.animals.mode[a], self.animals.prey[a], self.animals.clock[a]) = (CHASING, i as i32, 40);
                }
            } else if self.animals.hurt[a] > 0.5 * TOUGH[kind] {
                (self.animals.mode[a], self.animals.clock[a]) = (RESTING_, 60);
            }
            return (None, STRIKE_COST);
        }
        let Some(j) = self.nearest_forager(i) else { return (None, 0.0) };
        self.drop_held(j, self.tile(j));
        self.agents.harmed[j] = self.agents.uid[i];
        self.agents.hurt[j] += BLOW * power;
        self.agents.hurt[i] += STRUCK_BACK * BLOW * self.agents.mass[j] * (1.0 - 0.5 * self.agents.tired[j]);
        ((self.agents.hurt[j] >= 1.0).then_some(j), STRIKE_COST)
    }
}
