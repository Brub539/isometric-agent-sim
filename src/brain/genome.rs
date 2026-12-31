//! The genes of a brain: each is the strength of one connection.

use std::sync::Arc;

use crate::constants::*;
use crate::rng::Rng;

pub const HIDDEN: usize = asked(option_env!("HIDDEN"), 64);
pub const MEMORY: usize = 16;
/// A size asked for while compiling, for comparisons.
pub const fn asked(value: Option<&str>, usual: usize) -> usize {
    let Some(text) = value else { return usual };
    let (bytes, mut size, mut k) = (text.as_bytes(), 0, 0);
    while k < bytes.len() {
        size = 10 * size + (bytes[k] - b'0') as usize;
        k += 1;
    }
    size
}
/// Everything a hidden unit listens to: one place, the body, and memory.
pub const INPUTS: usize = PLACE + SELF + MEMORY;

/// Where each table begins. A table is stored row by row: one row for each sender.
pub const SENSE: usize = 0;
pub const STORE: usize = SENSE + INPUTS * HIDDEN;
pub const KEEP: usize = STORE + HIDDEN * MEMORY;
/// How much one wants each goal, by what the hidden units say of the place that it is about: a row for each
/// goal, with how much one likes it anywhere at its end. New goals come at the end of the genome.
pub const WANT: usize = KEEP + MEMORY;
pub const WANTS: usize = HIDDEN + 1;
/// The last row is for work that others pay for, on top of that of its goal.
pub const PAID: usize = GOALS;
pub const GENES: usize = WANT + (GOALS + 1) * WANTS;

/// Whoever has the same brain shares one copy of it. In training that is everybody, and with a copy
/// for each of them most of thinking was waiting for memory.
pub type Genome = Arc<[f32; GENES]>;

/// A genome from as many numbers.
pub fn of(genes: &[f32]) -> Genome {
    Arc::new(genes.try_into().unwrap())
}

/// Share of the genes that change from parent to child, and by how much next to the spread of a
/// first brain.
#[derive(Clone, Copy, Default)]
pub struct Mutation {
    pub odds: f64,
    pub size: f64,
}

/// Spread of the genes among first brains, which know nothing.
fn spread(gene: usize) -> f32 {
    match gene {
        ..STORE => 0.3,
        STORE..KEEP => 0.3,
        KEEP..WANT => 1.0,
        _ => 0.5,
    }
}

/// What a memory unit keeps from one tick to the next, from 0.5 to almost everything.
pub fn keep(gene: f32) -> f32 {
    1.0 - 0.5 * (-1.2 * (gene + 2.0).max(0.0)).exp()
}

pub fn random(dice: &mut Rng) -> Genome {
    Arc::new(std::array::from_fn(|k| spread(k) * dice.normal() as f32))
}

/// A hidden unit comes from one parent with all its connections, so that what works together stays
/// together.
pub fn cross(a: &Genome, b: &Genome, dice: &mut Rng) -> Genome {
    let mut child = **a;
    let from_b: [bool; HIDDEN] = std::array::from_fn(|_| dice.unit() < 0.5);
    for k in (0..HIDDEN).filter(|&k| from_b[k]) {
        for row in 0..INPUTS {
            child[SENSE + row * HIDDEN + k] = b[SENSE + row * HIDDEN + k];
        }
        let at = STORE + k * MEMORY;
        child[at..at + MEMORY].copy_from_slice(&b[at..at + MEMORY]);
        for goal in 0..=GOALS {
            child[WANT + goal * WANTS + k] = b[WANT + goal * WANTS + k];
        }
    }
    for k in (KEEP..WANT).chain((0..=GOALS).map(|goal| WANT + goal * WANTS + HIDDEN)) {
        if dice.unit() < 0.5 {
            child[k] = b[k];
        }
    }
    Arc::new(child)
}

pub fn mutate(g: &mut Genome, m: Mutation, dice: &mut Rng) {
    // With no odds at all the skips below are none, so every gene would change by nothing.
    if m.odds <= 0.0 {
        return;
    }
    let g = Arc::make_mut(g);
    // Skips from one change to the next instead of tossing a coin for every gene.
    let skip = |dice: &mut Rng| ((1.0 - dice.unit()).ln() / (1.0 - m.odds).ln()) as usize;
    let mut k = skip(dice);
    while k < GENES {
        g[k] += spread(k) * (m.size * dice.normal()) as f32;
        k += 1 + skip(dice);
    }
}
