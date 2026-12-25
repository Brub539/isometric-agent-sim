//! Learning from reward within one life. A small layer on top of the inborn network, all zeros at birth, learns how
//! much better than usual things turn out after each act. What it has learned is added to the inborn preferences,
//! so that certainty at birth cannot keep a brain from changing its mind.
//!
//! An actor and a critic, both linear, with eligibility traces (after Barto, Sutton and Anderson 1983). The critic
//! guesses how much comfort is still to come; its mistakes teach both.

use super::genome::HIDDEN;
use super::network::Thought;
use crate::agent::senses::Senses;
use crate::constants::*;

/// Hidden units and raw senses of a place.
pub const FEATURES: usize = HIDDEN + PLACE;
/// What the critic looks at: the hidden units for the tile underfoot, and the body.
const VIEW: usize = HIDDEN + SELF;
/// A step (one row for all eight directions), then the acts done on the spot.
const ROWS: usize = 1 + N_ACTIONS - 8;
/// How loudly hidden units speak next to raw senses.
const HIDDEN_SHARE: f32 = 0.25;
/// What comfort one tick later is worth, and how fast credit fades.
const GAMMA: f32 = 0.98;
const FADE: f32 = 0.5;
const CRITIC_RATE: f32 = 0.05;
/// Share of the way that one look at a mother's act takes a child towards doing the same.
const COPYING: f32 = 0.02;

pub type Features = [f32; FEATURES];

/// The context of an act: the place it is about.
pub fn features(thought: &Thought, senses: &Senses, action: usize) -> Features {
    let q = if (1..=8).contains(&action) { action } else { 0 };
    let mut out = [0.0; FEATURES];
    for k in 0..HIDDEN {
        out[k] = HIDDEN_SHARE * thought.hidden[q][k];
    }
    out[HIDDEN..].copy_from_slice(&senses.places[q]);
    out
}

fn row(action: usize) -> usize {
    match action {
        0 => 1,
        1..=8 => 0,
        a => a - 7,
    }
}

fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut lanes = [0.0; 8];
    for k in 0..N {
        lanes[k % 8] += a[k] * b[k];
    }
    lanes.iter().sum()
}

#[derive(Clone)]
pub struct Learner {
    weights: [Features; ROWS],
    traces: [Features; ROWS],
    /// How often each input was there when each act was tried.
    tried: [Features; ROWS],
    chosen: Features,
    act: usize,
    guess: f32,
    critic: [f32; VIEW],
    view: [f32; VIEW],
    /// What the critic expects from here on.
    pub value: f32,
    /// By how much it was wrong about the last tick.
    pub error: f32,
    /// Mean square of its errors so far, so that no error needs a unit.
    usual: f32,
}

impl Default for Learner {
    fn default() -> Self {
        Learner {
            weights: [[0.0; FEATURES]; ROWS],
            traces: [[0.0; FEATURES]; ROWS],
            tried: [[0.0; FEATURES]; ROWS],
            chosen: [0.0; FEATURES],
            act: 0,
            guess: 0.0,
            critic: [0.0; VIEW],
            view: [0.0; VIEW],
            value: 0.0,
            error: 0.0,
            usual: 0.0,
        }
    }
}

impl Learner {
    /// The learned advantage of an act in this context.
    pub fn advantage(&self, action: usize, x: &Features) -> f32 {
        dot(&self.weights[row(action)], x)
    }

    /// How little is known of an act in this context: high for something never tried, falling as it is tried.
    pub fn novelty(&self, action: usize, x: &Features) -> f32 {
        let tried = &self.tried[row(action)];
        (HIDDEN..FEATURES).map(|k| x[k] * x[k] / (1.0 + tried[k])).sum::<f32>().sqrt()
    }

    /// Takes in the reward for the last act, now that it is known where that led.
    pub fn learn(&mut self, reward: f32, thought: &Thought, senses: &Senses, rate: f32) {
        let mut view = [0.0; VIEW];
        for k in 0..HIDDEN {
            view[k] = HIDDEN_SHARE * thought.hidden[0][k];
        }
        view[HIDDEN..].copy_from_slice(&senses.me);
        let value = dot(&self.critic, &view);
        self.error = reward + GAMMA * value - self.value;
        let step = CRITIC_RATE * self.error / (1.0 + dot(&self.view, &self.view));
        for k in 0..VIEW {
            self.critic[k] += step * self.view[k];
        }
        (self.view, self.value) = (view, value);
        self.credit(rate);
    }

    fn credit(&mut self, rate: f32) {
        self.usual += 0.01 * (self.error * self.error - self.usual);
        let error = (self.error / (self.usual + 1e-6).sqrt()).clamp(-5.0, 5.0);
        let step = rate / (1.0 + dot(&self.chosen, &self.chosen));
        for (weights, traces) in self.weights.iter_mut().zip(&mut self.traces) {
            for k in 0..FEATURES {
                weights[k] += step * error * traces[k];
                traces[k] *= FADE;
            }
        }
        for k in 0..FEATURES {
            self.weights[self.act][k] -= step * self.guess * self.chosen[k];
        }
    }

    /// Remembers what was done and where, for when the outcome is known.
    pub fn chose(&mut self, action: usize, x: &Features) {
        self.guess = self.advantage(action, x);
        self.act = row(action);
        self.chosen = *x;
        for k in 0..FEATURES {
            self.traces[self.act][k] += x[k];
            self.tried[self.act][k] += x[k] * x[k];
        }
    }

    /// Leans towards doing this in this context.
    pub fn copy(&mut self, action: usize, x: &Features) {
        let gap = 0.2 - self.advantage(action, x);
        let step = COPYING * gap / (0.1 + dot(x, x));
        for k in 0..FEATURES {
            self.weights[row(action)][k] += step * x[k];
        }
    }
}
