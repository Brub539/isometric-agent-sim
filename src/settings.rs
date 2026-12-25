//! What kind of world to make.

pub use crate::constants::*;

#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    /// One of SHAPES.
    pub shape: usize,
    /// Foragers to begin with.
    pub founders: usize,
    /// The parts that are switched on, as bits: AGEING, NIGHT and so on.
    pub parts: u32,
}

impl Settings {
    #[inline(always)]
    pub fn has(&self, part: u32) -> bool {
        self.parts & part != 0
    }
}
