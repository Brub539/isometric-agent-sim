//! Port of isosim/evolution/crossover.py.

use crate::agent::genome::Genes;
use crate::settings::*;
use crate::simulation::World;

impl World {
    pub fn cross(&mut self, a: &Genes, b: &Genes) -> Genes {
        let mut child = *a;
        match self.set.crossover {
            0 => {
                for g in 0..N_GENES {
                    child[g] = if self.rng.unit() < 0.5 { a[g] } else { b[g] };
                }
            }
            1 => {
                let cut = 1 + self.rng.below(N_GENES - 1);
                child[cut..].copy_from_slice(&b[cut..]);
            }
            _ => {
                let i = self.rng.below(N_GENES);
                let j = self.rng.below(N_GENES);
                child[i.min(j)..=i.max(j)].copy_from_slice(&b[i.min(j)..=i.max(j)]);
            }
        }
        child
    }
}
