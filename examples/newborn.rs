//! newborn: writes the genes of a brain that has learned nothing. OUT
use isosim_engine::brain::genome::random;
use isosim_engine::rng::Rng;
fn main() {
    let genes = random(&mut Rng::from_seed(1));
    let bytes: Vec<u8> = genes.iter().flat_map(|g| g.to_le_bytes()).collect();
    std::fs::write(std::env::args().nth(1).unwrap(), bytes).unwrap();
}
