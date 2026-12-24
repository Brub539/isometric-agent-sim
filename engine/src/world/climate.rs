//! Port of isosim/world/climate.py.

use super::terrain::{blur, SIDES as WINDS};
use crate::settings::*;
use crate::simulation::World;

pub fn rainfall(w: usize, h: usize, f: &[f64], sea: f64, wind: usize) -> Vec<f64> {
    let (sx, sy) = WINDS[wind];
    let mut rain = vec![0.0; w * h];
    let (lines, length) = if sx != 0 { (h, w) } else { (w, h) };
    let way = 32.0 / length as f64;
    for k in 0..lines {
        let (mut damp, mut before) = (1.0, sea);
        for j in 0..length {
            let x = if sx > 0 { j } else if sx < 0 { w - 1 - j } else { k };
            let y = if sy > 0 { j } else if sy < 0 { h - 1 - j } else { k };
            let t = y * w + x;
            if f[t] <= sea {
                damp += 0.20 * way * (1.0 - damp);
                rain[t] = damp;
                before = sea;
                continue;
            }
            let climb = f[t] - before;
            before = f[t];
            let mut fall = damp * (0.022 * way + if climb > 0.0 { 0.8 * climb } else { 0.0 });
            if fall > 0.5 * damp {
                fall = 0.5 * damp;
            }
            damp += 0.012 * way - fall;
            let wet = 5.0 * fall + 0.62 * damp;
            rain[t] = if wet < 1.0 { wet } else { 1.0 };
        }
    }
    let once = blur(w, h, &rain);
    blur(w, h, &once)
}

fn swing(phase: f64) -> f64 {
    let p = 2.0 * phase;
    if p < 1.0 { 4.0 * p * (1.0 - p) } else { -4.0 * (p - 1.0) * (2.0 - p) }
}

impl World {
    pub fn season(&self) -> f64 {
        if self.set.has(SEASONS) { swing((self.tick % YEAR) as f64 / YEAR as f64) } else { 0.0 }
    }

    pub fn air(&self, t: usize, light: f64) -> f64 {
        let v = self.map.warmth[t] + SEASON_SWING * self.season() + DAY_SWING * (light - 0.45);
        if self.weather[0] > 0 { v - STORM_COOLING } else { v }
    }

    pub fn wetness(&self) -> f64 {
        let mut w = 1.0;
        if self.set.has(SEASONS) {
            w += 0.35 * swing(((self.tick + YEAR / 4) % YEAR) as f64 / YEAR as f64);
        }
        if self.weather[0] > 0 {
            w += 0.8;
        }
        if self.weather[1] > 0 {
            w *= 0.3;
        }
        w
    }

    pub fn change_weather(&mut self) {
        if !self.set.has(WEATHER) {
            return;
        }
        for v in &mut self.weather {
            if *v > 0 {
                *v -= 1;
            }
        }
        if self.weather == [0, 0] && self.rng.unit() < STORM_ODDS {
            self.weather[0] = 60 + self.rng.below(100) as i32;
        }
        if self.weather == [0, 0] && self.rng.unit() < DROUGHT_ODDS {
            self.weather[1] = 500 + self.rng.below(500) as i32;
        }
        if self.weather[0] > 0 && self.rng.unit() < LIGHTNING_ODDS {
            let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
            if (self.map.kind[t] == GRASS || self.map.kind[t] == FOREST) && self.rng.unit() > 0.4 + self.moist[t] {
                self.burning[t] = 1;
                self.mark(t);
                self.fires = 1;
            }
        }
    }
}
