//! The usual way, for comparison: one network shared by everybody, trained on everybody's experience with
//! proximal policy optimisation (Schulman et al. 2017), on a reward that a programmer wrote. It senses what
//! the evolved brains sense and may do what they may do. It does not learn during a life and remembers
//! nothing, so all it can find is what holds on every island.
//!
//! Work is split into pieces whose size does not depend on the number of threads, and gradients are added in
//! a fixed order, so a seed gives the same weights on one core or on sixty-four.

use matrixmultiply::sgemm;
use rayon::prelude::*;

use crate::agent::senses::Senses;
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

pub const WIDE: usize = 128;
const PIECE: usize = 512;
/// Where each layer starts in the one flat vector of weights: inputs to hidden, hidden to hidden, hidden to acts,
/// hidden to value, each followed by its biases.
const L1: usize = 0;
const B1: usize = L1 + SENSES * WIDE;
const L2: usize = B1 + WIDE;
const B2: usize = L2 + WIDE * WIDE;
const LP: usize = B2 + WIDE;
const BP: usize = LP + WIDE * N_ACTIONS;
const LV: usize = BP + N_ACTIONS;
const BV: usize = LV + WIDE;
pub const WEIGHTS: usize = BV + 1;

const GAMMA: f32 = 0.995;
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
struct Scratch {
    h1: Vec<f32>,
    h2: Vec<f32>,
    logits: Vec<f32>,
    value: Vec<f32>,
    d1: Vec<f32>,
    d2: Vec<f32>,
    dlogits: Vec<f32>,
    dvalue: Vec<f32>,
}

fn bias(x: &mut [f32], b: &[f32], relu: bool) {
    for row in x.chunks_exact_mut(b.len()) {
        for (v, b) in row.iter_mut().zip(b) {
            *v = if relu { (*v + b).max(0.0) } else { *v + b };
        }
    }
}

/// Fills `s.logits` with log-probabilities, leaving out what is impossible, and `s.value`.
fn forward(p: &[f32], obs: &[f32], masks: &[u32], s: &mut Scratch) {
    let n = masks.len();
    s.h1.resize(n * WIDE, 0.0);
    s.h2.resize(n * WIDE, 0.0);
    s.logits.resize(n * N_ACTIONS, 0.0);
    s.value.resize(n, 0.0);
    mul(n, SENSES, WIDE, obs, false, &p[L1..B1], false, 0.0, &mut s.h1);
    bias(&mut s.h1, &p[B1..L2], true);
    mul(n, WIDE, WIDE, &s.h1, false, &p[L2..B2], false, 0.0, &mut s.h2);
    bias(&mut s.h2, &p[B2..LP], true);
    mul(n, WIDE, N_ACTIONS, &s.h2, false, &p[LP..BP], false, 0.0, &mut s.logits);
    bias(&mut s.logits, &p[BP..LV], false);
    mul(n, WIDE, 1, &s.h2, false, &p[LV..BV], false, 0.0, &mut s.value);
    bias(&mut s.value, &p[BV..], false);
    for (row, &mask) in s.logits.chunks_exact_mut(N_ACTIONS).zip(masks) {
        for (a, z) in row.iter_mut().enumerate() {
            if mask >> a & 1 == 0 {
                *z = -1e9;
            }
        }
        let top = row.iter().cloned().fold(f32::MIN, f32::max);
        let sum: f32 = row.iter().map(|z| (z - top).exp()).sum();
        row.iter_mut().for_each(|z| *z -= sum.ln() + top);
    }
}

struct Batch<'a> {
    obs: &'a [f32],
    masks: &'a [u32],
    action: &'a [u8],
    old: &'a [f32],
    advantage: &'a [f32],
    target: &'a [f32],
}

/// Adds the gradient of the loss, times `scale`, to `grad`.
fn backward(p: &[f32], b: &Batch, entropy_bonus: f32, scale: f32, s: &mut Scratch, grad: &mut [f32]) {
    forward(p, b.obs, b.masks, s);
    let n = b.action.len();
    s.dlogits.resize(n * N_ACTIONS, 0.0);
    s.dvalue.resize(n, 0.0);
    for i in 0..n {
        let row = &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
        let a = b.action[i] as usize;
        let ratio = (row[a] - b.old[i]).exp();
        let (plain, clipped) = (ratio * b.advantage[i], ratio.clamp(1.0 - CLIP, 1.0 + CLIP) * b.advantage[i]);
        let entropy: f32 = -row.iter().map(|l| l.exp() * l.max(-50.0)).sum::<f32>();
        // The clipped branch is flat, so only the plain one passes a gradient.
        let g = if plain <= clipped { -plain } else { 0.0 };
        for (j, d) in s.dlogits[i * N_ACTIONS..(i + 1) * N_ACTIONS].iter_mut().enumerate() {
            let prob = row[j].exp();
            *d = scale * (g * ((j == a) as u8 as f32 - prob) + entropy_bonus * prob * (row[j].max(-50.0) + entropy));
        }
        s.dvalue[i] = scale * 0.5 * (s.value[i] - b.target[i]);
    }
    let add = |d: &[f32], g: &mut [f32]| d.chunks_exact(g.len()).for_each(|row| g.iter_mut().zip(row).for_each(|(g, v)| *g += v));
    mul(WIDE, n, N_ACTIONS, &s.h2, true, &s.dlogits, false, 1.0, &mut grad[LP..BP]);
    add(&s.dlogits, &mut grad[BP..LV]);
    mul(WIDE, n, 1, &s.h2, true, &s.dvalue, false, 1.0, &mut grad[LV..BV]);
    add(&s.dvalue, &mut grad[BV..]);
    s.d2.resize(n * WIDE, 0.0);
    mul(n, N_ACTIONS, WIDE, &s.dlogits, false, &p[LP..BP], true, 0.0, &mut s.d2);
    mul(n, 1, WIDE, &s.dvalue, false, &p[LV..BV], true, 1.0, &mut s.d2);
    s.d2.iter_mut().zip(&s.h2).for_each(|(d, &a)| *d = if a > 0.0 { *d } else { 0.0 });
    mul(WIDE, n, WIDE, &s.h1, true, &s.d2, false, 1.0, &mut grad[L2..B2]);
    add(&s.d2, &mut grad[B2..LP]);
    s.d1.resize(n * WIDE, 0.0);
    mul(n, WIDE, WIDE, &s.d2, false, &p[L2..B2], true, 0.0, &mut s.d1);
    s.d1.iter_mut().zip(&s.h1).for_each(|(d, &a)| *d = if a > 0.0 { *d } else { 0.0 });
    mul(SENSES, n, WIDE, b.obs, true, &s.d1, false, 1.0, &mut grad[L1..B1]);
    add(&s.d1, &mut grad[B1..L2]);
}

/// One island with its people, and what they lived through since the last update.
struct Pen {
    world: World,
    dice: Rng,
    need: Vec<f32>,
    obs: Vec<f32>,
    masks: Vec<u32>,
    action: Vec<u8>,
    logp: Vec<f32>,
    value: Vec<f32>,
    reward: Vec<f32>,
    done: Vec<bool>,
    advantage: Vec<f32>,
    target: Vec<f32>,
    lived: u64,
    dead: u64,
}

/// How far a body is from where it should be, with the weights an average newborn brain has.
fn need(w: &World, i: usize) -> f32 {
    let (hunger, thirst) = ((1.0 - w.energy[i] / w.cap[i]).max(0.0), 1.0 - w.water[i] / WATER_FULL);
    let cold = (BODY_TEMPERATURE - w.core[i]) / (BODY_TEMPERATURE - COLD_CORE);
    (hunger * hunger + thirst * thirst + 0.5 * cold + 1.5 * w.hurt[i] + 0.5 * w.poison[i].min(1.0)) as f32
}

fn look(w: &World, obs: &mut Vec<f32>, masks: &mut Vec<u32>) {
    let mut s = Senses::default();
    for i in 0..w.px.len() {
        w.sense(i, &mut s);
        obs.extend_from_slice(s.places.as_flattened());
        obs.extend_from_slice(&s.me);
        masks.push(w.possible(i, &s).iter().enumerate().fold(0, |m, (a, &ok)| m | (ok as u32) << a));
    }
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
    fn new(set: Settings, seed: u64) -> Self {
        let world = World::new(set, seed, &vec![0; set.slots]);
        let need = (0..set.slots).map(|i| need(&world, i)).collect();
        Pen {
            world, need, dice: Rng::from_seed(seed ^ 0xD1CE), obs: vec![], masks: vec![], action: vec![], logp: vec![], value: vec![],
            reward: vec![], done: vec![], advantage: vec![], target: vec![], lived: 0, dead: 0,
        }
    }

    fn tick(&mut self, p: &[f32], s: &mut Scratch) {
        let n = self.need.len();
        let from = self.masks.len();
        look(&self.world, &mut self.obs, &mut self.masks);
        forward(p, &self.obs[from * SENSES..], &self.masks[from..], s);
        for i in 0..n {
            let row = &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
            let a = pick(row, &mut self.dice);
            self.action.push(a as u8);
            self.logp.push(row[a]);
        }
        self.value.extend_from_slice(&s.value);
        self.world.step(&self.action[from..]);
        for i in 0..n {
            let dead = self.world.died[i] != LIVING;
            let now = need(&self.world, i);
            self.reward.push(if dead { -1.0 } else { self.need[i] - now });
            self.need[i] = now;
            self.done.push(dead);
            self.lived += 1;
            self.dead += dead as u64;
        }
    }

    fn rollout(&mut self, p: &[f32], s: &mut Scratch) {
        for v in [&mut self.obs, &mut self.logp, &mut self.value, &mut self.reward] {
            v.clear();
        }
        self.masks.clear();
        self.action.clear();
        self.done.clear();
        (0..HORIZON).for_each(|_| self.tick(p, s));
        // What life looks like after the last tick, then backwards through time (generalised advantages).
        let (mut obs, mut masks) = (vec![], vec![]);
        look(&self.world, &mut obs, &mut masks);
        forward(p, &obs, &masks, s);
        let n = self.need.len();
        self.advantage.resize(n * HORIZON, 0.0);
        self.target.resize(n * HORIZON, 0.0);
        for i in 0..n {
            let (mut next, mut run) = (s.value[i], 0.0f32);
            for k in (0..HORIZON).rev() {
                let j = k * n + i;
                let live = !self.done[j] as u8 as f32;
                let delta = self.reward[j] + GAMMA * next * live - self.value[j];
                run = delta + GAMMA * LAMBDA * live * run;
                (self.advantage[j], self.target[j]) = (run, run + self.value[j]);
                next = self.value[j];
            }
        }
    }
}

pub struct Trainer {
    set: Settings,
    pub weights: Vec<f32>,
    m: Vec<f32>,
    v: Vec<f32>,
    updates: i32,
    pub steps: u64,
    /// Experience after which the learning rate has fallen to zero.
    until: u64,
    dice: Rng,
    pens: Vec<Pen>,
}

fn seed_of(dice: &mut Rng) -> u64 {
    (dice.unit() * 4e18) as u64
}

impl Trainer {
    pub fn new(set: Settings, pens: usize, seed: u64, until: u64) -> Self {
        let mut dice = Rng::from_seed(seed ^ 0xA11CE);
        let mut w = vec![0.0f32; WEIGHTS];
        for (range, size) in [(L1..B1, (2.0 / 60.0f32).sqrt()), (L2..B2, (2.0 / WIDE as f32).sqrt()), (LP..BP, 0.001), (LV..BV, 0.05)] {
            w[range].iter_mut().for_each(|v| *v = size * dice.normal() as f32);
        }
        let seeds: Vec<u64> = (0..pens).map(|_| seed_of(&mut dice)).collect();
        let mut pens: Vec<Pen> = seeds.into_par_iter().map(|s| Pen::new(set, s)).collect();
        // Spread the moves out, so that they never all come at once.
        let count = pens.len() as i32;
        pens.iter_mut().enumerate().for_each(|(k, p)| p.world.tick = (k as i32 * STAY / count) / DAY * DAY);
        Trainer { set, weights: w, m: vec![0.0; WEIGHTS], v: vec![0.0; WEIGHTS], updates: 0, steps: 0, until, dice, pens }
    }

    /// Lives for a while, learns from it, and returns ticks lived per death.
    pub fn round(&mut self) -> f64 {
        let p = &self.weights;
        self.pens.par_iter_mut().for_each_init(Scratch::default, |s, pen| pen.rollout(p, s));
        self.learn();
        let (lived, dead) = self.pens.iter().fold((0, 0), |(l, d), p| (l + p.lived, d + p.dead));
        self.pens.iter_mut().for_each(|p| (p.lived, p.dead) = (0, 0));
        self.steps += lived;
        let seeds: Vec<u64> = self.pens.iter().map(|_| seed_of(&mut self.dice)).collect();
        let set = self.set;
        self.pens.par_iter_mut().zip(seeds).filter(|(p, _)| p.world.tick >= STAY).for_each(|(p, s)| *p = Pen::new(set, s));
        lived as f64 / dead.max(1) as f64
    }

    fn learn(&mut self) {
        let each = self.set.slots * HORIZON;
        let n = each * self.pens.len();
        let (mean, sd) = {
            let all = || self.pens.iter().flat_map(|p| &p.advantage);
            let mean = all().map(|&a| a as f64).sum::<f64>() / n as f64;
            (mean as f32, (all().map(|&a| (a as f64 - mean).powi(2)).sum::<f64>() / n as f64).sqrt() as f32 + 1e-8)
        };
        let left = 1.0 - (self.steps as f32 / self.until.max(1) as f32).min(1.0);
        let mut order: Vec<u32> = (0..n as u32).collect();
        for _ in 0..EPOCHS {
            for i in (1..n).rev() {
                order.swap(i, self.dice.below(i + 1));
            }
            for batch in order.chunks_exact(BATCH.min(n)) {
                let (p, pens) = (&self.weights, &self.pens);
                let grads: Vec<Vec<f32>> = batch
                    .par_chunks(PIECE)
                    .map_init(Scratch::default, |s, ids| {
                        let at = |i: u32| (&pens[i as usize / each], i as usize % each);
                        let of = |f: fn(&Pen) -> &Vec<f32>| -> Vec<f32> { ids.iter().map(|&i| at(i)).map(|(p, j)| f(p)[j]).collect() };
                        let obs: Vec<f32> = ids.iter().map(|&i| at(i)).flat_map(|(p, j)| p.obs[j * SENSES..(j + 1) * SENSES].iter().copied()).collect();
                        let masks: Vec<u32> = ids.iter().map(|&i| at(i)).map(|(p, j)| p.masks[j]).collect();
                        let action: Vec<u8> = ids.iter().map(|&i| at(i)).map(|(p, j)| p.action[j]).collect();
                        let advantage: Vec<f32> = of(|p| &p.advantage).iter().map(|a| (a - mean) / sd).collect();
                        let b = Batch { obs: &obs, masks: &masks, action: &action, old: &of(|p| &p.logp), advantage: &advantage, target: &of(|p| &p.target) };
                        let mut grad = vec![0.0; WEIGHTS];
                        backward(p, &b, 0.01 * left, 1.0 / batch.len() as f32, s, &mut grad);
                        grad
                    })
                    .collect();
                self.adam(&grads, 5e-4 * left);
            }
        }
    }

    fn adam(&mut self, grads: &[Vec<f32>], rate: f32) {
        let grad: Vec<f32> = (0..WEIGHTS).into_par_iter().with_min_len(4096).map(|k| grads.iter().map(|g| g[k]).sum()).collect();
        let norm = grad.iter().map(|g| g * g).sum::<f32>().sqrt();
        let shrink = if norm > 0.5 { 0.5 / norm } else { 1.0 };
        self.updates += 1;
        let (c1, c2) = (1.0 - 0.9f32.powi(self.updates), 1.0 - 0.999f32.powi(self.updates));
        for (((w, m), v), g) in self.weights.iter_mut().zip(&mut self.m).zip(&mut self.v).zip(&grad) {
            let g = g * shrink;
            *m = 0.9 * *m + 0.1 * g;
            *v = 0.999 * *v + 0.001 * g * g;
            *w -= rate * (*m / c1) / ((*v / c2).sqrt() + 1e-5);
        }
    }
}

/// Ticks lived and lives ended on each of these islands, for a finished network, after `settle` ticks.
pub fn test(set: Settings, weights: &[f32], seeds: &[u64], settle: usize, ticks: usize) -> Vec<(u64, u64)> {
    seeds
        .par_iter()
        .map_init(Scratch::default, |s, &seed| {
            let mut pen = Pen::new(set, seed);
            for t in 0..settle + ticks {
                if t == settle {
                    (pen.lived, pen.dead) = (0, 0);
                }
                for v in [&mut pen.obs, &mut pen.logp, &mut pen.value, &mut pen.reward] {
                    v.clear();
                }
                pen.masks.clear();
                pen.action.clear();
                pen.done.clear();
                pen.tick(weights, s);
            }
            (pen.lived, pen.dead)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gradient must be the slope of the loss, found by nudging weights in every layer.
    #[test]
    fn gradients_are_slopes() {
        let mut dice = Rng::from_seed(5);
        let mut p: Vec<f32> = (0..WEIGHTS).map(|_| 0.12 * dice.normal() as f32).collect();
        let n = 12;
        let obs: Vec<f32> = (0..n * SENSES).map(|_| if dice.unit() < 0.2 { dice.unit() as f32 } else { 0.0 }).collect();
        let masks: Vec<u32> = (0..n).map(|k| if k % 2 == 0 { (1 << N_ACTIONS) - 1 } else { 0b1111_1111_1111 }).collect();
        let action: Vec<u8> = (0..n).map(|k| (k % 9) as u8).collect();
        let (old, advantage, target) = (vec![-2.5f32; n], (0..n).map(|_| dice.normal() as f32).collect::<Vec<_>>(), vec![0.4f32; n]);
        let mut s = Scratch::default();
        // Start from the policy's own probabilities, so that no ratio sits on the edge of the clip.
        forward(&p, &obs, &masks, &mut s);
        let old: Vec<f32> = old.iter().enumerate().map(|(i, _)| s.logits[i * N_ACTIONS + action[i] as usize] - 0.05).collect();
        let b = Batch { obs: &obs, masks: &masks, action: &action, old: &old, advantage: &advantage, target: &target };
        let mut grad = vec![0.0; WEIGHTS];
        backward(&p, &b, 0.02, 1.0, &mut s, &mut grad);
        let mut loss = |p: &[f32]| -> f64 {
            forward(p, &obs, &masks, &mut s);
            (0..n)
                .map(|i| {
                    let row = &s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
                    let ratio = (row[action[i] as usize] - old[i]).exp();
                    let a = advantage[i];
                    let entropy: f32 = -row.iter().map(|l| l.exp() * l.max(-50.0)).sum::<f32>();
                    let err = s.value[i] - target[i];
                    (-(ratio * a).min(ratio.clamp(1.0 - CLIP, 1.0 + CLIP) * a) - 0.02 * entropy + 0.25 * err * err) as f64
                })
                .sum()
        };
        let mut checked = 0;
        for k in (0..WEIGHTS).step_by(97).chain(LP..LP + 60).chain(BP..WEIGHTS) {
            let was = p[k];
            let slopes = [0.004f32, 0.001].map(|h| {
                p[k] = was + h;
                let up = loss(&p);
                p[k] = was - h;
                let down = loss(&p);
                p[k] = was;
                ((up - down) / (2.0 * h as f64)) as f32
            });
            let off = slopes.iter().map(|s| (s - grad[k]).abs()).fold(f32::MAX, f32::min);
            assert!(off < 0.03 + 0.05 * grad[k].abs(), "weight {k}: {} but the slope is {slopes:?}", grad[k]);
            checked += (grad[k].abs() > 0.03) as u32;
        }
        assert!(checked > 100, "only {checked} slopes worth checking");
    }
}
