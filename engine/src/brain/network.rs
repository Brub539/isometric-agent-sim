//! The network a brain is born with. The same hidden units look at each of the nine places in turn, so what is learned
//! about one direction holds for all; memory feeds back into them.

use super::genome::*;
use crate::agent::senses::Senses;
use crate::constants::*;
use crate::rng::Rng;

/// Softsign: between -1 and 1, and never quite flat.
#[inline(always)]
pub fn squash(v: f32) -> f32 {
    v / (1.0 + v.abs())
}

/// What went through the network in one tick.
#[derive(Clone)]
pub struct Thought {
    /// Hidden units for each place.
    pub hidden: [[f32; HIDDEN]; PLACES],
    pub logits: [f32; N_ACTIONS],
}

impl Default for Thought {
    fn default() -> Self {
        Thought { hidden: [[0.0; HIDDEN]; PLACES], logits: [0.0; N_ACTIONS] }
    }
}

#[inline(always)]
fn add(sum: &mut [f32; HIDDEN], g: &[f32; GENES], row: usize, x: f32) {
    let at = SENSE + row * HIDDEN;
    let weights: &[f32; HIDDEN] = g[at..at + HIDDEN].try_into().unwrap();
    for k in 0..HIDDEN {
        sum[k] += x * weights[k];
    }
}

pub fn think(g: &[f32; GENES], s: &Senses, memory: &[f32; MEMORY], out: &mut Thought) {
    let mut shared = [0.0; HIDDEN];
    for (k, &x) in s.me.iter().enumerate().filter(|(_, &x)| x != 0.0) {
        add(&mut shared, g, PLACE + k, x);
    }
    for (k, &x) in memory.iter().enumerate() {
        add(&mut shared, g, PLACE + SELF + k, x);
    }
    for (place, hidden) in s.places.iter().zip(&mut out.hidden) {
        let mut sum = shared;
        for (k, &x) in place.iter().enumerate().filter(|(_, &x)| x != 0.0) {
            add(&mut sum, g, k, x);
        }
        *hidden = sum.map(squash);
    }
    out.logits = [0.0; N_ACTIONS];
    for q in 1..PLACES {
        let h = &out.hidden[q];
        out.logits[q] = (0..HIDDEN).map(|k| h[k] * g[STEP + k]).sum::<f32>() * SHARP;
    }
    for a in 0..SPOT {
        let sum: f32 = (0..HIDDEN).map(|k| out.hidden[0][k] * g[ACT + k * SPOT + a]).sum();
        out.logits[action(a)] = (sum + g[ACT_BIAS + a]) * SHARP;
    }
}

/// How strongly the network holds to what it prefers.
pub const SHARP: f32 = 2.0;

/// The act that column a of the table of acts stands for.
#[inline(always)]
pub fn action(a: usize) -> usize {
    if a == 0 { 0 } else { a + 8 }
}

/// What memory holds after this tick: some of what it held, and some of what the hidden units say.
pub fn store(g: &[f32; GENES], memory: &[f32; MEMORY], here: &[f32; HIDDEN]) -> [f32; MEMORY] {
    let mut news = [0.0; MEMORY];
    for (k, &h) in here.iter().enumerate() {
        let row = &g[STORE + k * MEMORY..STORE + (k + 1) * MEMORY];
        for m in 0..MEMORY {
            news[m] += h * row[m];
        }
    }
    std::array::from_fn(|m| {
        let keep = keep(g[KEEP + m]);
        keep * memory[m] + (1.0 - keep) * squash(news[m])
    })
}

/// The odds of each act that can be done.
pub fn odds(logits: &[f32; N_ACTIONS], can: &[bool; N_ACTIONS]) -> [f32; N_ACTIONS] {
    let top = (0..N_ACTIONS).filter(|&a| can[a]).fold(f32::MIN, |m, a| m.max(logits[a]));
    let mut p = std::array::from_fn(|a| if can[a] { (logits[a] - top).exp() } else { 0.0 });
    let sum: f32 = p.iter().sum();
    p.iter_mut().for_each(|v| *v /= sum);
    p
}

/// Draws an act, and says what its odds were.
pub fn sample(logits: &[f32; N_ACTIONS], can: &[bool; N_ACTIONS], dice: &mut Rng) -> (u8, f32) {
    let p = odds(logits, can);
    let mut mark = dice.unit() as f32;
    for (a, v) in p.iter().enumerate() {
        mark -= v;
        if mark < 0.0 {
            return (a as u8, *v);
        }
    }
    (REST, p[REST as usize])
}
