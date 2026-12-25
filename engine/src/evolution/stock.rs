//! Creatures in a file: for each its brain genes, its body genes and its generation, as little-endian f32.

use std::io;
use std::path::Path;

use super::population::Creature;
use crate::brain::genome::GENES;
use crate::constants::N_GENES;

const ROW: usize = GENES + N_GENES + 1;

pub fn to_bytes(stock: &[Creature]) -> Vec<u8> {
    let row = |c: &Creature| {
        let body = c.body.unwrap_or([0.5; N_GENES]).map(|v| v as f32);
        let all = c.brain.iter().copied().chain(body).chain([c.generation as f32]);
        all.flat_map(f32::to_le_bytes).collect::<Vec<u8>>()
    };
    stock.iter().flat_map(row).collect()
}

pub fn from_numbers(numbers: &[f32]) -> Vec<Creature> {
    let creature = |row: &[f32]| Creature {
        brain: row[..GENES].to_vec().into_boxed_slice().try_into().unwrap(),
        body: Some(std::array::from_fn(|k| row[GENES + k] as f64)),
        generation: row[ROW - 1] as i32,
        success: 0.0,
    };
    numbers.chunks_exact(ROW).map(creature).collect()
}

pub fn save(path: &Path, stock: &[Creature]) -> io::Result<()> {
    std::fs::write(path, to_bytes(stock))
}

pub fn load(path: &Path) -> io::Result<Vec<Creature>> {
    let bytes = std::fs::read(path)?;
    let numbers: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    Ok(from_numbers(&numbers))
}
