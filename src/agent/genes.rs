//! The genes of the body, and how alike two bodies are. Those of the brain are in `brain`.

use crate::constants::*;
use crate::simulation::World;

pub type Genes = [f64; N_GENES];

/// Mean difference between two sets of genes.
fn gap(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |sum, (x, y)| sum + (x - y).abs()) / a.len() as f64
}

/// How alike two immune systems are, from 0 to 1.
pub fn likeness(a: &Genes, b: &Genes) -> f64 {
    (1.0 - 2.0 * gap(&a[MARKERS..], &b[MARKERS..])).max(0.0)
}

/// Can two have children together?
pub fn same_species(a: &Genes, b: &Genes) -> bool {
    gap(&a[..BODY_GENES], &b[..BODY_GENES]) < SPECIES_GAP
}

impl World {
    pub fn founder_genes(&mut self) -> Genes {
        // The mean of two draws: founders differ, but most of them can still have children
        // together.
        std::array::from_fn(|_| 0.5 * (self.rng.unit() + self.rng.unit()))
    }

    /// Each gene from either parent, by the toss of a coin; now and then one changes a little.
    pub fn mix(&mut self, a: &Genes, b: &Genes) -> Genes {
        std::array::from_fn(|g| {
            let gene = if self.rng.unit() < 0.5 { a[g] } else { b[g] };
            let changes = self.rng.unit() < MUTATION_RATE;
            let change = if changes { MUTATION_SIZE * self.rng.normal() } else { 0.0 };
            (gene + change).clamp(0.0, 1.0)
        })
    }

    /// How fast these legs are on this ground, next to average ones.
    #[inline]
    pub fn pace(&self, i: usize, kind: u8) -> f64 {
        let legs = self.agents.genes[i][BIPEDALISM];
        if matches!(kind, GRASS | SAND | SNOW) {
            0.75 + 0.5 * legs
        } else {
            1.25 - 0.5 * legs
        }
    }

    /// What climbing costs these limbs, next to average ones.
    #[inline]
    pub fn climbing(&self, i: usize) -> f64 {
        1.9 - 1.6 * self.agents.genes[i][HACNS1]
    }
}
