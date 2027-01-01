//! The wind. Over a year it goes once around, the same way every year, with gusts and calms that nobody can
//! foresee. Fire, the lee of walls, seeds and sails go by it. Which side of a mountain is dry does not: that is
//! settled by the wind of spring, which brings the rain.

use super::climate::swing;
use super::terrain::SIDES;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

#[derive(Clone)]
pub struct Air {
    /// Where it blows to, and how hard: 1 for a full wind.
    pub now: [f64; 2],
    /// The one of the four sides that it blows to the most, as a number in SIDES.
    pub side: usize,
    /// For trials: it stays as it is.
    pub steady: bool,
    gust: [f64; 2],
    /// Chance of its own, so that an island without boats and winds goes on as it always did.
    dice: Rng,
}

impl Air {
    pub fn new(side: usize, seed: u64) -> Self {
        let (x, y) = SIDES[side];
        Air {
            now: [x as f64, y as f64],
            side,
            steady: false,
            gust: [0.0; 2],
            dice: Rng::from_seed(seed ^ 0xA17_B10C_0000),
        }
    }
}

impl World {
    /// The wind that can be expected at this tick of any year: where it blows to, and how hard.
    pub fn wind_of(&self, tick: i32) -> (f64, f64) {
        let (x, y) = SIDES[self.map.wind];
        if !self.boating || !self.set.has(WEATHER) {
            return (x as f64, y as f64);
        }
        let (u, v) = SIDES[(self.map.wind + 1) % 4];
        let part = |ahead: i32| swing(((tick + ahead) % YEAR) as f64 / YEAR as f64);
        let (along, aside) = (part(YEAR / 4), WIND_ASIDE * part(0));
        (x as f64 * along + u as f64 * aside, y as f64 * along + v as f64 * aside)
    }

    pub fn wind_now(&self) -> (f64, f64) {
        (self.air.now[0], self.air.now[1])
    }

    /// Gusts come and go, and the season turns the wind.
    pub(crate) fn blow(&mut self) {
        if !self.boating || self.air.steady {
            return;
        }
        let (x, y) = self.wind_of(self.tick);
        let pull = 1.0 / GUST_LASTS;
        let kick = GUSTS * (2.0 * pull).sqrt();
        let storm = if self.weather[0] > 0 { STORM_WIND } else { 1.0 };
        let air = &mut self.air;
        for (k, mean) in [x, y].into_iter().enumerate() {
            air.gust[k] += kick * air.dice.normal() - pull * air.gust[k];
            air.now[k] = storm * (mean + air.gust[k]);
        }
        let along = |s: usize| SIDES[s].0 as f64 * air.now[0] + SIDES[s].1 as f64 * air.now[1];
        // A little more is not enough to call it another side, or fires and walls would never know.
        let most = (0..4).max_by(|&a, &b| along(a).total_cmp(&along(b))).unwrap();
        if along(most) > along(air.side) + 0.2 {
            air.side = most;
        }
    }

    /// How far the wind helps somebody who goes from one tile to another: 1 for a full wind from behind, below 0
    /// for one in the face.
    pub fn tail_wind(&self, from: usize, to: usize) -> f64 {
        let ((x, y), (u, v)) = (self.map.grid.place(from), self.map.grid.place(to));
        let (dx, dy) = ((u - x) as f64, (v - y) as f64);
        let far = (dx * dx + dy * dy).sqrt();
        if far == 0.0 {
            return 0.0;
        }
        (dx * self.air.now[0] + dy * self.air.now[1]) / far
    }
}
