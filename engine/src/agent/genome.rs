//! TODO

use crate::settings::*;
use crate::simulation::World;

pub type Genes = [f64; N_GENES];

impl World {
    pub fn founder_genes(&mut self) -> Genes {
        let mut drawn = [0.0; N_GENES];
        drawn.iter_mut().for_each(|g| *g = self.rng.unit());
        if !self.set.has(GENES) {
            drawn[..BODY_GENES].fill(0.5);
        }
        drawn
    }

    #[inline]
    pub fn pace(&self, i: usize, kind: u8) -> f64 {
        let b = self.agents.genes[i][BIPEDALISM];
        if kind == GRASS || kind == SAND { 0.65 + 0.7 * b } else { 1.35 - 0.7 * b }
    }

    /// The share of a food's energy that a gut with dietary flexibility d gets out of it.
    pub fn digests(d: f64, nature: u8) -> f64 {
        match nature {
            STAPLE | SWEET => 1.35 - 0.9 * d,
            ROOT | JUICY => 0.45 + 0.9 * d,
            _ => 1.0,
        }
    }

    #[inline]
    pub fn climbing(&self, i: usize) -> f64 {
        1.9 - 1.6 * self.agents.genes[i][HACNS1]
    }

    pub fn likeness(&self, i: usize, j: usize) -> f64 {
        if !self.set.has(FACES) {
            return 0.5;
        }
        let gap = (FACE..N_GENES).fold(0.0, |t, g| t + (self.agents.genes[i][g] - self.agents.genes[j][g]).abs());
        if gap < 2.0 { 1.0 - 0.5 * gap } else { 0.0 }
    }

    pub fn same_species(&self, i: usize, j: usize, gap: f64) -> bool {
        let total = (0..BODY_GENES).fold(0.0, |t, g| t + (self.agents.genes[i][g] - self.agents.genes[j][g]).abs());
        total <= gap * BODY_GENES as f64
    }
}
