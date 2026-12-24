//! Port of isosim/agent/body.py.

use crate::settings::*;
use crate::simulation::World;
use crate::world::sunlight::brightness;

#[inline]
pub fn capacity(age: i32) -> f64 {
    let x = age as f64 / MAX_AGE as f64;
    let q = 1.0 - x;
    45.0 + 55.0 * (x * q * q * q * q / 0.08192)
}

impl World {
    pub fn resting_cost(&self, i: usize) -> f64 {
        let dark = if self.set.sun { 1.0 - brightness(self.tick) } else { 0.6 };
        BASAL_COST + self.upkeep(i) + CHILL_COST * dark * (1.0 - HUDDLE_WARMTH * self.warmth[i])
    }

    pub fn adult(&self, i: usize) -> bool {
        self.age[i] >= MATURE
    }
}
