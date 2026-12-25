//! How the network's answers change with its weights: one tick backwards, memory included.

use crate::agent::senses::Senses;
use crate::brain::genome::*;
use crate::brain::network::{action, squash, Thought, SHARP};
use crate::constants::*;

/// Adds x times each of `d` to a row of weights of the hidden units.
#[inline(always)]
fn credit(grad: &mut [f32], row: usize, x: f32, d: &[f32; HIDDEN]) {
    let at = SENSE + row * HIDDEN;
    for (g, d) in grad[at..at + HIDDEN].iter_mut().zip(d) {
        *g += x * d;
    }
}

/// One tick backwards. `d_logits` and `d_after` say how the loss changes with the preferences for each act and with
/// the memory after the tick. Adds to `grad`, and returns how the loss changes with the memory before it.
pub fn backward(
    g: &[f32; GENES],
    (senses, memory, thought): (&Senses, &[f32; MEMORY], &Thought),
    d_logits: &[f32; N_ACTIONS],
    d_after: &[f32; MEMORY],
    grad: &mut [f32],
) -> [f32; MEMORY] {
    let here = &thought.hidden[0];
    let mut d_here = [0.0; HIDDEN];
    let mut d_before = [0.0; MEMORY];

    // Through the store: after = keep * before + (1 - keep) * squash(news).
    let mut d_news = [0.0; MEMORY];
    for m in 0..MEMORY {
        let news: f32 = (0..HIDDEN).map(|k| here[k] * g[STORE + k * MEMORY + m]).sum();
        let share = keep(g[KEEP + m]);
        d_before[m] = d_after[m] * share;
        d_news[m] = d_after[m] * (1.0 - share) / (1.0 + news.abs()).powi(2);
        let gene = g[KEEP + m];
        let slope = if gene > -2.0 { 1.2 * (1.0 - share) } else { 0.0 };
        grad[KEEP + m] += d_after[m] * (memory[m] - squash(news)) * slope;
    }
    for k in 0..HIDDEN {
        for m in 0..MEMORY {
            d_here[k] += g[STORE + k * MEMORY + m] * d_news[m];
            grad[STORE + k * MEMORY + m] += here[k] * d_news[m];
        }
    }

    // Through the acts done on the spot.
    for a in 0..SPOT {
        let d = SHARP * d_logits[action(a)];
        grad[ACT_BIAS + a] += d;
        for k in 0..HIDDEN {
            d_here[k] += d * g[ACT + k * SPOT + a];
            grad[ACT + k * SPOT + a] += d * here[k];
        }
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
    for (f, &x) in senses.me.iter().enumerate().filter(|(_, &x)| x != 0.0) {
        credit(grad, PLACE + f, x, &d_shared);
    }
    for (m, &x) in memory.iter().enumerate() {
        let row = PLACE + SELF + m;
        credit(grad, row, x, &d_shared);
        let at = SENSE + row * HIDDEN;
        d_before[m] += g[at..at + HIDDEN].iter().zip(&d_shared).map(|(w, d)| w * d).sum::<f32>();
    }
    d_before
}
