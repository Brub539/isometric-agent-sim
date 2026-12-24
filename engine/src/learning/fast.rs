//! Learning from reward within one life. A small layer on top of the inborn network, all zeros at birth, learns the
//! advantage of each act: how much better than expected things turn out after it. What it has learned is added to
//! the inborn preferences, so certainty at birth cannot keep a brain from changing its mind.
//!
//! The rule is a normalised delta rule on the errors of the critic, with eligibility traces (after Barto, Sutton and
//! Anderson 1983). Its fixed point is the generalised advantage estimate of every act in every context.

use super::genome::HIDDEN;
use super::simd::dot;
use crate::settings::*;

/// Hidden units and raw senses of a place, padded to whole registers.
pub const FEATURES: usize = 80;
/// A step (one row for all eight directions), then the acts done on the spot.
const ROWS: usize = 1 + N_ACTIONS - 8;
/// How loudly hidden units speak next to raw senses.
const HIDDEN_SHARE: f32 = 0.25;

pub type Features = [f32; FEATURES];

pub fn features(hidden: &[f32; HIDDEN], place: &[f32; PLACE]) -> Features {
    let mut out = [0.0; FEATURES];
    for k in 0..HIDDEN {
        out[k] = HIDDEN_SHARE * hidden[k];
    }
    out[HIDDEN..HIDDEN + PLACE].copy_from_slice(place);
    out
}

fn row(action: usize) -> usize {
    match action {
        0 => 1,
        1..=8 => 0,
        a => a - 7,
    }
}

#[derive(Clone)]
pub struct FastHead {
    weights: [Features; ROWS],
    traces: [Features; ROWS],
    /// How often each input was there when each act was tried.
    tried: [Features; ROWS],
    chosen: Features,
    act: usize,
    guess: f32,
    /// Mean square of the critic's errors so far, so that no error needs a unit.
    usual: f32,
}

impl Default for FastHead {
    fn default() -> Self {
        FastHead { weights: [[0.0; FEATURES]; ROWS], traces: [[0.0; FEATURES]; ROWS], tried: [[0.0; FEATURES]; ROWS], chosen: [0.0; FEATURES], act: 0, guess: 0.0, usual: 0.0 }
    }
}

impl FastHead {
    /// The learned advantage of an act in this context.
    pub fn advantage(&self, action: usize, x: &Features) -> f32 {
        dot(&self.weights[row(action)], x)
    }

    /// How little is known of an act in this context: 1 for something never tried, falling as it is tried.
    pub fn novelty(&self, action: usize, x: &Features) -> f32 {
        x[HIDDEN..].iter().zip(&self.tried[row(action)][HIDDEN..]).map(|(x, n)| x * x / (1.0 + n)).sum::<f32>().sqrt()
    }

    /// Remembers what was done and where, for when the outcome is known.
    pub fn chose(&mut self, action: usize, x: &Features, fade: f32) {
        self.traces.as_flattened_mut().iter_mut().for_each(|z| *z *= fade);
        self.guess = self.advantage(action, x);
        self.act = row(action);
        self.chosen = *x;
        self.traces[self.act].iter_mut().zip(x).for_each(|(z, x)| *z += x);
        self.tried[self.act].iter_mut().zip(x).for_each(|(n, x)| *n += x * x);
    }

    /// The critic was off by `error` after the last act.
    pub fn learn(&mut self, error: f32, rate: f32) {
        self.usual += 0.01 * (error * error - self.usual);
        let error = (error / (self.usual + 1e-6).sqrt()).clamp(-5.0, 5.0);
        let step = rate / (1.0 + dot(&self.chosen, &self.chosen));
        for (w, z) in self.weights.as_flattened_mut().iter_mut().zip(self.traces.as_flattened()) {
            *w += step * error * z;
        }
        for (w, x) in self.weights[self.act].iter_mut().zip(&self.chosen) {
            *w -= step * self.guess * x;
        }
    }
}
