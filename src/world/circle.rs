//! How boars and snakes live, and what all wild animals share where they hold each other in balance.

use super::animals::*;
use crate::constants::*;
use crate::simulation::World;

/// Tiles from people at which those that are let loose begin.
const AWAY: f64 = 10.0;

impl World {
    /// Cattle and boars: they fear people until they are used to them, and go where there is something to eat.
    #[inline]
    pub fn is_livestock(&self, a: usize) -> bool {
        matches!(self.animals.kind[a], GRAZER | BOAR)
    }

    /// What a mind takes animal a for: something that hunts it, or game.
    pub fn looks_like(&self, a: usize) -> usize {
        P_ANIMAL + self.is_livestock(a) as usize
    }

    /// Has it lived as long as its kind lives, give or take a fifth?
    pub(super) fn is_too_old(&self, a: usize) -> bool {
        let w = &self.animals;
        let share = 0.8 + 0.4 * ((w.uid[a] as u32).wrapping_mul(2_654_435_769) >> 16) as f64 / 65_536.0;
        self.circle.on && w.age[a] as f64 > share * self.circle.lives[w.kind[a] as usize]
    }

    /// What whoever kills this one gets out of it. A person is as good a meal as one of the cattle.
    pub(super) fn meal_on(&self, prey: i32) -> f64 {
        let Ok(b) = usize::try_from(-2 - prey) else { return KILL_MEAL };
        if !self.circle.on {
            return KILL_MEAL;
        }
        self.circle.feeds[self.animals.kind[b] as usize] * (SMALL_MEAL + (1.0 - SMALL_MEAL) * self.grown(b))
    }

    /// Digs for roots, eats snakes and what lies about, and runs from wolves and people.
    pub(super) fn live_as_boar(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let roots = self.tiles.roots[t];
        self.tiles.roots[t] -= self.circle.roots_eaten * roots;
        self.animals.food[a] += self.circle.rooting * roots * self.grown(a);
        self.live_near_people(a);
        self.animals.food[a] = self.animals.food[a].min(ANIMAL_FULL);
        if matches!(self.animals.mode[a], ROAMING | CHASING) {
            self.beware(a);
        }
        if self.animals.mode[a] == FLEEING {
            self.flee(a);
        } else {
            self.hunt(a);
        }
    }

    /// Eats mice where it lies, and strikes at cubs.
    pub(super) fn live_as_snake(&mut self, a: usize) {
        self.animals.hid[a] = self.animals.mode[a] != CHASING && !self.is_out(a);
        if !self.animals.hid[a] {
            self.bites_the_foot(a);
        }
        let t = self.animal_tile(a);
        let mice = self.tiles.mice[t];
        self.tiles.mice[t] -= self.circle.mice_eaten * mice;
        self.animals.food[a] = (self.animals.food[a] + self.circle.mousing * mice * self.grown(a)).min(ANIMAL_FULL);
        if self.animals.mode[a] == CHASING || self.rng.unit() < self.circle.strikes {
            self.hunt(a);
        }
    }

    /// How full of roots and of mice this ground can be.
    fn bears_wild(&self, t: usize) -> [f64; 2] {
        match self.map.kind[t] {
            FOREST | MARSH => [1.0, 0.7],
            GRASS if self.tiles.trees[t] >= THICKET => [1.0, 0.7],
            GRASS => [self.circle.open_roots, 1.0],
            _ => [0.0, 0.0],
        }
    }

    pub(super) fn begin_wild_food(&mut self, t: usize) {
        if self.circle.on {
            let [roots, mice] = self.bears_wild(t);
            (self.tiles.roots[t], self.tiles.mice[t]) = (0.5 * roots, 0.5 * mice);
        }
    }

    /// Roots and mice come back, faster in the warm half of the year.
    pub(super) fn grow_wild_food(&mut self, t: usize) {
        if !self.circle.on {
            return;
        }
        let most = self.bears_wild(t);
        let warm = self.growing_warmth(t) * self.every(SOIL_EVERY) as f64;
        let grown = |now: f64, most: f64, rate: f64| {
            if most <= 0.0 { 0.0 } else { (now.max(0.02 * most) + rate * warm * now.max(0.02 * most) * (1.0 - now / most)).min(most) }
        };
        self.tiles.roots[t] = grown(self.tiles.roots[t], most[0], self.circle.roots_grow);
        self.tiles.mice[t] = grown(self.tiles.mice[t], most[1], self.circle.mice_grow);
    }

    pub(super) fn hunts_at(&self, kind: usize) -> f64 {
        if self.circle.on { self.circle.hunts_at[kind] } else { HUNGRY }
    }

    /// Can b not be seen from so far (squared) by whoever would eat it?
    pub(super) fn is_hidden(&self, b: usize, far2: f64) -> bool {
        if !self.circle.on {
            return false;
        }
        let kind = self.animals.kind[b] as usize;
        if kind == SNAKE as usize && !self.is_out(b) {
            return true;
        }
        let covered = !self.is_livestock(b) || self.in_cover(self.animal_tile(b));
        covered && far2 > self.circle.shows[kind].powi(2)
    }

    /// Is snake b out of its hole? Each has hours of its own.
    fn is_out(&self, b: usize) -> bool {
        let hour = (self.tick / STAYS_OUT) as u32;
        let lot = (self.animals.uid[b] as u32 ^ hour.wrapping_mul(0x9E37_79B9)).wrapping_mul(2_654_435_769);
        ((lot ^ lot >> 15) & 0xFFFF) as f64 / 65_536.0 < self.circle.out
    }

    /// What animal a lives on, where it isn't what it hunts.
    fn lives_on(&self, kind: u8, t: usize) -> f64 {
        let [roots, mice] = self.bears_wild(t);
        match kind {
            GRAZER => self.has_grass(t) as u8 as f64,
            BOAR => roots,
            SNAKE => mice,
            _ => 1.0,
        }
    }

    /// Would the next steps lead a from ground that feeds its kind to worse, and does it turn back?
    pub(super) fn keeps_back(&mut self, a: usize, way: usize) -> bool {
        let kind = self.animals.kind[a];
        let keeps = self.circle.keeps_to[kind as usize];
        if keeps <= 0.0 {
            return false;
        }
        let (x, y) = (self.animals.x[a] + DX[way], self.animals.y[a] + DY[way]);
        let Some(t) = self.map.grid.tile(x.floor() as i32, y.floor() as i32) else { return false };
        let worse = self.lives_on(kind, t) < self.lives_on(kind, self.animal_tile(a));
        worse && self.rng.unit() < keeps * 0.2
    }

    /// Stores from which a bears young.
    pub(super) fn bears_at(&self, a: usize) -> f64 {
        if self.circle.on { self.circle.bears_at[self.animals.kind[a] as usize] } else { ANIMAL_BIRTH }
    }

    /// Is the last young one of a off her hands?
    pub(super) fn has_rested(&self, a: usize) -> bool {
        !self.circle.on || (self.tick - self.animals.bore[a]) as f64 >= self.circle.rears[self.animals.kind[a] as usize]
    }
}

impl World {
    /// Takes the circle in or out of a world that has only just begun, for trials that compare both on the same island.
    pub fn switch_circle(&mut self, on: bool) {
        self.circle.on = on;
        self.animals = crate::world::Animals::new(0);
        (0..self.map.kind.len()).for_each(|t| self.begin_wild_food(t));
        self.begin_animals();
        self.look_around();
    }

    /// How many of each kind live, and how many of all of them families keep.
    pub fn count_animals(&self) -> [usize; ANIMALS + 1] {
        let w = &self.animals;
        let mut all = [0; ANIMALS + 1];
        for a in (0..w.len()).filter(|&a| w.food[a] > 0.0) {
            all[w.kind[a] as usize] += 1;
            all[ANIMALS] += (w.owner[a] >= 0) as usize;
        }
        all
    }

    /// Whoever watches lets so many of a kind loose, a few in each place, where that kind finds food and nobody is
    /// near. Returns how many came.
    pub fn let_loose(&mut self, kind: u8, many: usize) -> usize {
        if kind as usize >= ANIMALS || !self.set.has(HUNTERS) || (!self.circle.on && kind > GRAZER)
        {
            return 0;
        }
        let empty = |w: &World, t: usize| {
            let (x, y) = w.map.grid.centre(t);
            let g = &w.agents;
            !(0..g.len())
                .any(|i| g.energy[i] > 0.0 && (g.x[i] - x).abs().max((g.y[i] - y).abs()) < AWAY)
        };
        let feeds = |&t: &usize| {
            self.map.kind[t] >= GRASS && self.map.kind[t] <= MARSH && self.lives_on(kind, t) >= 0.5
        };
        let good: Vec<usize> = self
            .map
            .land
            .iter()
            .map(|&t| t as usize)
            .filter(feeds)
            .filter(|&t| empty(self, t))
            .collect();
        if good.is_empty() {
            return 0;
        }
        for k in (0..many).step_by(LIVE_TOGETHER[kind as usize]) {
            let t = good[self.rng.below(good.len())];
            for _ in k..many.min(k + LIVE_TOGETHER[kind as usize]) {
                let age = GROWN_AT
                    + self.rng.below((self.circle.lives[kind as usize] / 2.0) as usize) as i32;
                self.add_animal(kind, self.map.grid.centre(t), age);
            }
        }
        many
    }

    /// Whoever watches takes all of a kind away, those that families keep as well.
    pub fn take_away(&mut self, kind: u8) -> usize {
        let all: Vec<usize> = (0..self.animals.len())
            .filter(|&a| self.animals.food[a] > 0.0 && self.animals.kind[a] == kind)
            .collect();
        for &a in &all {
            self.animals.food[a] = 0.0;
        }
        all.len()
    }
}
