//! Port of isosim/world/animals.py.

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
        self.ay[a] as usize * self.set.w + self.ax[a] as usize
    }

    fn appear(&mut self, a: usize, x: f64, y: f64, food: f64) {
        (self.ax[a], self.ay[a], self.afood[a]) = (x, y, food);
        (self.amode[a], self.aclock[a], self.acry[a], self.await_[a]) = (ROAMING, 0, false, 0);
        self.ahurt[a] = 0.0;
        self.aheading[a] = 1 + self.rng.below(8) as u8;
        self.aprey[a] = -1;
    }

    fn appear_somewhere(&mut self, a: usize) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.appear(a, (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, 80.0);
    }

    pub fn populate(&mut self) {
        for a in 0..self.ax.len() {
            self.akind[a] = HERD[a % HERD.len()];
            if a % 6 != 5 {
                self.appear_somewhere(a);
            }
        }
    }

    fn advance(&mut self, a: usize, dx: f64, dy: f64, v: f64) -> bool {
        let (w, h) = (self.set.w, self.set.h);
        for (fx, fy) in [(1.0, 1.0), (1.0, 0.0), (0.0, 1.0)] {
            let (nx, ny) = (self.ax[a] + dx * v * fx, self.ay[a] + dy * v * fy);
            if nx < 0.0 || ny < 0.0 || nx >= w as f64 || ny >= h as f64 || (nx == self.ax[a] && ny == self.ay[a]) {
                continue;
            }
            let t = ny as usize * w + nx as usize;
            if self.map.kind[t] == SEA || self.wet[t] {
                continue;
            }
            if passable(w, h, &self.map.level, self.ax[a] as i32, self.ay[a] as i32, nx as i32, ny as i32) {
                (self.ax[a], self.ay[a]) = (nx, ny);
                return true;
            }
        }
        false
    }

    fn roam(&mut self, a: usize, kind: u8) {
        let d = self.aheading[a] as usize;
        let (x, y) = (self.ax[a] as i32 + STEP_X[d], self.ay[a] as i32 + STEP_Y[d]);
        let mut turn = self.rng.unit() < 0.03;
        if kind == STALKER && x >= 0 && x < self.set.w as i32 && y >= 0 && y < self.set.h as i32 {
            let there = y as usize * self.set.w + x as usize;
            if self.in_cover(self.animal_tile(a)) && !self.in_cover(there) {
                turn = true;
            }
        }
        if turn || !self.advance(a, DX[d], DY[d], ROAM) {
            self.aheading[a] = 1 + self.rng.below(8) as u8;
        }
    }

    pub fn friends_around(&self, i: usize) -> usize {
        let mut n = 0;
        self.crowd.each(self.px[i], self.py[i], HUDDLE_REACH, |j| {
            if self.energy[j] > 0.0 && self.apart2(i, j) <= HUDDLE_REACH * HUDDLE_REACH {
                n += 1;
            }
        });
        n
    }

    fn safe(&self, i: usize) -> bool {
        (self.hearths > 0 && self.fire_near(self.px[i], self.py[i])) || self.shelter[self.tile(i)] > 0.6
    }

    /// A forager slot, -2 - animal slot, or -1.
    fn nearest_target(&self, a: usize, reach: f64, hunting: bool) -> i32 {
        let (mut best, mut found) = (reach * reach, -1i32);
        self.crowd.each(self.ax[a], self.ay[a], reach, |i| {
            if self.energy[i] > 0.0 && !self.carried[i] {
                let (ex, ey) = (self.px[i] - self.ax[a], self.py[i] - self.ay[a]);
                let d2 = ex * ex + ey * ey;
                let closer = d2 < best || (d2 == best && found >= 0 && (i as i32) < found);
                if closer && !(hunting && (self.friends_around(i) >= MOBBING || self.safe(i))) {
                    (best, found) = (d2, i as i32);
                }
            }
        });
        for b in 0..self.ax.len() {
            let fits = if hunting { self.akind[b] == GRAZER } else { self.akind[b] <= CHASER };
            if self.afood[b] > 0.0 && fits {
                let (ex, ey) = (self.ax[b] - self.ax[a], self.ay[b] - self.ay[a]);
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
            return (self.energy[i] > 0.0).then_some((self.px[i], self.py[i]));
        }
        let b = (-2 - who) as usize;
        (self.afood[b] > 0.0).then_some((self.ax[b], self.ay[b]))
    }

    fn run(&mut self, a: usize, (x, y): (f64, f64), away: bool, mut v: f64) -> f64 {
        let (ex, ey) = (x - self.ax[a], y - self.ay[a]);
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
        self.afood[a] -= ANIMAL_COST;
        if self.afood[a] <= 0.0 {
            self.afood[a] = 0.0;
            return;
        }
        let awake = if kind == STALKER { self.in_cover(self.animal_tile(a)) || lit < 0.25 } else { lit > 0.15 };
        if self.amode[a] == ROAMING {
            if awake && self.afood[a] < ANIMAL_BIRTH {
                let who = self.nearest_target(a, NOTICE[kind as usize], true);
                if who != -1 {
                    (self.amode[a], self.aprey[a], self.aclock[a]) = (CHASING, who, STAMINA[kind as usize]);
                }
            }
            if self.amode[a] == ROAMING && awake {
                self.roam(a, kind);
            }
        }
        if self.amode[a] == CHASING {
            self.chase(a, kind);
        }
    }

    fn chase(&mut self, a: usize, kind: u8) {
        let place = self.position(self.aprey[a]);
        let Some(place) = place.filter(|_| self.aclock[a] != 0) else {
            (self.amode[a], self.aclock[a]) = (RESTING_, RECOVER[kind as usize]);
            return;
        };
        let d2 = self.run(a, place, false, RUN[kind as usize]);
        if d2 > 0.64 || self.await_[a] > 0 {
            return;
        }
        self.await_[a] = 5;
        let who = self.aprey[a];
        if who >= 0 {
            let i = who as usize;
            self.hurt[i] += BITE[kind as usize] / (0.4 + 0.6 * self.mass[i]);
            if self.hurt[i] < 1.0 {
                return;
            }
            self.die(i, KILLED);
        } else {
            let b = (-2 - who) as usize;
            self.ahurt[b] += BITE[kind as usize];
            if self.ahurt[b] < 0.8 {
                return;
            }
            self.afood[b] = 0.0;
        }
        if kind != BOAR {
            let full = self.afood[a] + KILL_MEAL;
            self.afood[a] = if full < ANIMAL_FULL { full } else { ANIMAL_FULL };
        }
        (self.amode[a], self.aclock[a]) = (RESTING_, KILL_SLEEP);
    }

    fn graze(&mut self, a: usize, kind: u8) {
        let here = self.animal_tile(a);
        if self.map.kind[here] == GRASS || self.map.kind[here] == FOREST {
            self.afood[a] += GRAZING * if self.moist[here] < self.rich[here] { self.moist[here] } else { self.rich[here] };
        } else {
            self.afood[a] -= 0.02;
            if self.afood[a] <= 0.0 {
                self.afood[a] = 0.0;
                return;
            }
        }
        if self.amode[a] == CHASING {
            self.chase(a, kind);
            return;
        }
        if self.amode[a] == ROAMING && kind == GRAZER {
            let who = self.nearest_target(a, NOTICE[GRAZER as usize], false);
            if who != -1 {
                (self.amode[a], self.aprey[a], self.aclock[a]) = (FLEEING, who, STAMINA[GRAZER as usize]);
            }
        }
        if self.amode[a] == FLEEING {
            match self.position(self.aprey[a]).filter(|_| self.aclock[a] != 0) {
                Some(place) => {
                    self.run(a, place, true, RUN[GRAZER as usize]);
                }
                None => (self.amode[a], self.aclock[a]) = (RESTING_, RECOVER[GRAZER as usize]),
            }
        } else if self.amode[a] == ROAMING {
            self.roam(a, kind);
        }
    }

    fn multiply(&mut self, a: usize) {
        if self.afood[a] < ANIMAL_BIRTH {
            return;
        }
        if let Some(b) = (0..self.ax.len()).find(|&b| self.akind[b] == self.akind[a] && self.afood[b] <= 0.0) {
            let half = 0.5 * self.afood[a];
            self.afood[a] = half;
            self.appear(b, self.ax[a], self.ay[a], half);
            return;
        }
        if self.akind[a] >= GRAZER {
            self.afood[a] = ANIMAL_BIRTH;
        }
    }

    pub fn move_animals(&mut self) {
        if !self.set.has(ANIMALS) {
            return;
        }
        let lit = self.light();
        for a in 0..self.ax.len() {
            self.acry[a] = false;
            if self.afood[a] <= 0.0 {
                continue;
            }
            if self.rng.unit() < CRY_ODDS {
                self.acry[a] = true;
            }
            if self.aclock[a] > 0 {
                self.aclock[a] -= 1;
            }
            if self.await_[a] > 0 {
                self.await_[a] -= 1;
            }
            if self.amode[a] == RESTING_ && self.aclock[a] == 0 {
                self.amode[a] = ROAMING;
            }
            let kind = self.akind[a];
            if kind <= CHASER {
                self.hunt(a, kind, lit);
            } else {
                self.graze(a, kind);
            }
            if self.afood[a] > 0.0 {
                let left = self.ahurt[a] - 0.003;
                self.ahurt[a] = if left > 0.0 { left } else { 0.0 };
                let t = self.animal_tile(a);
                self.track_look[t] = self.facts.animal_look[kind as usize] as i8;
                self.track_tick[t] = self.tick;
                self.multiply(a);
            }
        }
        if !self.ax.is_empty() && self.rng.unit() < RETURN_ODDS {
            let a = self.rng.below(self.ax.len());
            if !(0..self.ax.len()).any(|b| self.akind[b] == self.akind[a] && self.afood[b] > 0.0) {
                self.appear_somewhere(a);
            }
        }
    }
}
