//! Rain, seasons, storms and droughts, and a climate that slowly wanders.

use super::relief::blur;
use super::sunlight::hour_warmth;
use super::terrain::{Grid, SIDES as WINDS};
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

/// Rain on every tile, from 0 to 1. Wind takes up water over the sea and loses it over land, most
/// of all where it has to climb: the far side of a mountain is dry.
pub fn rainfall(g: Grid, f: &[f64], sea: f64, wind: usize) -> Vec<f64> {
    let (sx, sy) = WINDS[wind];
    let mut rain = vec![0.0; f.len()];
    let (lines, length) = if sx != 0 { (g.h, g.w) } else { (g.w, g.h) };
    let way = 32.0 / length as f64;
    for k in 0..lines {
        let (mut damp, mut before) = (1.0, sea);
        for j in 0..length {
            let j = if sx + sy > 0 { j } else { length - 1 - j };
            let t = if sx != 0 { k * g.w + j } else { j * g.w + k };
            if f[t] <= sea {
                damp += 0.20 * way * (1.0 - damp);
                rain[t] = damp;
                before = sea;
                continue;
            }
            let climb = (f[t] - before).max(0.0);
            before = f[t];
            let fall = (damp * (0.022 * way + 0.8 * climb)).min(0.5 * damp);
            damp += 0.012 * way - fall;
            rain[t] = (5.0 * fall + 0.62 * damp).min(1.0);
        }
    }
    blur(g, &blur(g, &rain))
}

/// Like a sine, from parabolas: up in the first half of a cycle and down in the second.
pub(super) fn swing(phase: f64) -> f64 {
    let p = 2.0 * phase;
    if p < 1.0 {
        4.0 * p * (1.0 - p)
    } else {
        -4.0 * (p - 1.0) * (2.0 - p)
    }
}

/// How warm and how wet an island is next to the others, all its life.
pub fn climate_of(seed: u64) -> [f64; 2] {
    let mut dice = Rng::from_seed(seed ^ 0xC11A_7E00);
    CLIMATES.map(|size| size * (2.0 * dice.unit() - 1.0))
}

/// The tick of a year in which it is settled how hard the next winter will be: midsummer. The late
/// summer before a hard one is colder already.
const SETTLED: i32 = YEAR / 4;

impl World {
    /// 1 at midsummer, -1 at midwinter, and less far apart where the seasons are mild.
    pub fn season(&self) -> f64 {
        if self.set.has(WEATHER) {
            self.swing * swing((self.tick % YEAR) as f64 / YEAR as f64)
        } else {
            0.0
        }
    }

    /// The same with what this island and this winter add, as anybody notices from the days.
    pub fn warm_days(&self) -> f64 {
        self.season() + (self.climate[0] - HARD_COLD * (self.winter - 1.0)) / SEASON_SWING
    }

    /// Whether days grow longer and warmer, 1 when they do so fastest, in spring, or shorter and
    /// colder, down to -1.
    pub fn turning(&self) -> f64 {
        if self.set.has(WEATHER) {
            self.swing * swing(((self.tick + YEAR / 4) % YEAR) as f64 / YEAR as f64)
        } else {
            0.0
        }
    }

    /// Air temperature on tile t, C.
    pub fn air(&self, t: usize, light: f64) -> f64 {
        let v = self.map.warmth[t] + SEASON_SWING * self.warm_days() + DAY_SWING * self.hour(light);
        let v = if self.weather[0] > 0 { v - STORM_COOLING } else { v };
        v + self.map.steams(t, v)
    }

    /// How much warmer this hour is than the usual, in parts of the swing of a day.
    fn hour(&self, light: f64) -> f64 {
        if self.set.has(NIGHT) {
            hour_warmth(self.tick) - 0.6125
        } else {
            light - 0.45
        }
    }

    /// How well plants grow in the warmth of these days, from 0 below 5 C to 1 at 25 C: the real
    /// idea of growing degrees. The night does not count.
    pub fn growing_warmth(&self, t: usize) -> f64 {
        let mean =
            self.map.warmth[t] + self.climate[0] + SEASON_SWING * self.season() + self.lee(t);
        let mean = mean + 0.7 * self.map.steams(t, mean);
        ((mean - 5.0) / 20.0).clamp(0.0, 1.0)
    }

    /// Rain now, next to its long mean.
    pub fn wetness(&self) -> f64 {
        let mut w = 1.0 + self.climate[1];
        if self.set.has(WEATHER) {
            w += 0.35 * swing(((self.tick + YEAR / 4) % YEAR) as f64 / YEAR as f64);
        }
        if self.weather[0] > 0 {
            w += 0.8;
        }
        if self.dry_year {
            w *= DRY_RAIN;
        }
        if self.weather[1] > 0 {
            0.3 * w
        } else {
            w
        }
    }

    pub fn change_weather(&mut self) {
        if self.set.has(CLIMATE) && self.tick % self.every(SOIL_EVERY) == 0 {
            self.wander();
        }
        if !self.set.has(WEATHER) {
            return;
        }
        match self.tick % YEAR {
            0 => {
                self.winter = 1.0;
                if self.wonders & DROUGHTS != 0 && self.tick > 0 {
                    self.dry_year = !self.dry_year && self.rng.unit() < DRY_ODDS;
                }
            }
            SETTLED if self.rng.unit() < HARD_ODDS => self.winter = HARD,
            _ => {}
        }
        for v in &mut self.weather {
            *v = (*v - 1).max(0);
        }
        if self.weather == [0, 0] && self.rng.unit() < STORM_ODDS {
            self.weather[0] = 60 + self.rng.below(100) as i32;
        }
        if self.weather == [0, 0] && self.rng.unit() < DROUGHT_ODDS {
            self.weather[1] = 500 + self.rng.below(500) as i32;
        }
    }

    /// The climate takes a small step at random, and is drawn back a little to its mean (an
    /// Ornstein-Uhlenbeck process). It has no cycle that could be learned once and for all.
    fn wander(&mut self) {
        let pull = self.every(SOIL_EVERY) as f64 / CLIMATE_MEMORY;
        let kick = (2.0 * pull).sqrt();
        for (v, size) in [(0, WARMTH_WANDERS), (1, RAIN_WANDERS)] {
            let back = pull * (self.climate[v] - self.lies[v]);
            self.climate[v] += size * kick * self.rng.normal() - back;
        }
        self.climate[1] = self.climate[1].clamp(-0.6, 0.6);
        if self.tick % DAY == 0 {
            self.cover_ground();
        }
    }

    /// Forest, grass, sand and snow follow the climate, and with them what can grow and which way is
    /// cheapest.
    pub fn cover_ground(&mut self) {
        let mut changed = false;
        for t in 0..self.map.kind.len() {
            if self.map.kind[t] <= FRESH {
                continue;
            }
            let ground = self.map.ground(t, self.climate[0], 1.0 + self.climate[1]);
            let ground = if self.set.has(STOCKS) { self.stands(t, ground) } else { ground };
            if ground == self.map.kind[t] {
                continue;
            }
            (self.map.kind[t], changed) = (ground, true);
            if !self.set.has(STOCKS) {
                self.map.woody[t] = matches!(ground, FOREST | MARSH);
            }
            if GROWTH[ground as usize] == 0.0 && self.tiles.plant_at[t] >= 0 {
                self.uproot(self.tiles.plant_at[t] as usize);
            }
        }
        if changed {
            self.map.find_wood();
            self.renew_ways();
        }
    }
}
