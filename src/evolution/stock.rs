//! Creatures in a file: for each its brain genes, its body genes and its generation, as
//! little-endian f32. A body that the world is to give is written as no number at all (NaN).

use std::io;
use std::path::Path;

use super::population::Creature;
use crate::brain::genome::{mutate, Genome, Mutation, GENES};
use crate::constants::N_GENES;
use crate::rng::Rng;

const ROW: usize = GENES + N_GENES + 1;

/// A creature with this brain and whatever body the world gives.
pub fn one(brain: &Genome) -> Creature {
    Creature { brain: brain.clone(), body: None, generation: 0 }
}

/// So many creatures from one brain, each with changes of its own and whatever body the world
/// gives.
pub fn varied(brain: &[f32], count: usize, mutation: Mutation, seed: u64) -> Vec<Creature> {
    let mut dice = Rng::from_seed(seed ^ 0x5702);
    let mut one = || {
        let mut brain: Genome = brain.to_vec().into_boxed_slice().try_into().unwrap();
        mutate(&mut brain, mutation, &mut dice);
        one(&brain)
    };
    (0..count).map(|_| one()).collect()
}

pub fn to_bytes(stock: &[Creature]) -> Vec<u8> {
    let row = |c: &Creature| {
        let body = c.body.unwrap_or([f64::NAN; N_GENES]).map(|v| v as f32);
        let all = c.brain.iter().copied().chain(body).chain([c.generation as f32]);
        all.flat_map(f32::to_le_bytes).collect::<Vec<u8>>()
    };
    stock.iter().flat_map(row).collect()
}

pub fn from_numbers(numbers: &[f32]) -> Vec<Creature> {
    let creature = |row: &[f32]| {
        let body: [f64; N_GENES] = std::array::from_fn(|k| row[GENES + k] as f64);
        Creature {
            brain: row[..GENES].to_vec().into_boxed_slice().try_into().unwrap(),
            body: body[0].is_finite().then_some(body),
            generation: row[ROW - 1] as i32,
        }
    };
    numbers.chunks_exact(ROW).map(creature).collect()
}

pub fn save(path: &Path, stock: &[Creature]) -> io::Result<()> {
    std::fs::write(path, to_bytes(stock))
}

pub fn load(path: &Path) -> io::Result<Vec<Creature>> {
    Ok(from_numbers(&load_numbers(path)?))
}

/// Writes beside the file first, so that a stop halfway spoils nothing.
pub fn save_numbers(path: &Path, numbers: &[f32]) -> io::Result<()> {
    let half = path.with_extension("half");
    std::fs::write(&half, numbers.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())?;
    std::fs::rename(half, path)
}

pub fn load_numbers(path: &Path) -> io::Result<Vec<f32>> {
    let bytes = std::fs::read(path)?;
    Ok(bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect())
}
