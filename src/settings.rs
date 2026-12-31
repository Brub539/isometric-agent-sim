//! What kind of world to make.

pub use crate::constants::*;

#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    /// About how many people land.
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

/// Only while trying things out.
pub fn knob(name: &'static str, usual: f64) -> f64 {
    static ALL: std::sync::OnceLock<std::collections::HashMap<String, f64>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| std::env::vars().filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect());
    all.get(name).copied().unwrap_or(usual)
}
