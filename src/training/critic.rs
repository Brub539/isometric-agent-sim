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

/// The same without the zeros: which input, and how strong.
pub type Packed = [(u16, f32)];

pub fn view(s: &Senses, memory: &[f32; MEMORY], truth: &Truth) -> Vec<(u16, f32)> {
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
    let there = v.iter().enumerate().filter(|(_, &x)| x != 0.0);
    there.map(|(k, &x)| (k as u16, x)).collect()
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

/// One layer: sums of the inputs times weights, plus a bias, squashed. The bias is the row after
/// the last input.
fn layer(w: &[f32], inputs: usize, x: impl Iterator<Item = (usize, f32)>) -> [f32; UNITS] {
    let mut out: [f32; UNITS] = w[inputs * UNITS..(inputs + 1) * UNITS].try_into().unwrap();
    for (k, x) in x {
        add_scaled(&mut out, x, &w[k * UNITS..(k + 1) * UNITS]);
    }
    out.map(squash)
}

fn think(w: &[f32], x: &Packed) -> ([f32; UNITS], [f32; UNITS], [f32; VIEWS]) {
    let first = layer(&w[..SECOND], VIEW, x.iter().map(|&(k, x)| (k as usize, x)));
    let second = layer(&w[SECOND..LAST], UNITS, first.iter().copied().enumerate());
    let value = std::array::from_fn(|v| {
        let row = &w[LAST + v * ANSWER..LAST + (v + 1) * ANSWER];
        dot(&second, &row[..UNITS]) + row[UNITS]
    });
    (first, second, value)
}

pub fn value(w: &[f32], x: &Packed) -> [f32; VIEWS] {
    think(w, x).2
}

/// Adds the gradient of half the squared error of so many answers to `grad`. All of them go through
/// one row of weights before the next, so that a row is fetched and put back once. `far` says
/// whether the far answer counts too.
pub fn learn(
    w: &[f32],
    views: &[&Packed],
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
        (first[t], second[t], value) = think(w, views[t]);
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
    dense(&mut grad[SECOND..LAST], &first, &d_second);
    for t in 0..n {
        let mut credit =
            |k: usize, x: f32| add_scaled(&mut grad[k * UNITS..(k + 1) * UNITS], x, &d_first[t]);
        views[t].iter().for_each(|&(k, x)| credit(k as usize, x));
        credit(VIEW, 1.0);
    }
}

/// Adds every input times every d to the rows of the second layer, a row at a time, so that each is
/// fetched and put back once. The last row is the bias.
fn dense(rows: &mut [f32], inputs: &[[f32; UNITS]], d: &[[f32; UNITS]]) {
    for (j, row) in rows.chunks_exact_mut(UNITS).enumerate() {
        let mut sum: [f32; UNITS] = (&*row).try_into().unwrap();
        for (x, d) in inputs.iter().zip(d) {
            add_scaled(&mut sum, if j < UNITS { x[j] } else { 1.0 }, d);
        }
        row.copy_from_slice(&sum);
    }
}
