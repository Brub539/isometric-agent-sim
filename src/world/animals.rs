//! Hunters and grazers. They live, breed and starve by what they eat, and evolve.

use crate::constants::*;
use crate::simulation::World;
use crate::world::passage::Who;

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

    /// The first animals: herds of grazers and pairs of hunters, on grass. No others ever
    /// come, so a kind that dies out is gone.
    pub fn begin_animals(&mut self) {
        if !self.set.has(HUNTERS) {
            return;
        }
        for k in 0..self.map.land.len() / TILES_EACH {
            let kind = HERD[k % HERD.len()];
            let fits = |t: &u32| self.map.kind[*t as usize] == GRASS;
            let mut tiles: Vec<u32> = self.map.land.iter().copied().filter(fits).collect();
            if tiles.is_empty() {
                tiles.clone_from(&self.map.land);
            }
            let t = tiles[self.rng.below(tiles.len())] as usize;
            for _ in 0..TOGETHER[kind as usize] {
                let age = GROWN_AT + self.rng.below(GROWN_AT as usize) as i32;
                self.add_animal(kind, self.map.grid.centre(t), age);
            }
        }
    }

    fn add_animal(&mut self, kind: u8, (x, y): (f64, f64), age: i32) -> usize {
        let a = self.blank_animal();
        (self.animals.x[a], self.animals.y[a]) = (x, y);
        (self.animals.kind[a], self.animals.age[a]) = (kind, age);
        self.animals.uid[a] = self.next_uid;
        self.next_uid += 1;
        self.animals.food[a] = 0.6 * ANIMAL_BIRTH;
        self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        (self.animals.range_x[a], self.animals.range_y[a]) = (x, y);
        a
    }

    /// Size next to a grown one: born at a quarter of it.
    pub fn grown(&self, a: usize) -> f64 {
        0.25 + 0.75 * (self.animals.age[a] as f64 / GROWN_AT as f64).min(1.0)
    }

    /// Where a young one goes when it has strayed: to its mother.
    fn to_mother(&self, a: usize) -> Option<(f64, f64)> {
        let m = usize::try_from(self.animals.mother_row[a]).ok()?;
        let hers = self.animals.uid[m] == self.animals.mother[a] && self.animals.food[m] > 0.0;
        let gap = (self.animals.x[m] - self.animals.x[a], self.animals.y[m] - self.animals.y[a]);
        let strays = gap.0.abs().max(gap.1.abs()) > BESIDE;
        (self.animals.age[a] < GROWN_AT && hers && strays).then_some(gap)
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
            let dry = !self.swims(t) && self.tiles.blaze[t] <= 0.0;
            if dry && self.passes(self.animal_tile(a), t, Who::Animal(a)) {
                (self.animals.x[a], self.animals.y[a]) = (nx, ny);
                return true;
            }
        }
        false
    }

    /// The same, but along whatever is in the way until it ends: one keeps to its left, another to its right.
    pub fn go_round(&mut self, a: usize, dx: f64, dy: f64) -> bool {
        let side = if self.animals.uid[a] % 2 == 0 { 1.0 } else { -1.0 };
        (0..4).any(|k| {
            let (sin, cos) = (side * std::f64::consts::FRAC_PI_4 * k as f64).sin_cos();
            self.advance(a, dx * cos - dy * sin, dx * sin + dy * cos)
        })
    }

    fn roam(&mut self, a: usize) {
        if self.is_drawn(a) {
            return;
        }
        if let Some((dx, dy)) = self.to_mother(a) {
            let far = (dx * dx + dy * dy).sqrt();
            self.go_round(a, dx / far * 2.0 * ROAM, dy / far * 2.0 * ROAM);
            return;
        }
        let d = self.animals.heading[a] as usize;
        let turn = self.rng.unit() < 0.03;
        if turn || !self.advance(a, DX[d] * ROAM, DY[d] * ROAM) {
            self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        }
    }

    pub fn move_animals(&mut self) {
        if !self.set.has(HUNTERS) {
            return;
        }
        let lit = self.light();
        self.hunters.clear();
        let rows = 0..self.animals.len() as u32;
        self.hunters.extend(rows.filter(|&a| self.animals.kind[a as usize] != GRAZER));
        for a in 0..self.animals.len() {
            if self.animals.food[a] > 0.0 {
                self.live_wild(a, lit);
            }
        }
    }

    fn live_wild(&mut self, a: usize, lit: f64) {
        self.animals.age[a] += 1;
        self.animals.clock[a] = (self.animals.clock[a] - 1).max(0);
        self.animals.pause[a] = (self.animals.pause[a] - 1).max(0);
        self.animals.hurt[a] = (self.animals.hurt[a] - 0.003).max(0.0);
        if self.animals.mode[a] == TIRED && self.animals.clock[a] == 0 {
            self.animals.mode[a] = ROAMING;
        }
        let (speed, sight) = (self.animals.speed[a], self.animals.sight[a]);
        let kind = self.animals.kind[a];
        let build = 0.4 + 0.4 * speed * speed + 0.2 * sight;
        let lies_up = kind != GRAZER && !self.hunts_now(lit) && self.animals.mode[a] == ROAMING;
        let effort = if lies_up { LYING_UP } else { 1.0 };
        self.animals.food[a] -= effort * ANIMAL_COST[kind as usize] * build * self.grown(a);
        if kind == GRAZER {
            self.graze(a);
        } else if self.animals.mode[a] == FLEEING {
            self.flee(a);
        } else if self.animals.hurt[a] > WARY {
            self.shy_away(a);
        } else if self.hunts_now(lit) || self.animals.mode[a] == CHASING {
            self.hunt(a);
        }
        if self.animals.mode[a] == ROAMING {
            self.roam(a);
        }
        if self.animals.food[a] <= 0.0 {
            self.animals.food[a] = 0.0;
        } else if self.animals.food[a] > ANIMAL_BIRTH && self.may_breed(a) {
            self.give_birth(a);
        }
    }

    /// Hunters are out from dusk to dawn, when people sleep [real: lions, leopards and wolves].
    fn hunts_now(&self, lit: f64) -> bool {
        lit < HUNTS_BELOW
    }

    fn graze(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let grass = self.tiles.grass[t];
        self.tiles.grass[t] = grass - GRASS_EATEN * grass;
        self.animals.food[a] += GRAZING * grass * self.grown(a);
        self.swallow_grass(a, t, GRAZING * grass * self.grown(a));
        self.live_near_people(a);
        if self.animals.mode[a] == ROAMING {
            self.beware(a);
        }
        if self.animals.mode[a] == FLEEING {
            self.flee(a);
        }
    }

    fn may_breed(&self, a: usize) -> bool {
        let w = &self.animals;
        let rival = |b: &usize| {
            let (dx, dy) = (w.x[*b] - w.x[a], w.y[*b] - w.y[a]);
            let near = dx * dx + dy * dy < TERRITORY * TERRITORY;
            *b != a && near && w.kind[*b] == HUNTER && w.food[*b] > 0.0
        };
        let grown = w.age[a] >= GROWN_AT;
        grown && (w.kind[a] == GRAZER || (0..w.len()).filter(rival).count() < PACK)
    }

    /// A small one that is much like its mother, who feeds it up with a third of what she has.
    fn give_birth(&mut self, a: usize) {
        let here = (self.animals.x[a], self.animals.y[a]);
        let b = self.add_animal(self.animals.kind[a], here, 0);
        if self.animals.kind[b] != GRAZER && !self.hunters.contains(&(b as u32)) {
            self.hunters.push(b as u32);
            self.hunters.sort_unstable();
        }
        self.animals.food[b] = self.animals.food[a] / 3.0;
        self.animals.food[a] -= self.animals.food[b];
        (self.animals.mother[b], self.animals.mother_row[b]) = (self.animals.uid[a], a as i32);
        self.animals.milk[a] = IN_MILK;
        self.animals.calm[b] = BORN_CALM * self.animals.calm[a];
        let change = if self.set.has(ARMS_RACE) { ANIMAL_MUTATION } else { 0.0 };
        let (low, high) = TRAIT_RANGE;
        let speed = self.animals.speed[a] + change * self.rng.normal();
        let sight = self.animals.sight[a] + change * self.rng.normal();
        self.animals.speed[b] = speed.clamp(low, high);
        self.animals.sight[b] = sight.clamp(low, high);
    }
}
