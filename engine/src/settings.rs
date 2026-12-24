//! Constants (generated from isosim/settings.py) and one kind of world.

pub use crate::constants::*;

#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    pub shape: u8,
    pub slots: usize,
    pub food: usize,
    pub regrow: f64,
    pub animals: usize,
    /// The parts that are switched on, as bits: BIRTHS, SEXES and so on.
    pub parts: u32,
    pub selection: u8,
    pub crossover: u8,
    pub mutation: u8,
}

impl Settings {
    #[inline(always)]
    pub fn has(&self, part: u32) -> bool {
        self.parts & part != 0
    }
}
