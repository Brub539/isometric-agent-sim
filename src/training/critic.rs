//! The judge used in training only: from what a brain senses and remembers, how much reward is
//! still to come.

use crate::agent::senses::Senses;
use crate::brain::genome::MEMORY;
use crate::brain::math::{add_scaled, dot, squash};
use crate::constants::*;
use crate::rng::Rng;

/// The tile underfoot, the strongest of each sense around it, the body, and memory.
pub const VIEW: usize = 2 * PLACE + SELF + MEMORY;
const UNITS: usize = 64;
const SECOND: usize = (VIEW + 1) * UNITS;
const LAST: usize = SECOND + (UNITS + 1) * UNITS;
pub const SIZE: usize = LAST + UNITS + 1;

pub type View = [f32; VIEW];

pub fn view(s: &Senses, memory: &[f32; MEMORY]) -> View {
    let mut v = [0.0; VIEW];
    v[..PLACE].copy_from_slice(&s.places[0]);
    for place in &s.places[1..] {
        for k in 0..PLACE {
            v[PLACE + k] = v[PLACE + k].max(place[k]);
        }
    }
    v[2 * PLACE..2 * PLACE + SELF].copy_from_slice(&s.me);
    v[2 * PLACE + SELF..].copy_from_slice(memory);
    v
}

pub fn begin(dice: &mut Rng) -> Vec<f32> {
    let scale = |k: usize| {
        if k < SECOND {
            0.12
        } else if k < LAST {
            0.17
        } else {
            0.02
        }
    };
    (0..SIZE).map(|k| scale(k) * dice.normal() as f32).collect()
}

/// One layer: sums of the inputs times weights, plus a bias, squashed.
fn layer(w: &[f32], x: &[f32]) -> [f32; UNITS] {
    let mut out = [0.0; UNITS];
    let bias = x.len() * UNITS;
    out.copy_from_slice(&w[bias..bias + UNITS]);
    for (row, &x) in w.chunks_exact(UNITS).zip(x).filter(|(_, &x)| x != 0.0) {
        add_scaled(&mut out, x, row);
    }
    out.map(squash)
}

fn think(w: &[f32], x: &View) -> ([f32; UNITS], [f32; UNITS], f32) {
    let first = layer(&w[..SECOND], x);
    let second = layer(&w[SECOND..LAST], &first);
    let value = dot(&second, &w[LAST..LAST + UNITS]) + w[SIZE - 1];
    (first, second, value)
}

pub fn value(w: &[f32], x: &View) -> f32 {
    think(w, x).2
}

/// Adds the gradient of half the squared error to `grad`; returns the value.
pub fn learn(w: &[f32], x: &View, aim: f32, share: f32, grad: &mut [f32]) -> f32 {
    let (first, second, value) = think(w, x);
    let d = share * (value - aim);
    grad[SIZE - 1] += d;
    let mut d_second = [0.0; UNITS];
    for k in 0..UNITS {
        grad[LAST + k] += d * second[k];
        d_second[k] = d * w[LAST + k] * (1.0 - second[k].abs()).powi(2);
    }
    let mut d_first = [0.0; UNITS];
    let spread = |at: usize, x: &[f32], d: &[f32; UNITS], grad: &mut [f32]| {
        for (row, &x) in grad[at..].chunks_exact_mut(UNITS).zip(x.iter().chain(&[1.0])) {
            add_scaled(row, x, d);
        }
    };
    spread(SECOND, &first, &d_second, grad);
    for j in 0..UNITS {
        let row = &w[SECOND + j * UNITS..SECOND + (j + 1) * UNITS];
        let sum = dot(row, &d_second);
        d_first[j] = sum * (1.0 - first[j].abs()).powi(2);
    }
    spread(0, x, &d_first, grad);
    value
}
