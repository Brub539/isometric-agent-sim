//! The judge used in training only: from what a brain senses and remembers, how much reward is
//! still to come.

use super::ppo::STRETCH;
use super::truth::{Truth, TRUTH};
use crate::agent::senses::Senses;
use crate::brain::genome::MEMORY;
use crate::brain::math::{add_scaled, blend, dot, dots, gather, pick, squash, Turned};
use crate::constants::*;
use crate::rng::Rng;

/// The tile underfoot, the strongest of each sense around it, the body, memory, and the truth.
const KNOWN: usize = 2 * PLACE + SELF + MEMORY;
pub const VIEW: usize = KNOWN + TRUTH;
const UNITS: usize = crate::brain::genome::asked(option_env!("UNITS"), 64);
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
    // As much room as it takes and no more, since many are kept.
    let there = v.iter().map(|&x| (x != 0.0) as u32).sum::<u32>();
    let mut found = Vec::with_capacity(there as usize);
    pick(&v, 0, &mut found);
    found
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

fn think(w: &[f32], x: &Packed) -> ([f32; UNITS], [f32; UNITS], [f32; VIEWS]) {
    // The bias of a layer is the row after its last input.
    let row = |at: usize| -> [f32; UNITS] { w[at..at + UNITS].try_into().unwrap() };
    let (mut first, mut second) = (row(VIEW * UNITS), row(SECOND + UNITS * UNITS));
    gather(&mut first, &w[..SECOND], x);
    let first = first.map(squash);
    blend(&mut second, w[SECOND..LAST].as_chunks().0, &first);
    let second = second.map(squash);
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
/// whether the far answer counts too, and `turned` holds the same views turned around.
pub fn learn(
    w: &[f32],
    (views, turned): (&[&Packed], &Turned),
    aims: &[[f32; VIEWS]],
    (share, far): (f32, bool),
    grad: &mut [f32],
) {
    let n = views.len();
    debug_assert!(n <= STRETCH);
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
        dots(&mut d_first[t], &w[SECOND..SECOND + UNITS * UNITS], &d_second[t]);
        for j in 0..UNITS {
            d_first[t][j] *= (1.0 - first[t][j].abs()).powi(2);
        }
    }
    dense(&mut grad[SECOND..LAST], &first, &d_second);
    turned.add(&mut grad[..VIEW * UNITS], &d_first);
    let bias: &mut [f32; UNITS] = (&mut grad[VIEW * UNITS..SECOND]).try_into().unwrap();
    blend(bias, &d_first, &[1.0; STRETCH]);
}

/// So many views turned around, as `learn` wants them.
pub fn turn(views: &[&Packed]) -> Turned {
    let lists = || views.iter().enumerate().map(|(t, view)| (t as u16, 0, *view));
    Turned::of(VIEW, lists)
}

/// Adds every input times every d to the rows of the second layer, a row at a time, so that each is
/// fetched and put back once. The last row is the bias.
fn dense(rows: &mut [f32], inputs: &[[f32; UNITS]], d: &[[f32; UNITS]]) {
    for (j, row) in rows.as_chunks_mut::<UNITS>().0.iter_mut().enumerate() {
        let mut sum = *row;
        let mut xs = [1.0; STRETCH];
        if j < UNITS {
            xs.iter_mut().zip(inputs).for_each(|(x, input)| *x = input[j]);
        }
        blend(&mut sum, d, &xs[..d.len()]);
        *row = sum;
    }
}
