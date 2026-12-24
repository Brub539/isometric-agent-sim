//! Port of isosim/evolution/mutation.py.

use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn mutate(&mut self, c: usize) {
        for g in 0..N_GENES {
            if self.rng.unit() < MUTATION_RATE {
                let old = self.genes[c][g];
                self.genes[c][g] = match self.set.mutation {
                    0 => (old + MUTATION_SIZE * self.rng.normal()).clamp(0.0, 1.0),
                    1 => self.rng.unit(),
                    _ => ((old * 255.0 + 0.5) as i64 ^ (1 << self.rng.below(8))) as f64 / 255.0,
                };
            }
        }
    }
}
