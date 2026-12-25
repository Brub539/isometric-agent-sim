//! Hunters and grazers. They live, breed and starve by what they eat, and evolve.

use crate::constants::*;
use crate::simulation::World;

pub const ROAMING: u8 = 0;
pub const CHASING: u8 = 1;
pub const TIRED: u8 = 2;
pub const FLEEING: u8 = 3;

impl World {
    #[inline]
    pub fn in_cover(&self, t: usize) -> bool {
        self.map.kind[t] == FOREST || self.map.kind[t] == MARSH
    }

    #[inline]
    pub fn animal_tile(&self, a: usize) -> usize {
        self.animals.y[a] as usize * self.set.w + self.animals.x[a] as usize
    }

    /// One animal to begin with for every so many tiles of land.
    pub fn begin_animals(&mut self) {
        if self.set.has(HUNTERS) {
            for a in 0..self.map.land.len() / TILES_EACH {
                self.arrive(HERD[a % HERD.len()]);
            }
        }
    }

    fn arrive(&mut self, kind: u8) -> usize {
        let t = self.random_land();
        let a = self.blank_animal();
        (self.animals.x[a], self.animals.y[a]) = self.map.grid.centre(t);
        self.animals.kind[a] = kind;
        self.animals.food[a] = 0.6 * ANIMAL_BIRTH;
        self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        a
    }

    /// The row of a dead one, or a new row.
    fn blank_animal(&mut self) -> usize {
        match self.animals.food.iter().position(|&food| food <= 0.0) {
            Some(a) => {
                self.animals.clear(a);
                a
            }
            None => self.animals.push(),
        }
    }

    /// One step, or a slide along what is in the way. Says whether it moved.
    pub fn advance(&mut self, a: usize, dx: f64, dy: f64) -> bool {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        for (nx, ny) in [(x + dx, y + dy), (x + dx, y), (x, y + dy)] {
            let inside = nx >= 0.0 && ny >= 0.0 && nx < self.set.w as f64 && ny < self.set.h as f64;
            if !inside || (nx == x && ny == y) {
                continue;
            }
            let t = ny as usize * self.set.w + nx as usize;
            let dry = self.map.kind[t] != SEA && !self.tiles.wet[t];
            if dry && self.map.passable(x as i32, y as i32, nx as i32, ny as i32) {
                (self.animals.x[a], self.animals.y[a]) = (nx, ny);
                return true;
            }
        }
        false
    }

    fn roam(&mut self, a: usize) {
        let d = self.animals.heading[a] as usize;
        let ahead = self
            .map
            .grid
            .tile(self.animals.x[a] as i32 + STEP_X[d], self.animals.y[a] as i32 + STEP_Y[d]);
        let leaves_cover = self.animals.kind[a] == STALKER
            && self.in_cover(self.animal_tile(a))
            && ahead.is_some_and(|t| !self.in_cover(t));
        let turn = leaves_cover || self.rng.unit() < 0.03;
        if turn || !self.advance(a, DX[d] * ROAM, DY[d] * ROAM) {
            self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        }
    }

    pub fn move_animals(&mut self) {
        if !self.set.has(HUNTERS) {
            return;
        }
        let lit = self.light();
        for a in 0..self.animals.len() {
            if self.animals.food[a] > 0.0 {
                self.live_wild(a, lit);
            }
        }
        if self.rng.unit() < RETURN_ODDS {
            let kind = self.rng.below(3) as u8;
            let alive = |a: usize| self.animals.kind[a] == kind && self.animals.food[a] > 0.0;
            if !(0..self.animals.len()).any(alive) {
                self.arrive(kind);
                self.arrive(kind);
            }
        }
    }

    fn live_wild(&mut self, a: usize, lit: f64) {
        self.animals.clock[a] = (self.animals.clock[a] - 1).max(0);
        self.animals.pause[a] = (self.animals.pause[a] - 1).max(0);
        self.animals.hurt[a] = (self.animals.hurt[a] - 0.003).max(0.0);
        if self.animals.mode[a] == TIRED && self.animals.clock[a] == 0 {
            self.animals.mode[a] = ROAMING;
        }
        let (speed, sight) = (self.animals.speed[a], self.animals.sight[a]);
        let kind = self.animals.kind[a];
        let build = 0.4 + 0.4 * speed * speed + 0.2 * sight;
        self.animals.food[a] -= ANIMAL_COST[kind as usize] * build;
        if kind == GRAZER {
            self.graze(a);
        } else {
            let night = lit < 0.25;
            let hidden = self.in_cover(self.animal_tile(a));
            let awake = if kind == STALKER { hidden || night } else { !night };
            if awake || self.animals.mode[a] == CHASING {
                self.hunt(a);
            }
        }
        if self.animals.mode[a] == ROAMING {
            self.roam(a);
        }
        if self.animals.food[a] <= 0.0 {
            self.animals.food[a] = 0.0;
        } else if self.animals.food[a] > ANIMAL_BIRTH {
            self.split(a);
        }
    }

    fn graze(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let grass = self.tiles.grass[t];
        self.tiles.grass[t] = grass - GRASS_EATEN * grass;
        self.animals.food[a] += GRAZING * grass;
        if self.animals.mode[a] == ROAMING {
            self.beware(a);
        }
        if self.animals.mode[a] == FLEEING {
            self.flee(a);
        }
    }

    /// Gives half of what it has to a young one that is much like it.
    fn split(&mut self, a: usize) {
        let half = 0.5 * self.animals.food[a];
        let b = self.blank_animal();
        self.animals.food[a] = half;
        self.animals.food[b] = half;
        self.animals.kind[b] = self.animals.kind[a];
        (self.animals.x[b], self.animals.y[b]) = (self.animals.x[a], self.animals.y[a]);
        self.animals.heading[b] = 1 + self.rng.below(8) as u8;
        let change = if self.set.has(ARMS_RACE) { ANIMAL_MUTATION } else { 0.0 };
        let (low, high) = TRAIT_RANGE;
        let speed = self.animals.speed[a] + change * self.rng.normal();
        let sight = self.animals.sight[a] + change * self.rng.normal();
        self.animals.speed[b] = speed.clamp(low, high);
        self.animals.sight[b] = sight.clamp(low, high);
    }
}
