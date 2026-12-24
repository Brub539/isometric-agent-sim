//! TODO

use super::terrain::SIDES as WINDS;
use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn begin_soil(&mut self) {
        for t in 0..self.tiles.moist.len() {
            self.tiles.moist[t] = self.map.rain[t];
            self.tiles.rich[t] = if self.map.kind[t] > FRESH { 0.35 + 0.5 * self.map.rain[t] } else { 0.0 };
        }
    }

    pub fn renew_soil(&mut self) {
        if !self.set.has(SOIL) || self.tick % SOIL_EVERY != 0 {
            return;
        }
        let w = self.wetness();
        for t in 0..self.tiles.moist.len() {
            let aim = self.map.rain[t] * w;
            self.tiles.moist[t] += 0.12 * (if aim < 1.0 { aim } else { 1.0 } - self.tiles.moist[t]);
            if self.map.kind[t] > FRESH {
                self.tiles.rich[t] += 0.012 * (1.0 - self.tiles.rich[t]);
            }
        }
    }

    pub fn feed_soil(&mut self, t: usize, amount: f64) {
        let v = self.tiles.rich[t] + amount;
        self.tiles.rich[t] = if v < 1.0 { v } else { 1.0 };
    }

    pub fn spread_fire(&mut self) {
        if self.fires == 0 || !self.set.has(WEATHER) || self.tick % FIRE_EVERY != 0 {
            return;
        }
        let (w, h) = (self.set.w as i32, self.set.h as i32);
        for t in 0..self.tiles.burning.len() {
            if self.tiles.burning[t] <= 0 {
                continue;
            }
            let (x, y) = (t as i32 % w, t as i32 / w);
            for (k, (sx, sy)) in WINDS.into_iter().enumerate() {
                let (nx, ny) = (x + sx, y + sy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let n = (ny * w + nx) as usize;
                let kind = self.map.kind[n];
                if self.tiles.burning[n] == 0 && (kind == GRASS || kind == FOREST) && self.tiles.scorched[n] == 0 {
                    let push = if k == self.map.wind { 1.6 } else { 0.8 };
                    if self.rng.unit() < 0.34 * push * (1.15 - self.tiles.moist[n]) {
                        self.tiles.burning[n] = -1;
                    }
                }
            }
        }
        let mut lit = 0;
        for t in 0..self.tiles.burning.len() {
            if self.tiles.burning[t] == -1 {
                self.tiles.burning[t] = 1;
                self.mark(t);
                lit += 1;
            } else if self.tiles.burning[t] > 0 {
                self.tiles.burning[t] += 1;
                if self.tiles.burning[t] as i32 > FIRE_LASTS {
                    self.tiles.burning[t] = 0;
                    self.mark(t);
                    self.tiles.scorched[t] = 1;
                    self.feed_soil(t, 0.15);
                } else {
                    lit += 1;
                }
            }
        }
        self.fires = lit;
    }

    pub fn heal_soil(&mut self) {
        if self.tick % (SOIL_EVERY * 10) == 0 && self.set.has(WEATHER) {
            self.tiles.scorched.iter_mut().filter(|v| **v > 0).for_each(|v| *v = (*v + 1) % 4);
        }
    }
}
