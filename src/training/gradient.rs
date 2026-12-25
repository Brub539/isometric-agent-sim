//! How the network's answers change with its weights: one tick backwards, memory included.

use crate::agent::senses::Senses;
use crate::brain::genome::*;
use crate::brain::math::{add_scaled, dot, squash};
use crate::brain::network::{action, Thought, SHARP};
use crate::constants::*;

/// Adds x times each of `d` to a row of weights of the hidden units.
#[inline(always)]
fn credit(grad: &mut [f32], row: usize, x: f32, d: &[f32; HIDDEN]) {
    let at = SENSE + row * HIDDEN;
    add_scaled(&mut grad[at..at + HIDDEN], x, d);
}

/// One tick backwards. `d_logits` and `d_after` say how the loss changes with the preferences for
/// each act and with the memory after the tick. Adds to `grad`, and returns how the loss changes
/// with the memory before it.
pub fn backward(
    g: &[f32; GENES],
    (senses, memory, thought): (&Senses, &[f32; MEMORY], &Thought),
    d_logits: &[f32; CHOICES],
    d_after: &[f32; MEMORY],
    grad: &mut [f32],
) -> [f32; MEMORY] {
    let here = &thought.hidden[0];
    let mut d_here = [0.0; HIDDEN];
    let mut d_before = [0.0; MEMORY];

    // Through the store: after = keep * before + (1 - keep) * squash(news).
    let (mut news, mut d_news) = ([0.0; MEMORY], [0.0; MEMORY]);
    for k in 0..HIDDEN {
        add_scaled(&mut news, here[k], &g[STORE + k * MEMORY..STORE + (k + 1) * MEMORY]);
    }
    for m in 0..MEMORY {
        let news = news[m];
        let share = keep(g[KEEP + m]);
        d_before[m] = d_after[m] * share;
        d_news[m] = d_after[m] * (1.0 - share) / (1.0 + news.abs()).powi(2);
        let gene = g[KEEP + m];
        let slope = if gene > -2.0 { 1.2 * (1.0 - share) } else { 0.0 };
        grad[KEEP + m] += d_after[m] * (memory[m] - squash(news)) * slope;
    }
    for k in 0..HIDDEN {
        let row = STORE + k * MEMORY..STORE + (k + 1) * MEMORY;
        d_here[k] += dot(&g[row.clone()], &d_news);
        add_scaled(&mut grad[row], here[k], &d_news);
    }

    // Through the acts done on the spot.
    let d_acts: [f32; SPOT] = std::array::from_fn(|a| SHARP * d_logits[action(a)]);
    add_scaled(&mut grad[ACT_BIAS..ACT_BIAS + SPOT], 1.0, &d_acts);
    for k in 0..HIDDEN {
        let row = ACT + k * SPOT..ACT + (k + 1) * SPOT;
        d_here[k] += dot(&g[row.clone()], &d_acts);
        add_scaled(&mut grad[row], here[k], &d_acts);
    }

    // Through the hidden units of each place.
    let mut d_shared = [0.0; HIDDEN];
    for q in 0..PLACES {
        let h = &thought.hidden[q];
        let mut d = d_here;
        if q > 0 {
            let step = SHARP * d_logits[q];
            if step == 0.0 {
                continue;
            }
            for k in 0..HIDDEN {
                d[k] = step * g[STEP + k];
                grad[STEP + k] += step * h[k];
            }
        }
        for k in 0..HIDDEN {
            d[k] *= (1.0 - h[k].abs()).powi(2);
            d_shared[k] += d[k];
        }
        for (f, &x) in senses.places[q].iter().enumerate().filter(|(_, &x)| x != 0.0) {
            credit(grad, f, x, &d);
        }
    }
    for (k, h) in thought.near.iter().enumerate() {
        let mut d = [0.0; HIDDEN];
        for j in 0..JOBS {
            let want = SHARP * d_logits[job_choice(j, k)];
            if want != 0.0 {
                add_scaled(&mut d, want, &g[PUT + j * HIDDEN..PUT + (j + 1) * HIDDEN]);
                add_scaled(&mut grad[PUT + j * HIDDEN..PUT + (j + 1) * HIDDEN], want, h);
            }
        }
        for k in 0..HIDDEN {
            d[k] *= (1.0 - h[k].abs()).powi(2);
            d_shared[k] += d[k];
        }
        let place = &senses.near[k].place;
        for (f, &x) in place.iter().enumerate().filter(|(_, &x)| x != 0.0) {
            credit(grad, f, x, &d);
        }
    }
    for (f, &x) in senses.me.iter().enumerate().filter(|(_, &x)| x != 0.0) {
        credit(grad, PLACE + f, x, &d_shared);
    }
    for (m, &x) in memory.iter().enumerate() {
        let row = PLACE + SELF + m;
        credit(grad, row, x, &d_shared);
        let at = SENSE + row * HIDDEN;
        d_before[m] += dot(&g[at..at + HIDDEN], &d_shared);
    }
    d_before
}
