//! Port of isosim/evolution/crossover.py.

use crate::settings::N_GENES;
use crate::simulation::World;

impl World {
    pub fn cross(&mut self, a: usize, b: usize, c: usize) {
        let (ga, gb) = (self.genes[a], self.genes[b]);
        let rng = &mut self.rng;
        self.genes[c] = match self.set.crossover {
            0 => std::array::from_fn(|g| if rng.unit() < 0.5 { ga[g] } else { gb[g] }),
            1 => {
                let cut = 1 + rng.below(N_GENES - 1);
                std::array::from_fn(|g| if g < cut { ga[g] } else { gb[g] })
            }
            _ => {
                let (i, j) = (rng.below(N_GENES), rng.below(N_GENES));
                let (low, high) = (i.min(j), i.max(j));
                std::array::from_fn(|g| if low <= g && g <= high { gb[g] } else { ga[g] })
            }
        };
    }
}
