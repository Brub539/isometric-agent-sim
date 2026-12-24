//! TODO

use super::terrain::passable;
use crate::settings::*;
use crate::simulation::World;

pub const ROAMING: u8 = 0;
pub const CHASING: u8 = 1;
pub const RESTING_: u8 = 2;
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

    fn appear(&mut self, a: usize, x: f64, y: f64, food: f64) {
        (self.animals.x[a], self.animals.y[a], self.animals.food[a]) = (x, y, food);
        (self.animals.mode[a], self.animals.clock[a], self.animals.cry[a], self.animals.pause[a]) = (ROAMING, 0, false, 0);
        self.animals.hurt[a] = 0.0;
        self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        self.animals.prey[a] = -1;
    }

    fn appear_somewhere(&mut self, a: usize) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.appear(a, (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, 80.0);
    }

    pub fn populate(&mut self) {
        for a in 0..self.animals.x.len() {
            self.animals.kind[a] = HERD[a % HERD.len()];
            if a % 6 != 5 {
                self.appear_somewhere(a);
            }
        }
    }

    fn advance(&mut self, a: usize, dx: f64, dy: f64, v: f64) -> bool {
        let (w, h) = (self.set.w, self.set.h);
        for (fx, fy) in [(1.0, 1.0), (1.0, 0.0), (0.0, 1.0)] {
            let (nx, ny) = (self.animals.x[a] + dx * v * fx, self.animals.y[a] + dy * v * fy);
            if nx < 0.0 || ny < 0.0 || nx >= w as f64 || ny >= h as f64 || (nx == self.animals.x[a] && ny == self.animals.y[a]) {
                continue;
            }
            let t = ny as usize * w + nx as usize;
            if self.map.kind[t] == SEA || self.tiles.wet[t] {
                continue;
            }
            if passable(w, h, &self.map.level, self.animals.x[a] as i32, self.animals.y[a] as i32, nx as i32, ny as i32) {
                (self.animals.x[a], self.animals.y[a]) = (nx, ny);
                return true;
            }
        }
        false
    }

    fn roam(&mut self, a: usize, kind: u8) {
        let d = self.animals.heading[a] as usize;
        let (x, y) = (self.animals.x[a] as i32 + STEP_X[d], self.animals.y[a] as i32 + STEP_Y[d]);
        let mut turn = self.rng.unit() < 0.03;
        if kind == STALKER && x >= 0 && x < self.set.w as i32 && y >= 0 && y < self.set.h as i32 {
            let there = y as usize * self.set.w + x as usize;
            if self.in_cover(self.animal_tile(a)) && !self.in_cover(there) {
                turn = true;
            }
        }
        if turn || !self.advance(a, DX[d], DY[d], ROAM) {
            self.animals.heading[a] = 1 + self.rng.below(8) as u8;
        }
    }

    pub fn friends_around(&self, i: usize) -> usize {
        let mut n = 0;
        self.crowd.each(self.agents.x[i], self.agents.y[i], HUDDLE_REACH, |j| {
            if self.agents.energy[j] > 0.0 && self.apart2(i, j) <= HUDDLE_REACH * HUDDLE_REACH {
                n += 1;
            }
        });
        n
    }

    fn safe(&self, i: usize) -> bool {
        (self.hearths > 0 && self.fire_near(self.agents.x[i], self.agents.y[i])) || self.tiles.shelter[self.tile(i)] > 0.6
    }

    /// A forager slot, -2 - animal slot, or -1.
    fn nearest_target(&self, a: usize, reach: f64, hunting: bool) -> i32 {
        let (mut best, mut found) = (reach * reach, -1i32);
        self.crowd.each(self.animals.x[a], self.animals.y[a], reach, |i| {
            if self.agents.energy[i] > 0.0 && !self.agents.carried[i] {
                let (ex, ey) = (self.agents.x[i] - self.animals.x[a], self.agents.y[i] - self.animals.y[a]);
                let d2 = ex * ex + ey * ey;
                let closer = d2 < best || (d2 == best && found >= 0 && (i as i32) < found);
                if closer && !(hunting && (self.friends_around(i) >= MOBBING || self.safe(i))) {
                    (best, found) = (d2, i as i32);
                }
            }
        });
        for b in 0..self.animals.x.len() {
            let fits = if hunting { self.animals.kind[b] == GRAZER } else { self.animals.kind[b] <= CHASER };
            if self.animals.food[b] > 0.0 && fits {
                let (ex, ey) = (self.animals.x[b] - self.animals.x[a], self.animals.y[b] - self.animals.y[a]);
                let d2 = ex * ex + ey * ey;
                if d2 < best {
                    (best, found) = (d2, -2 - b as i32);
                }
            }
        }
        found
    }

    fn position(&self, who: i32) -> Option<(f64, f64)> {
        if who >= 0 {
            let i = who as usize;
            return (self.agents.energy[i] > 0.0).then_some((self.agents.x[i], self.agents.y[i]));
        }
        let b = (-2 - who) as usize;
        (self.animals.food[b] > 0.0).then_some((self.animals.x[b], self.animals.y[b]))
    }

    fn run(&mut self, a: usize, (x, y): (f64, f64), away: bool, mut v: f64) -> f64 {
        let (ex, ey) = (x - self.animals.x[a], y - self.animals.y[a]);
        let d2 = ex * ex + ey * ey;
        if d2 > 0.0 {
            let length = d2.sqrt();
            if v > length && !away {
                v = length;
            }
            let k = if away { -1.0 } else { 1.0 };
            if !self.advance(a, k * ex / length, k * ey / length, v) && away {
                let d = 1 + self.rng.below(8);
                self.advance(a, DX[d], DY[d], v);
            }
        }
        d2
    }

    fn hunt(&mut self, a: usize, kind: u8, lit: f64) {
        self.animals.food[a] -= ANIMAL_COST;
        if self.animals.food[a] <= 0.0 {
            self.animals.food[a] = 0.0;
            return;
        }
        let awake = if kind == STALKER { self.in_cover(self.animal_tile(a)) || lit < 0.25 } else { lit > 0.15 };
        if self.animals.mode[a] == ROAMING {
            if awake && self.animals.food[a] < ANIMAL_BIRTH {
                let who = self.nearest_target(a, NOTICE[kind as usize], true);
                if who != -1 {
                    (self.animals.mode[a], self.animals.prey[a], self.animals.clock[a]) = (CHASING, who, STAMINA[kind as usize]);
                }
            }
            if self.animals.mode[a] == ROAMING && awake {
                self.roam(a, kind);
            }
        }
        if self.animals.mode[a] == CHASING {
            self.chase(a, kind);
        }
    }

    fn chase(&mut self, a: usize, kind: u8) {
        let place = self.position(self.animals.prey[a]);
        let Some(place) = place.filter(|_| self.animals.clock[a] != 0) else {
            (self.animals.mode[a], self.animals.clock[a]) = (RESTING_, RECOVER[kind as usize]);
            return;
        };
        let d2 = self.run(a, place, false, RUN[kind as usize]);
        if d2 > 0.64 || self.animals.pause[a] > 0 {
            return;
        }
        self.animals.pause[a] = 5;
        let who = self.animals.prey[a];
        if who >= 0 {
            let i = who as usize;
            self.agents.hurt[i] += BITE[kind as usize] / (0.4 + 0.6 * self.agents.mass[i]);
            if self.agents.hurt[i] < 1.0 {
                return;
            }
            self.die(i, KILLED);
        } else {
            let b = (-2 - who) as usize;
            self.animals.hurt[b] += BITE[kind as usize];
            if self.animals.hurt[b] < 0.8 {
                return;
            }
            self.animals.food[b] = 0.0;
        }
        if kind != BOAR {
            let full = self.animals.food[a] + KILL_MEAL;
            self.animals.food[a] = if full < ANIMAL_FULL { full } else { ANIMAL_FULL };
        }
        (self.animals.mode[a], self.animals.clock[a]) = (RESTING_, KILL_SLEEP);
    }

    fn graze(&mut self, a: usize, kind: u8) {
        let here = self.animal_tile(a);
        if self.map.kind[here] == GRASS || self.map.kind[here] == FOREST {
            self.animals.food[a] += GRAZING * if self.tiles.moist[here] < self.tiles.rich[here] { self.tiles.moist[here] } else { self.tiles.rich[here] };
        } else {
            self.animals.food[a] -= 0.02;
            if self.animals.food[a] <= 0.0 {
                self.animals.food[a] = 0.0;
                return;
            }
        }
        if self.animals.mode[a] == CHASING {
            self.chase(a, kind);
            return;
        }
        if self.animals.mode[a] == ROAMING && kind == GRAZER {
            let who = self.nearest_target(a, NOTICE[GRAZER as usize], false);
            if who != -1 {
                (self.animals.mode[a], self.animals.prey[a], self.animals.clock[a]) = (FLEEING, who, STAMINA[GRAZER as usize]);
            }
        }
        if self.animals.mode[a] == FLEEING {
            match self.position(self.animals.prey[a]).filter(|_| self.animals.clock[a] != 0) {
                Some(place) => {
                    self.run(a, place, true, RUN[GRAZER as usize]);
                }
                None => (self.animals.mode[a], self.animals.clock[a]) = (RESTING_, RECOVER[GRAZER as usize]),
            }
        } else if self.animals.mode[a] == ROAMING {
            self.roam(a, kind);
        }
    }

    fn multiply(&mut self, a: usize) {
        if self.animals.food[a] < ANIMAL_BIRTH {
            return;
        }
        if let Some(b) = (0..self.animals.x.len()).find(|&b| self.animals.kind[b] == self.animals.kind[a] && self.animals.food[b] <= 0.0) {
            let half = 0.5 * self.animals.food[a];
            self.animals.food[a] = half;
            self.appear(b, self.animals.x[a], self.animals.y[a], half);
            return;
        }
        if self.animals.kind[a] >= GRAZER {
            self.animals.food[a] = ANIMAL_BIRTH;
        }
    }

    pub fn move_animals(&mut self) {
        if !self.set.has(ANIMALS) {
            return;
        }
        let lit = self.light();
        for a in 0..self.animals.x.len() {
            self.animals.cry[a] = false;
            if self.animals.food[a] <= 0.0 {
                continue;
            }
            if self.rng.unit() < CRY_ODDS {
                self.animals.cry[a] = true;
            }
            if self.animals.clock[a] > 0 {
                self.animals.clock[a] -= 1;
            }
            if self.animals.pause[a] > 0 {
                self.animals.pause[a] -= 1;
            }
            if self.animals.mode[a] == RESTING_ && self.animals.clock[a] == 0 {
                self.animals.mode[a] = ROAMING;
            }
            let kind = self.animals.kind[a];
            if kind <= CHASER {
                self.hunt(a, kind, lit);
            } else {
                self.graze(a, kind);
            }
            if self.animals.food[a] > 0.0 {
                let left = self.animals.hurt[a] - 0.003;
                self.animals.hurt[a] = if left > 0.0 { left } else { 0.0 };
                let t = self.animal_tile(a);
                self.tiles.track_look[t] = self.facts.animal_look[kind as usize] as i8;
                self.tiles.track_tick[t] = self.tick;
                self.multiply(a);
            }
        }
        if !self.animals.x.is_empty() && self.rng.unit() < RETURN_ODDS {
            let a = self.rng.below(self.animals.x.len());
            if !(0..self.animals.x.len()).any(|b| self.animals.kind[b] == self.animals.kind[a] && self.animals.food[b] > 0.0) {
                self.appear_somewhere(a);
            }
        }
    }
}
