//! What kind of world to make.

pub use crate::constants::*;

#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    /// One of SHAPES.
    pub shape: usize,
    /// Foragers to begin with. Without births there are always this many.
    pub founders: usize,
    /// The parts that are switched on, as bits: BIRTHS, AGEING and so on.
    pub parts: u32,
    /// Parents are drawn by lot instead of by success: the control for what selection does.
    pub lottery: bool,
}

impl Settings {
    #[inline(always)]
    pub fn has(&self, part: u32) -> bool {
        self.parts & part != 0
    }
}
