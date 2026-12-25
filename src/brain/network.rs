//! The network a brain is born with. The same hidden units look at each place in turn,
//! so what is learned about one holds for all; memory feeds back into them.

use super::genome::*;
use super::math::{add_scaled, dot, squash};
use crate::agent::senses::Senses;
use crate::constants::*;
use crate::rng::Rng;

/// What went through the network in one tick.
#[derive(Clone)]
pub struct Thought {
    /// Hidden units for each place.
    pub hidden: [[f32; HIDDEN]; PLACES],
    pub logits: [f32; CHOICES],
    /// The same hidden units for each of the tiles near by.
    pub near: Vec<[f32; HIDDEN]>,
}

impl Default for Thought {
    fn default() -> Self {
        Thought { hidden: [[0.0; HIDDEN]; PLACES], logits: [0.0; CHOICES], near: vec![] }
    }
}

#[inline(always)]
fn add(sum: &mut [f32; HIDDEN], g: &[f32; GENES], row: usize, x: f32) {
    let at = SENSE + row * HIDDEN;
    add_scaled(sum, x, &g[at..at + HIDDEN]);
}

pub fn think(g: &[f32; GENES], s: &Senses, memory: &[f32; MEMORY], out: &mut Thought) {
    let mut shared = [0.0; HIDDEN];
    for (k, &x) in s.me.iter().enumerate().filter(|(_, &x)| x != 0.0) {
        add(&mut shared, g, PLACE + k, x);
    }
    for (k, &x) in memory.iter().enumerate() {
        add(&mut shared, g, PLACE + SELF + k, x);
    }
    let look = |place: &[f32; PLACE]| {
        let mut sum = shared;
        for (k, &x) in place.iter().enumerate().filter(|(_, &x)| x != 0.0) {
            add(&mut sum, g, k, x);
        }
        sum.map(squash)
    };
    // Nobody can choose a place that is not on offer, so nothing is thought about it.
    let offered = |q: usize| q == 0 || s.goals[q] >= 0;
    for q in 0..PLACES {
        out.hidden[q] = if offered(q) { look(&s.places[q]) } else { [0.0; HIDDEN] };
    }
    out.near.clear();
    out.near.extend(s.near.iter().map(|near| look(&near.place)));
    out.logits = [0.0; CHOICES];
    for q in (1..PLACES).filter(|&q| offered(q)) {
        out.logits[q] = dot(&out.hidden[q], &g[STEP..STEP + HIDDEN]) * SHARP;
    }
    for (k, hidden) in out.near.iter().enumerate() {
        for j in 0..JOBS {
            let row = PUT + j * HIDDEN;
            out.logits[job_choice(j, k)] = dot(hidden, &g[row..row + HIDDEN]) * SHARP - MANY;
        }
    }
    let mut acts: [f32; SPOT] = g[ACT_BIAS..ACT_BIAS + SPOT].try_into().unwrap();
    for (k, &h) in out.hidden[0].iter().enumerate() {
        add_scaled(&mut acts, h, &g[ACT + k * SPOT..ACT + (k + 1) * SPOT]);
    }
    for (a, sum) in acts.iter().enumerate() {
        out.logits[action(a)] = sum * SHARP;
    }
}

/// How strongly the network holds to what it prefers.
pub const SHARP: f32 = 2.0;

/// There are many tiles and one is much like another, so a job on all of them together weighs as much
/// at first as one act on the spot: the logarithm of how many there are, and of how rare acts begin.
pub const MANY: f32 = 5.7;

/// The act that column a of the table of acts stands for.
#[inline(always)]
pub fn action(a: usize) -> usize {
    if a == 0 {
        0
    } else {
        a + WAYS
    }
}

/// What memory holds after this tick: some of what it held, and some of what the hidden units say.
pub fn store(g: &[f32; GENES], memory: &[f32; MEMORY], here: &[f32; HIDDEN]) -> [f32; MEMORY] {
    let mut news = [0.0; MEMORY];
    for (k, &h) in here.iter().enumerate() {
        add_scaled(&mut news, h, &g[STORE + k * MEMORY..STORE + (k + 1) * MEMORY]);
    }
    std::array::from_fn(|m| {
        let keep = keep(g[KEEP + m]);
        keep * memory[m] + (1.0 - keep) * squash(news[m])
    })
}

/// The odds of each act that can be done.
pub fn odds(logits: &[f32; CHOICES], can: &[bool; CHOICES]) -> [f32; CHOICES] {
    let top = (0..CHOICES).filter(|&a| can[a]).fold(f32::MIN, |m, a| m.max(logits[a]));
    let mut p = std::array::from_fn(|a| if can[a] { (logits[a] - top).exp() } else { 0.0 });
    let sum: f32 = p.iter().sum();
    p.iter_mut().for_each(|v| *v /= sum);
    p
}

/// Draws an act, and says what its odds were.
pub fn sample(logits: &[f32; CHOICES], can: &[bool; CHOICES], dice: &mut Rng) -> (u8, f32) {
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
