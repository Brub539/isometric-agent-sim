//! The judge used in training only: from what a brain senses and remembers, how much reward is
//! still to come.

use super::truth::{Truth, TRUTH};
use crate::agent::senses::Senses;
use crate::brain::genome::MEMORY;
use crate::brain::math::{add_scaled, dot, squash};
use crate::constants::*;
use crate::rng::Rng;

/// The tile underfoot, the strongest of each sense around it, the body, memory, and the truth.
const KNOWN: usize = 2 * PLACE + SELF + MEMORY;
pub const VIEW: usize = KNOWN + TRUTH;
const UNITS: usize = 64;
const SECOND: usize = (VIEW + 1) * UNITS;
const LAST: usize = SECOND + (UNITS + 1) * UNITS;
/// How many answers it gives: one looks near, one far.
pub const VIEWS: usize = 2;
/// One row of weights for each answer, with its bias at the end.
const ANSWER: usize = UNITS + 1;
pub const SIZE: usize = LAST + VIEWS * ANSWER;

pub type View = [f32; VIEW];

pub fn view(s: &Senses, memory: &[f32; MEMORY], truth: &Truth) -> View {
    let mut v = [0.0; VIEW];
    v[..PLACE].copy_from_slice(&s.places[0]);
    for place in &s.places[1..] {
        for k in 0..PLACE {
            v[PLACE + k] = v[PLACE + k].max(place[k]);
        }
    }
    v[2 * PLACE..2 * PLACE + SELF].copy_from_slice(&s.me);
    v[2 * PLACE + SELF..KNOWN].copy_from_slice(memory);
    v[KNOWN..].copy_from_slice(truth);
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
    // Whoever is told nothing begins and learns just as if there were no truth to tell.
    let told = KNOWN * UNITS..VIEW * UNITS;
    let first = |k| {
        if told.contains(&k) || k >= LAST + ANSWER {
            0.0
        } else {
            scale(k) * dice.normal() as f32
        }
    };
    (0..SIZE).map(first).collect()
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

fn think(w: &[f32], x: &View) -> ([f32; UNITS], [f32; UNITS], [f32; VIEWS]) {
    let first = layer(&w[..SECOND], x);
    let second = layer(&w[SECOND..LAST], &first);
    let value = std::array::from_fn(|v| {
        let row = &w[LAST + v * ANSWER..LAST + (v + 1) * ANSWER];
        dot(&second, &row[..UNITS]) + row[UNITS]
    });
    (first, second, value)
}

pub fn value(w: &[f32], x: &View) -> [f32; VIEWS] {
    think(w, x).2
}

/// Adds the gradient of half the squared error of so many answers to `grad`. All of them go through
/// one row of weights before the next, so that a row is fetched and put back once. `far` says
/// whether the far answer counts too.
pub fn learn(
    w: &[f32],
    views: &[View],
    aims: &[[f32; VIEWS]],
    (share, far): (f32, bool),
    grad: &mut [f32],
) {
    let n = views.len();
    let mut first = vec![[0.0; UNITS]; n];
    let mut second = vec![[0.0; UNITS]; n];
    let mut d_first = vec![[0.0; UNITS]; n];
    let mut d_second = vec![[0.0; UNITS]; n];
    for t in 0..n {
        let value;
        (first[t], second[t], value) = think(w, &views[t]);
        for v in 0..if far { VIEWS } else { 1 } {
            let (d, row) = (share * (value[v] - aims[t][v]), LAST + v * ANSWER);
            grad[row + UNITS] += d;
            add_scaled(&mut grad[row..row + UNITS], d, &second[t]);
            add_scaled(&mut d_second[t], d, &w[row..row + UNITS]);
        }
        for k in 0..UNITS {
            d_second[t][k] *= (1.0 - second[t][k].abs()).powi(2);
        }
        for j in 0..UNITS {
            let row = &w[SECOND + j * UNITS..SECOND + (j + 1) * UNITS];
            d_first[t][j] = dot(row, &d_second[t]) * (1.0 - first[t][j].abs()).powi(2);
        }
    }
    credit(&mut grad[SECOND..LAST], &first, &d_second);
    credit(&mut grad[..SECOND], views, &d_first);
}

/// Adds every input times every d to the rows of one layer. The last row is the bias.
fn credit<const N: usize>(rows: &mut [f32], inputs: &[[f32; N]], d: &[[f32; UNITS]]) {
    for (j, row) in rows.chunks_exact_mut(UNITS).enumerate() {
        let mut sum: [f32; UNITS] = (&*row).try_into().unwrap();
        for (x, d) in inputs.iter().zip(d) {
            let x = if j < N { x[j] } else { 1.0 };
            if x != 0.0 {
                add_scaled(&mut sum, x, d);
            }
        }
        row.copy_from_slice(&sum);
    }
}
