//! How usual it is what a body feels. Most decisions are made in the same few circumstances, so they
//! decide what a brain becomes, and what is learned in a rare one is washed away or never tried. So
//! a decision counts for more, and options are kept open wider there, the rarer the rarest thing is
//! that was felt. Which things are rare is counted, and nothing here says what to do about them.

use super::island::Moment;
use crate::constants::*;

/// From this on something is felt, and this common it is nothing unusual.
const FELT: f32 = 0.25;
const COMMON: f32 = 0.1;

#[derive(Clone, Default)]
pub struct Usual {
    rounds: f32,
    /// Share of all decisions in which each thing is felt.
    often: Vec<f32>,
}

impl Usual {
    pub fn note<'a>(&mut self, all: impl Iterator<Item = &'a Moment>) {
        let (mut counts, mut n) = (vec![0.0f64; SELF], 0.0f64);
        for m in all {
            n += 1.0;
            let felt = m.scene.told.me().iter().filter(|f| f.1.abs() > FELT);
            felt.for_each(|f| counts[f.0 as usize] += 1.0);
        }
        self.often.resize(SELF, 0.0);
        self.rounds += 1.0;
        let share = (1.0 / self.rounds).max(0.02);
        for (often, count) in self.often.iter_mut().zip(counts) {
            *often += share * ((count / n.max(1.0)) as f32 - *often);
        }
    }

    pub fn weight(&self, m: &Moment, most: f32) -> f32 {
        let felt = m.scene.told.me().iter().filter(|f| f.1.abs() > FELT);
        let rarest = felt.fold(1.0f32, |least, f| least.min(self.often[f.0 as usize]));
        (COMMON / rarest.max(1e-6)).sqrt().clamp(1.0, most)
    }
}
