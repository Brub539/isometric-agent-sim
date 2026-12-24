//! Port of isosim/agent/social.py.

use super::body::capacity;
use crate::settings::*;
use crate::simulation::World;

impl World {
    #[inline]
    pub fn affinity(&self, i: usize, j: usize) -> f64 {
        if !self.set.social || self.team[i] != self.team[j] {
            return 0.0;
        }
        let a = (self.genes[i][BOND] + self.genes[j][BOND]) / 2.0;
        if self.line[i] == self.line[j] {
            a
        } else {
            a * STRANGER
        }
    }

    #[inline]
    pub fn apart2(&self, i: usize, j: usize) -> f64 {
        let (ex, ey) = (self.px[j] - self.px[i], self.py[j] - self.py[i]);
        ex * ex + ey * ey
    }

    pub fn mingle(&mut self) {
        let n = self.px.len();
        self.look_around();
        for i in 0..n {
            let (mut warmth, mut gx, mut gy, mut gw) = (0.0, 0.0, 0.0, 0.0);
            let (mut told, mut near) = (-1, 1e9);
            if self.energy[i] > 0.0 && self.set.social {
                for j in 0..n {
                    if j == i || self.energy[j] <= 0.0 {
                        continue;
                    }
                    let a = self.affinity(i, j);
                    let d2 = self.apart2(i, j);
                    if a <= 0.0 || d2 > VOICE_REACH * VOICE_REACH * 1.5 {
                        continue;
                    }
                    if d2 <= HUDDLE_REACH * HUDDLE_REACH {
                        warmth += a;
                    }
                    if d2 <= (SIGHT * SIGHT) as f64 {
                        gx += a * (self.px[j] - self.px[i]);
                        gy += a * (self.py[j] - self.py[i]);
                        gw += a;
                    }
                    let f = self.spotted[j];
                    if f >= 0 && d2 <= VOICE_REACH * VOICE_REACH * a * (0.5 + self.genes[j][HACNS1]) {
                        let (ex, ey) = (self.midx[f as usize] - self.px[i], self.midy[f as usize] - self.py[i]);
                        let e2 = ex * ex + ey * ey;
                        if e2 < near && !self.seen[i].iter().any(|&(g, _)| g as i32 == f) {
                            near = e2;
                            told = f;
                        }
                    }
                }
                if gw > 0.0 {
                    gx /= gw;
                    gy /= gw;
                }
                if warmth > 1.0 {
                    warmth = 1.0;
                }
            }
            self.warmth[i] = warmth;
            self.groupx[i] = gx;
            self.groupy[i] = gy;
            self.groupw[i] = gw;
            self.told[i] = told;
        }
    }

    pub fn share_meal(&mut self, i: usize, eaten: f64) {
        if !self.set.social {
            return;
        }
        let mut low = self.energy[i] / capacity(self.age[i]);
        let mut needy = None;
        for j in 0..self.px.len() {
            if j != i && self.energy[j] > 0.0 && self.apart2(i, j) <= GIVE_REACH * GIVE_REACH && self.affinity(i, j) > 0.0 {
                let full = self.energy[j] / capacity(self.age[j]);
                if full < low {
                    needy = Some(j);
                    low = full;
                }
            }
        }
        let Some(j) = needy else { return };
        let mut gift = GIVE_SHARE * self.genes[i][BOND] * eaten;
        if self.line[i] != self.line[j] {
            gift *= STRANGER;
        }
        let room = capacity(self.age[j]) - self.energy[j];
        if gift > room {
            gift = room;
        }
        self.energy[j] += gift;
        self.energy[i] -= gift;
    }
}
