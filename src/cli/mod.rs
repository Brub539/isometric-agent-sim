//! What the command line can do, one file for each command.

pub mod breed;
pub mod exam;
pub mod habits;
pub mod page;
pub mod skills;
pub mod speed;
pub mod train;

use isosim_engine::settings::*;

pub type Done = Result<(), Box<dyn std::error::Error>>;

pub const ALL: u32 = (1 << PARTS.len()) - 1;

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// Standard error of a mean.
pub fn error(v: &[f64]) -> f64 {
    let m = mean(v);
    let squares: f64 = v.iter().map(|x| (x - m).powi(2)).sum();
    (squares / (v.len() * v.len().saturating_sub(1)).max(1) as f64).sqrt()
}
