//! Proximal policy optimisation (Schulman et al. 2017): one policy, trained on what everybody lives through.
//!
//! Two kinds of pupil. `Net` is the usual way, for comparison: a network of its own shape. `Genome` (school.rs)
//! is the brain that the foragers are born with, trained through the genes that grow it. Both sense what the
//! foragers sense and may do what they may do. Nothing in them changes during a life, except that they can be
//! given the notebook that foragers have, of tastes, fears, places and others.
//!
//! Work is split into pieces whose size does not depend on the number of threads, and gradients are added in
//! a fixed order, so a seed gives the same weights on one core or on sixty-four.

use matrixmultiply::sgemm;
use rayon::prelude::*;

use crate::agent::senses::Senses;
use crate::learning::genome::{Genome, GENES, LOVE, MEMORY};
use crate::learning::mind::{Mind, KNOWS_PEOPLE, KNOWS_PLACES, KNOWS_TASTES};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// Numbers in one look at the world: what is sensed, and the working memory of those who have one.
pub const LOOK: usize = SENSES + MEMORY;

/// Something that can be trained.
pub trait Pupil: Sync + Send {
    /// Step size of the optimiser.
    const RATE: f32;
    /// What its thinking burns, as a share of the resting rate.
    const THINKING: f64;
    /// Fills `s.logits` with log-probabilities, leaving out what is impossible, `s.value`, and `s.next` with what will be remembered.
    fn forward(&self, looks: &[f32], masks: &[u32], s: &mut Scratch);
    /// Adds the gradient of the loss, times `scale`, to `grad`.
    fn backward(&self, b: &Batch, bonus: f32, scale: f32, s: &mut Scratch, grad: &mut [f32]);
    /// Length of `grad`.
    fn connections(&self) -> usize;
    /// The numbers that training changes.
    fn genes(&self) -> &[f32];
    fn genes_mut(&mut self) -> &mut [f32];
    /// Turns a gradient for the connections into one for the genes.
    fn pull(&self, grad: Vec<f32>) -> Vec<f32> {
        grad
    }
    /// Called after the genes have changed.
    fn regrow(&mut self) {}
}

pub const WIDE: usize = 128;
const PIECE: usize = 512;
/// Where each layer of a `Net` starts in its one flat vector of weights: inputs to hidden, hidden to hidden, hidden
/// to acts, hidden to value, each followed by its biases.
const L1: usize = 0;
const B1: usize = L1 + LOOK * WIDE;
const L2: usize = B1 + WIDE;
const B2: usize = L2 + WIDE * WIDE;
const LP: usize = B2 + WIDE;
const BP: usize = LP + WIDE * N_ACTIONS;
const LV: usize = BP + N_ACTIONS;
const BV: usize = LV + WIDE;
pub const WEIGHTS: usize = BV + 1;

pub const GAMMA: f32 = 0.995;
const LAMBDA: f32 = 0.95;
const CLIP: f32 = 0.2;
const EPOCHS: usize = 3;
const BATCH: usize = 8192;
const HORIZON: usize = 64;
/// Ticks before an island is thrown away for a new one.
const STAY: i32 = 3000;

/// c = keep c + a b, with optional transposes, all row by row.
#[allow(clippy::too_many_arguments)]
fn mul(m: usize, k: usize, n: usize, a: &[f32], ta: bool, b: &[f32], tb: bool, keep: f32, c: &mut [f32]) {
    assert!(a.len() >= m * k && b.len() >= k * n && c.len() >= m * n);
    let (rsa, csa) = if ta { (1, m as isize) } else { (k as isize, 1) };
    let (rsb, csb) = if tb { (1, k as isize) } else { (n as isize, 1) };
    // SAFETY: the assert covers every index these strides reach.
    unsafe { sgemm(m, k, n, 1.0, a.as_ptr(), rsa, csa, b.as_ptr(), rsb, csb, keep, c.as_mut_ptr(), n as isize, 1) }
}

#[derive(Default)]
pub struct Scratch {
    h1: Vec<f32>,
    h2: Vec<f32>,
    pub logits: Vec<f32>,
    pub value: Vec<f32>,
    pub next: Vec<[f32; MEMORY]>,
    d1: Vec<f32>,
    d2: Vec<f32>,
    dlogits: Vec<f32>,
    dvalue: Vec<f32>,
}

/// A few moments out of many lives.
pub struct Batch<'a> {
    pub looks: &'a [f32],
    pub masks: &'a [u32],
    pub action: &'a [u8],
    pub old: &'a [f32],
    pub advantage: &'a [f32],
    pub target: &'a [f32],
}

impl Batch<'_> {
    /// What the loss wants of moment i, given the log-probabilities and the value it was answered with now:
    /// its gradient with respect to the logits and to the value.
    pub fn wants(&self, i: usize, row: &[f32], value: f32, bonus: f32, scale: f32) -> ([f32; N_ACTIONS], f32) {
        let (a, advantage) = (self.action[i] as usize, self.advantage[i]);
        let ratio = (row[a] - self.old[i]).exp();
        // The clipped branch is flat, so only the plain one passes a gradient.
        let g = if ratio * advantage <= ratio.clamp(1.0 - CLIP, 1.0 + CLIP) * advantage { -ratio * advantage } else { 0.0 };
        let entropy: f32 = -row.iter().map(|l| l.exp() * l.max(-50.0)).sum::<f32>();
        let d = std::array::from_fn(|j| {
            let prob = row[j].exp();
            scale * (g * ((j == a) as u8 as f32 - prob) + bonus * prob * (row[j].max(-50.0) + entropy))
        });
        (d, scale * 0.5 * (value - self.target[i]))
    }
}

fn bias(x: &mut [f32], b: &[f32], relu: bool) {
    for row in x.chunks_exact_mut(b.len()) {
        for (v, b) in row.iter_mut().zip(b) {
            *v = if relu { (*v + b).max(0.0) } else { *v + b };
        }
    }
}

/// Two hidden layers of 128.
pub struct Net(Vec<f32>);

impl Net {
    pub fn founder(dice: &mut Rng) -> Self {
        let mut w = vec![0.0f32; WEIGHTS];
        for (range, size) in [(L1..B1, (2.0 / 60.0f32).sqrt()), (L2..B2, (2.0 / WIDE as f32).sqrt()), (LP..BP, 0.001), (LV..BV, 0.05)] {
            w[range].iter_mut().for_each(|v| *v = size * dice.normal() as f32);
        }
        Net(w)
    }

    pub fn from(weights: &[f32]) -> Option<Self> {
        (weights.len() == WEIGHTS).then(|| Net(weights.to_vec()))
    }
}

impl Pupil for Net {
    const RATE: f32 = 5e-4;
    const THINKING: f64 = 0.0;

    fn connections(&self) -> usize {
        WEIGHTS
    }

    fn genes(&self) -> &[f32] {
        &self.0
    }

    fn genes_mut(&mut self) -> &mut [f32] {
        &mut self.0
    }

    fn forward(&self, looks: &[f32], masks: &[u32], s: &mut Scratch) {
        let (p, n) = (&self.0, masks.len());
        s.h1.resize(n * WIDE, 0.0);
        s.h2.resize(n * WIDE, 0.0);
        s.logits.resize(n * N_ACTIONS, 0.0);
        s.value.resize(n, 0.0);
        s.next.resize(n, [0.0; MEMORY]);
        mul(n, LOOK, WIDE, looks, false, &p[L1..B1], false, 0.0, &mut s.h1);
        bias(&mut s.h1, &p[B1..L2], true);
        mul(n, WIDE, WIDE, &s.h1, false, &p[L2..B2], false, 0.0, &mut s.h2);
        bias(&mut s.h2, &p[B2..LP], true);
        mul(n, WIDE, N_ACTIONS, &s.h2, false, &p[LP..BP], false, 0.0, &mut s.logits);
        bias(&mut s.logits, &p[BP..LV], false);
        mul(n, WIDE, 1, &s.h2, false, &p[LV..BV], false, 0.0, &mut s.value);
        bias(&mut s.value, &p[BV..], false);
        for (row, &mask) in s.logits.chunks_exact_mut(N_ACTIONS).zip(masks) {
            row.iter_mut().enumerate().filter(|(a, _)| mask >> a & 1 == 0).for_each(|(_, z)| *z = -1e9);
            let top = row.iter().cloned().fold(f32::MIN, f32::max);
            let sum: f32 = row.iter().map(|z| (z - top).exp()).sum();
            row.iter_mut().for_each(|z| *z -= sum.ln() + top);
        }
    }

    fn backward(&self, b: &Batch, bonus: f32, scale: f32, s: &mut Scratch, grad: &mut [f32]) {
        self.forward(b.looks, b.masks, s);
        let (p, n) = (&self.0, b.action.len());
        s.dlogits.resize(n * N_ACTIONS, 0.0);
        s.dvalue.resize(n, 0.0);
        for (i, d) in s.dlogits.as_chunks_mut::<N_ACTIONS>().0.iter_mut().enumerate() {
            (*d, s.dvalue[i]) = b.wants(i, &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS], s.value[i], bonus, scale);
        }
        let add = |d: &[f32], g: &mut [f32]| d.chunks_exact(g.len()).for_each(|row| g.iter_mut().zip(row).for_each(|(g, v)| *g += v));
        let silence = |d: &mut [f32], h: &[f32]| d.iter_mut().zip(h).filter(|(_, &h)| h <= 0.0).for_each(|(d, _)| *d = 0.0);
        mul(WIDE, n, N_ACTIONS, &s.h2, true, &s.dlogits, false, 1.0, &mut grad[LP..BP]);
        add(&s.dlogits, &mut grad[BP..LV]);
        mul(WIDE, n, 1, &s.h2, true, &s.dvalue, false, 1.0, &mut grad[LV..BV]);
        add(&s.dvalue, &mut grad[BV..]);
        s.d2.resize(n * WIDE, 0.0);
        mul(n, N_ACTIONS, WIDE, &s.dlogits, false, &p[LP..BP], true, 0.0, &mut s.d2);
        mul(n, 1, WIDE, &s.dvalue, false, &p[LV..BV], true, 1.0, &mut s.d2);
        silence(&mut s.d2, &s.h2);
        mul(WIDE, n, WIDE, &s.h1, true, &s.d2, false, 1.0, &mut grad[L2..B2]);
        add(&s.d2, &mut grad[B2..LP]);
        s.d1.resize(n * WIDE, 0.0);
        mul(n, WIDE, WIDE, &s.d2, false, &p[L2..B2], true, 0.0, &mut s.d1);
        silence(&mut s.d1, &s.h1);
        mul(LOOK, n, WIDE, b.looks, true, &s.d1, false, 1.0, &mut grad[L1..B1]);
        add(&s.d1, &mut grad[B1..L2]);
    }
}

/// One island with its people, and what they lived through since the last update.
struct Pen {
    world: World,
    dice: Rng,
    need: Vec<f32>,
    /// One notebook each, if they have any.
    notes: Vec<Mind>,
    memory: Vec<[f32; MEMORY]>,
    looks: Vec<f32>,
    masks: Vec<u32>,
    /// Whether there was anybody in the slot at that moment.
    there: Vec<bool>,
    action: Vec<u8>,
    logp: Vec<f32>,
    value: Vec<f32>,
    reward: Vec<f32>,
    done: Vec<bool>,
    advantage: Vec<f32>,
    target: Vec<f32>,
    /// Rewards so far, each worth a little less with every tick since.
    returns: Vec<f32>,
    lived: u64,
    dead: u64,
}

/// How far a body is from where it should be, with the weights an average newborn brain has.
fn need(w: &World, i: usize) -> f32 {
    let (hunger, thirst) = ((1.0 - w.agents.energy[i] / w.agents.cap[i]).max(0.0), 1.0 - w.agents.water[i] / WATER_FULL);
    let cold = (BODY_TEMPERATURE - w.agents.core[i]) / (BODY_TEMPERATURE - COLD_CORE);
    (hunger * hunger + thirst * thirst + 0.5 * cold + 1.5 * w.agents.hurt[i] + 0.5 * w.agents.poison[i].min(1.0)) as f32
}

fn blank() -> Mind {
    Mind::grow(&Genome(vec![0.0; GENES]), 0)
}

fn pick(logp: &[f32], dice: &mut Rng) -> usize {
    let mut u = dice.unit() as f32;
    let mut last = 0;
    for (a, l) in logp.iter().enumerate().filter(|(_, &l)| l > -1e8) {
        last = a;
        u -= l.exp();
        if u < 0.0 {
            break;
        }
    }
    last
}

impl Pen {
    fn new<P: Pupil>(set: Settings, seed: u64, notes: bool) -> Self {
        let founders = if set.parts & BIRTHS != 0 { set.slots * 7 / 10 } else { set.slots };
        let mut world = World::new(set, seed, &vec![0; founders]);
        world.agents.thinking.fill(P::THINKING);
        let n = set.slots;
        Pen {
            need: (0..n).map(|i| need(&world, i)).collect(), notes: if notes { (0..n).map(|_| blank()).collect() } else { vec![] },
            memory: vec![[0.0; MEMORY]; n], returns: vec![0.0; n], world, dice: Rng::from_seed(seed ^ 0xD1CE), looks: vec![], masks: vec![], there: vec![],
            action: vec![], logp: vec![], value: vec![], reward: vec![], done: vec![], advantage: vec![], target: vec![], lived: 0, dead: 0,
        }
    }

    fn look(&mut self) {
        let mut s = Senses::default();
        for i in 0..self.need.len() {
            self.there.push(self.world.agents.energy[i] > 0.0);
            if self.world.agents.energy[i] <= 0.0 {
                self.looks.resize(self.looks.len() + LOOK, 0.0);
                self.masks.push(1);
                continue;
            }
            self.world.sense(i, &mut s);
            if let Some(m) = self.notes.get_mut(i) {
                m.remember(&self.world, i, &mut s, KNOWS_TASTES | KNOWS_PLACES | KNOWS_PEOPLE);
            }
            self.looks.extend_from_slice(s.places.as_flattened());
            self.looks.extend_from_slice(&s.me);
            self.looks.extend_from_slice(&self.memory[i]);
            self.masks.push(self.world.possible(i, &s).iter().enumerate().fold(0, |m, (a, &ok)| m | (ok as u32) << a));
        }
    }

    /// Everybody acts on what was seen last, and then looks again.
    fn tick<P: Pupil>(&mut self, pupil: &P, s: &mut Scratch) {
        let n = self.need.len();
        let from = self.masks.len() - n;
        pupil.forward(&self.looks[from * LOOK..], &self.masks[from..], s);
        for i in 0..n {
            let row = &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
            let a = pick(row, &mut self.dice);
            self.action.push(a as u8);
            self.logp.push(row[a]);
        }
        self.value.extend_from_slice(&s.value);
        self.memory.copy_from_slice(&s.next);
        self.world.step(&self.action[from..]);
        for i in 0..n {
            let was = self.there[from + i];
            let dead = was && self.world.agents.died[i] != LIVING;
            let now = need(&self.world, i);
            let love = if self.world.mated(i) { LOVE } else { 0.0 };
            let reward = if !was { 0.0 } else if dead { -1.0 } else { self.need[i] - now + love };
            self.reward.push(reward);
            self.returns[i] = GAMMA * self.returns[i] + reward;
            self.need[i] = now;
            self.done.push(dead);
            self.lived += was as u64;
            self.dead += dead as u64;
            if dead || !was {
                (self.memory[i], self.returns[i], self.world.agents.thinking[i]) = ([0.0; MEMORY], 0.0, P::THINKING);
                if let Some(m) = self.notes.get_mut(i) {
                    *m = blank();
                }
            }
        }
        self.look();
    }

    /// Forgets the moments that were learned from, all but the one they are in now.
    fn begin(&mut self) {
        if self.masks.is_empty() {
            self.look();
        }
        let n = self.need.len();
        let last = self.masks.len() - n;
        self.looks.drain(..last * LOOK);
        self.masks.drain(..last);
        self.there.drain(..last);
        for v in [&mut self.logp, &mut self.value, &mut self.reward] {
            v.clear();
        }
        self.action.clear();
        self.done.clear();
    }

    /// Lives for a while, then works out backwards how much better than expected each act was (generalised advantages).
    fn rollout<P: Pupil>(&mut self, pupil: &P, unit: f32, s: &mut Scratch) {
        self.begin();
        (0..HORIZON).for_each(|_| self.tick(pupil, s));
        let n = self.need.len();
        pupil.forward(&self.looks[HORIZON * n * LOOK..], &self.masks[HORIZON * n..], s);
        self.advantage.resize(n * HORIZON, 0.0);
        self.target.resize(n * HORIZON, 0.0);
        for i in 0..n {
            let (mut next, mut run) = (s.value[i], 0.0f32);
            for k in (0..HORIZON).rev() {
                let j = k * n + i;
                let live = !self.done[j] as u8 as f32;
                let delta = self.reward[j] / unit + GAMMA * next * live - self.value[j];
                run = delta + GAMMA * LAMBDA * live * run;
                (self.advantage[j], self.target[j]) = (run, run + self.value[j]);
                next = self.value[j];
            }
        }
    }
}

pub struct Trainer<P> {
    set: Settings,
    notes: bool,
    pub pupil: P,
    m: Vec<f32>,
    v: Vec<f32>,
    updates: i32,
    pub steps: u64,
    /// Experience after which the learning rate has fallen to zero.
    until: u64,
    /// How much returns usually vary, so that rewards can be given in units of it.
    unit: f32,
    dice: Rng,
    pens: Vec<Pen>,
}

fn seed_of(dice: &mut Rng) -> u64 {
    (dice.unit() * 4e18) as u64
}

impl<P: Pupil> Trainer<P> {
    pub fn new(pupil: P, set: Settings, pens: usize, seed: u64, until: u64, notes: bool) -> Self {
        let mut dice = Rng::from_seed(seed ^ 0xA11CE);
        let seeds: Vec<u64> = (0..pens).map(|_| seed_of(&mut dice)).collect();
        let mut pens: Vec<Pen> = seeds.into_par_iter().map(|s| Pen::new::<P>(set, s, notes)).collect();
        // Spread the moves out, so that they never all come at once.
        let count = pens.len() as i32;
        pens.iter_mut().enumerate().for_each(|(k, p)| p.world.tick = (k as i32 * STAY / count) / DAY * DAY);
        let n = pupil.genes().len();
        Trainer { set, notes, pupil, m: vec![0.0; n], v: vec![0.0; n], updates: 0, steps: 0, until, unit: 1.0, dice, pens }
    }

    /// Lives for a while, learns from it, and returns ticks lived per death.
    pub fn round(&mut self) -> f64 {
        let (pupil, unit) = (&self.pupil, self.unit);
        self.pens.par_iter_mut().for_each_init(Scratch::default, |s, pen| pen.rollout(pupil, unit, s));
        let (sum, n) = self.pens.iter().flat_map(|p| &p.returns).filter(|&&r| r != 0.0).fold((0.0, 0.0), |(s, n), r| (s + r * r, n + 1.0));
        self.learn();
        self.unit = 0.98 * self.unit + 0.02 * (sum / f32::max(n, 1.0) + 1e-4f32).sqrt();
        let (lived, dead) = self.pens.iter().fold((0, 0), |(l, d), p| (l + p.lived, d + p.dead));
        self.pens.iter_mut().for_each(|p| (p.lived, p.dead) = (0, 0));
        self.steps += lived;
        let seeds: Vec<u64> = self.pens.iter().map(|_| seed_of(&mut self.dice)).collect();
        let (set, notes) = (self.set, self.notes);
        self.pens.par_iter_mut().zip(seeds).filter(|(p, _)| p.world.tick >= STAY || p.world.agents.energy.iter().filter(|&&e| e > 0.0).count() < set.slots / 10).for_each(|(p, s)| *p = Pen::new::<P>(set, s, notes));
        lived as f64 / dead.max(1) as f64
    }

    fn learn(&mut self) {
        let each = self.set.slots * HORIZON;
        // Every moment in which somebody was there to live it.
        let mut order: Vec<u32> = (0..(each * self.pens.len()) as u32).filter(|&i| self.pens[i as usize / each].there[i as usize % each]).collect();
        let n = order.len();
        if n == 0 {
            return;
        }
        let (mean, sd) = {
            let all = || order.iter().map(|&i| &self.pens[i as usize / each].advantage[i as usize % each]);
            let mean = all().map(|&a| a as f64).sum::<f64>() / n as f64;
            (mean as f32, (all().map(|&a| (a as f64 - mean).powi(2)).sum::<f64>() / n as f64).sqrt() as f32 + 1e-8)
        };
        let left = 1.0 - (self.steps as f32 / self.until.max(1) as f32).min(1.0);
        for _ in 0..EPOCHS {
            for i in (1..n).rev() {
                order.swap(i, self.dice.below(i + 1));
            }
            for batch in order.chunks_exact(BATCH.min(n)) {
                let (pupil, pens) = (&self.pupil, &self.pens);
                let grads: Vec<Vec<f32>> = batch
                    .par_chunks(PIECE)
                    .map_init(Scratch::default, |s, ids| {
                        let at = |i: u32| (&pens[i as usize / each], i as usize % each);
                        let of = |f: fn(&Pen) -> &Vec<f32>| -> Vec<f32> { ids.iter().map(|&i| at(i)).map(|(p, j)| f(p)[j]).collect() };
                        let looks: Vec<f32> = ids.iter().map(|&i| at(i)).flat_map(|(p, j)| p.looks[j * LOOK..(j + 1) * LOOK].iter().copied()).collect();
                        let masks: Vec<u32> = ids.iter().map(|&i| at(i)).map(|(p, j)| p.masks[j]).collect();
                        let action: Vec<u8> = ids.iter().map(|&i| at(i)).map(|(p, j)| p.action[j]).collect();
                        let advantage: Vec<f32> = of(|p| &p.advantage).iter().map(|a| (a - mean) / sd).collect();
                        let b = Batch { looks: &looks, masks: &masks, action: &action, old: &of(|p| &p.logp), advantage: &advantage, target: &of(|p| &p.target) };
                        let mut grad = vec![0.0; pupil.connections()];
                        pupil.backward(&b, 0.01 * left, 1.0 / batch.len() as f32, s, &mut grad);
                        grad
                    })
                    .collect();
                let sum = (0..pupil.connections()).into_par_iter().with_min_len(4096).map(|k| grads.iter().map(|g| g[k]).sum()).collect();
                let grad = pupil.pull(sum);
                self.adam(&grad, P::RATE * left);
            }
        }
    }

    fn adam(&mut self, grad: &[f32], rate: f32) {
        let norm = grad.iter().map(|g| g * g).sum::<f32>().sqrt();
        let shrink = if norm > 0.5 { 0.5 / norm } else { 1.0 };
        self.updates += 1;
        let (c1, c2) = (1.0 - 0.9f32.powi(self.updates), 1.0 - 0.999f32.powi(self.updates));
        for (((w, m), v), g) in self.pupil.genes_mut().iter_mut().zip(&mut self.m).zip(&mut self.v).zip(grad) {
            let g = g * shrink;
            *m = 0.9 * *m + 0.1 * g;
            *v = 0.999 * *v + 0.001 * g * g;
            *w -= rate * (*m / c1) / ((*v / c2).sqrt() + 1e-5);
        }
        self.pupil.regrow();
    }
}

/// Ticks lived and lives ended on each of these islands, for a finished pupil, after `settle` ticks.
pub fn test<P: Pupil>(set: Settings, pupil: &P, notes: bool, seeds: &[u64], settle: usize, ticks: usize) -> Vec<(u64, u64)> {
    seeds
        .par_iter()
        .map_init(Scratch::default, |s, &seed| {
            let mut pen = Pen::new::<P>(set, seed, notes);
            for t in 0..settle + ticks {
                if t == settle {
                    (pen.lived, pen.dead) = (0, 0);
                }
                pen.begin();
                pen.tick(pupil, s);
            }
            (pen.lived, pen.dead)
        })
        .collect()
}

/// Nudges the genes of a pupil in every layer: the gradient must be the slope of the loss.
#[cfg(test)]
pub fn check_slopes<P: Pupil>(mut pupil: P, genes: impl Iterator<Item = usize>, enough: u32) {
    let mut dice = Rng::from_seed(5);
    let n = 12;
    let mut looks: Vec<f32> = (0..n * LOOK).map(|_| if dice.unit() < 0.2 { dice.unit() as f32 } else { 0.0 }).collect();
    looks.iter_mut().skip(1).step_by(LOOK).for_each(|v| *v = 0.7);
    let masks: Vec<u32> = (0..n).map(|k| if k % 2 == 0 { (1 << N_ACTIONS) - 1 } else { 0b1111_1111_1111 }).collect();
    let action: Vec<u8> = (0..n).map(|k| (k % 9) as u8).collect();
    let (advantage, target) = ((0..n).map(|_| dice.normal() as f32).collect::<Vec<_>>(), vec![0.4f32; n]);
    let mut s = Scratch::default();
    // Start from the policy's own probabilities, so that no ratio sits on the edge of the clip.
    pupil.forward(&looks, &masks, &mut s);
    let old: Vec<f32> = (0..n).map(|i| s.logits[i * N_ACTIONS + action[i] as usize] - 0.05).collect();
    let b = Batch { looks: &looks, masks: &masks, action: &action, old: &old, advantage: &advantage, target: &target };
    let mut grad = vec![0.0; pupil.connections()];
    pupil.backward(&b, 0.02, 1.0, &mut s, &mut grad);
    let grad = pupil.pull(grad);
    let mut loss = |pupil: &P| -> f64 {
        pupil.forward(&looks, &masks, &mut s);
        (0..n)
            .map(|i| {
                let row = &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
                let ratio = (row[action[i] as usize] - old[i]).exp();
                let entropy: f32 = -row.iter().map(|l| l.exp() * l.max(-50.0)).sum::<f32>();
                let err = s.value[i] - target[i];
                (-(ratio * advantage[i]).min(ratio.clamp(1.0 - CLIP, 1.0 + CLIP) * advantage[i]) - 0.02 * entropy + 0.25 * err * err) as f64
            })
            .sum()
    };
    let mut checked = 0;
    for k in genes {
        let was = pupil.genes()[k];
        let slopes = [0.004f32, 0.001].map(|h| {
            let [up, down] = [was + h, was - h].map(|v| {
                pupil.genes_mut()[k] = v;
                pupil.regrow();
                loss(&pupil)
            });
            ((up - down) / (2.0 * h as f64)) as f32
        });
        pupil.genes_mut()[k] = was;
        let off = slopes.iter().map(|s| (s - grad[k]).abs()).fold(f32::MAX, f32::min);
        assert!(off < 0.03 + 0.05 * grad[k].abs(), "gene {k}: {} but the slope is {slopes:?}", grad[k]);
        checked += (grad[k].abs() > 0.03) as u32;
    }
    assert!(checked > enough, "only {checked} slopes worth checking");
}

#[test]
fn gradients_are_slopes() {
    let mut dice = Rng::from_seed(4);
    let net = Net((0..WEIGHTS).map(|_| 0.12 * dice.normal() as f32).collect());
    check_slopes(net, (0..WEIGHTS).step_by(97).chain(LP..LP + 60).chain(BP..WEIGHTS), 100);
}
