//! How the network's answers change with its weights: one tick backwards, memory included.
//!
//! Most weights belong to facts, and each fact is told of many places in many ticks. So one tick only
//! notes what each place asks of its hidden units (`Asked`), and the facts get their share when a
//! whole stretch has been gone through, one row of weights after the other.

use crate::brain::genome::*;
use crate::brain::math::{add_scaled, blend, dots, gather, squash, Turned};
use crate::brain::network::{action, Thought, SHARP};
use crate::brain::packed::Packed;
use crate::constants::*;

/// How the loss changes with the hidden units of everything that was looked at, tick by tick from the
/// last to the first: each place on offer, each tile near by, and what they all have in common.
#[derive(Default)]
pub struct Asked {
    each: Vec<[f32; HIDDEN]>,
    /// What memory held in each tick, and the row of `each` that it goes with.
    memory: Vec<([f32; MEMORY], u16)>,
}

impl Asked {
    /// Gives every fact and all of memory their share.
    pub fn share(&mut self, turned: &Turned, grad: &mut [f32]) {
        let (facts, rest) = grad.split_at_mut((PLACE + SELF) * HIDDEN);
        turned.add(facts, &self.each);
        let mut some = Vec::with_capacity(self.memory.len());
        for (m, row) in rest.as_chunks_mut::<HIDDEN>().0[..MEMORY].iter_mut().enumerate() {
            some.clear();
            some.extend(self.memory.iter().map(|(memory, which)| (*which, memory[m])));
            gather(row, self.each.as_flattened(), &some);
        }
        self.each.clear();
        self.memory.clear();
    }
}

/// The facts of these ticks turned around, given from the last to the first, as `Asked` counts them.
pub fn turn<'a, I>(ticks: impl Fn() -> I) -> Turned
where
    I: Iterator<Item = &'a Packed>,
{
    let lists = || {
        let mut n = 0;
        ticks().flat_map(move |told| {
            let places = (0..PLACES).filter(|&q| told.offers(q)).map(|q| told.place(q));
            let all = places.chain((0..told.tiles()).map(|k| told.near(k)));
            let first = n;
            n += (told.places() + told.tiles() + 1) as u16;
            let me = (n - 1, PLACE, told.me());
            all.zip(first..).map(|(facts, which)| (which, 0, facts)).chain([me])
        })
    };
    Turned::of(PLACE + SELF, lists)
}

/// The same for one tick alone, everything added to `grad`.
pub fn backward(
    g: &[f32; GENES],
    (senses, memory, thought): (&Packed, &[f32; MEMORY], &Thought),
    d_logits: &[f32; CHOICES],
    d_after: &[f32; MEMORY],
    grad: &mut [f32],
) -> [f32; MEMORY] {
    let mut asked = Asked::default();
    let tick = (senses, memory, thought);
    let d_before = through(g, tick, d_logits, d_after, grad, &mut asked);
    asked.share(&turn(|| std::iter::once(senses)), grad);
    d_before
}

/// One tick backwards. `d_logits` and `d_after` say how the loss changes with the preferences for
/// each act and with the memory after the tick. Adds to `grad` and to `asked`, and returns how the
/// loss changes with the memory before it.
pub fn through(
    g: &[f32; GENES],
    (senses, memory, thought): (&Packed, &[f32; MEMORY], &Thought),
    d_logits: &[f32; CHOICES],
    d_after: &[f32; MEMORY],
    grad: &mut [f32],
    asked: &mut Asked,
) -> [f32; MEMORY] {
    // Of a known size, so that nothing has to be checked on the way.
    let grad: &mut [f32; GENES] = grad.try_into().unwrap();
    let here = &thought.hidden[0];
    let mut d_here = [0.0; HIDDEN];
    let mut d_before = [0.0; MEMORY];

    // Through the store: after = keep * before + (1 - keep) * squash(news).
    let (mut news, mut d_news) = ([0.0; MEMORY], [0.0; MEMORY]);
    blend(&mut news, g[STORE..KEEP].as_chunks().0, here);
    for m in 0..MEMORY {
        let news = news[m];
        let share = keep(g[KEEP + m]);
        d_before[m] = d_after[m] * share;
        d_news[m] = d_after[m] * (1.0 - share) / (1.0 + news.abs()).powi(2);
        let gene = g[KEEP + m];
        let slope = if gene > -2.0 { 1.2 * (1.0 - share) } else { 0.0 };
        grad[KEEP + m] += d_after[m] * (memory[m] - squash(news)) * slope;
    }
    dots(&mut d_here, &g[STORE..KEEP], &d_news);
    for (row, &x) in grad[STORE..KEEP].as_chunks_mut::<MEMORY>().0.iter_mut().zip(here) {
        add_scaled(row, x, &d_news);
    }

    // Through the acts done on the spot.
    let d_acts: [f32; SPOT] = std::array::from_fn(|a| SHARP * d_logits[action(a)]);
    add_scaled(&mut grad[ACT_BIAS..ACT_BIAS + SPOT], 1.0, &d_acts);
    dots(&mut d_here, &g[ACT..ACT_BIAS], &d_acts);
    for (row, &x) in grad[ACT..ACT_BIAS].as_chunks_mut::<SPOT>().0.iter_mut().zip(here) {
        add_scaled(row, x, &d_acts);
    }

    // Through the hidden units of each place.
    let mut d_shared = [0.0; HIDDEN];
    let step_row: &[f32; HIDDEN] = g[STEP..STORE].try_into().unwrap();
    for q in (0..PLACES).filter(|&q| senses.offers(q)) {
        let h = &thought.hidden[q];
        let mut d = d_here;
        if q > 0 {
            let step = SHARP * d_logits[q];
            d = step_row.map(|w| step * w);
            add_scaled(&mut grad[STEP..STORE], step, h);
        }
        for k in 0..HIDDEN {
            d[k] *= (1.0 - h[k].abs()).powi(2);
            d_shared[k] += d[k];
        }
        asked.each.push(d);
    }
    for (k, h) in thought.near.iter().enumerate().take(senses.tiles()) {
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
        asked.each.push(d);
    }
    asked.memory.push((*memory, asked.each.len() as u16));
    asked.each.push(d_shared);
    let from = SENSE + (PLACE + SELF) * HIDDEN;
    dots(&mut d_before, &g[from..from + MEMORY * HIDDEN], &d_shared);
    d_before
}
