//! Port of isosim/agent/genome.py.

use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn founder(&mut self, i: usize) {
        for g in 0..N_GENES {
            let u = self.rng.unit();
            self.genes[i][g] = if self.set.genetic { u } else { 0.5 };
        }
    }

    #[inline]
    pub fn pace(&self, i: usize, kind: usize) -> f64 {
        let b = self.genes[i][BIPEDALISM];
        if kind == GRASS as usize || kind == SAND as usize {
            0.75 + 0.5 * b
        } else {
            1.25 - 0.5 * b
        }
    }

    #[inline]
    pub fn climbing(&self, i: usize) -> f64 {
        1.5 - self.genes[i][HACNS1]
    }

    #[inline]
    pub fn upkeep(&self, i: usize) -> f64 {
        LIMB_UPKEEP * self.genes[i][HACNS1]
    }
}
