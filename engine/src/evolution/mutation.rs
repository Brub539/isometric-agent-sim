//! Port of isosim/evolution/mutation.py.

use crate::agent::genome::Genes;
use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn mutate(&mut self, genes: &mut Genes) {
        for g in genes {
            if self.rng.unit() < MUTATION_RATE {
                *g = match self.set.mutation {
                    0 => {
                        let v = *g + MUTATION_SIZE * self.rng.normal();
                        if v < 0.0 { 0.0 } else if v > 1.0 { 1.0 } else { v }
                    }
                    1 => self.rng.unit(),
                    _ => {
                        let q = (*g * 255.0 + 0.5) as i32;
                        (q ^ (1 << self.rng.below(8))) as f64 / 255.0
                    }
                };
            }
        }
    }
}
