//! The network a brain is born with. The same hidden units look at each place in turn,
//! so what is learned about one holds for all; memory feeds back into them.

use super::genome::*;
use super::math::{blend, dot, gather, squash};
use super::packed::Packed;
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

pub fn think(g: &[f32; GENES], s: &Packed, memory: &[f32; MEMORY], out: &mut Thought) {
    let mut shared = [0.0; HIDDEN];
    let sense = &g[SENSE..STORE];
    gather(&mut shared, &sense[PLACE * HIDDEN..], s.me());
    blend(&mut shared, sense[(PLACE + SELF) * HIDDEN..].as_chunks().0, memory);
    let look = |place: &[(u16, f32)]| {
        let mut sum = shared;
        gather(&mut sum, sense, place);
        sum.map(squash)
    };
    for q in 0..PLACES {
        out.hidden[q] = if s.offers(q) { look(s.place(q)) } else { [0.0; HIDDEN] };
    }
    out.near.clear();
    out.near.extend((0..s.more()).map(|k| look(s.near(k))));
    out.logits = [0.0; CHOICES];
    let want = |goal: u8, hidden: &[f32; HIDDEN]| {
        let row = &g[WANT + goal as usize * WANTS..][..WANTS];
        (dot(hidden, &row[..HIDDEN]) + row[HIDDEN]) * SHARP
    };
    for (c, &(goal, q)) in OPTIONS.iter().enumerate().filter(|(_, o)| s.offers(o.1)) {
        out.logits[c] = want(goal, &out.hidden[q]);
    }
    if s.offers(AT_IT) {
        out.logits[GO_ON] = want(s.at, &out.hidden[AT_IT]) + HOLD;
    }
    let (tiles, work) = out.near.split_at(s.tiles());
    for ((k, hidden), &goal) in work.iter().enumerate().zip(s.hired()) {
        out.logits[FIRST_OFFER + k] = want(goal, hidden) + want(PAID as u8, hidden);
    }
    for (k, hidden) in tiles.iter().enumerate() {
        for (j, &goal) in ON_GROUND.iter().enumerate() {
            out.logits[site_choice(j, k)] = want(goal, hidden) - MANY;
        }
    }
}

/// The head start of going on with what one is at. It names no goal: without it somebody who knows nothing
/// would drop whatever they do the next time they look up, and nobody would ever find out what a long job
/// is worth.
pub const HOLD: f32 = 2.5;

/// How strongly the network holds to what it prefers.
pub const SHARP: f32 = 2.0;

/// There are some tiles to choose from and one is much like another, so together they weigh as much as one
/// other choice at first: the logarithm of how many there are.
pub const MANY: f32 = 2.1;

/// What memory holds after this tick: some of what it held, and some of what the hidden units say.
pub fn store(g: &[f32; GENES], memory: &[f32; MEMORY], here: &[f32; HIDDEN]) -> [f32; MEMORY] {
    let mut news = [0.0; MEMORY];
    blend(&mut news, g[STORE..KEEP].as_chunks().0, here);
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
