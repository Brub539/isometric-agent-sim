//! Proximal policy optimisation over many worlds at once.
//!
//! Work is split into pieces whose size does not depend on the number of threads, and partial
//! gradients are added in a fixed order. The same seed therefore gives the same weights on one
//! core or on sixty-four.

use rayon::prelude::*;

use crate::net::*;
use crate::rng::Rng;
use crate::world::*;

/// Training worlds come only from seeds below 2^60. Validation and test seeds lie above it.
pub const TRAIN_SEEDS: u64 = 1 << 60;
const CHUNK: usize = 512;

#[derive(Clone)]
pub struct Cfg {
    pub worlds: usize,
    pub horizon: usize,
    pub epochs: usize,
    pub minibatch: usize,
    pub lr: f32,
    pub gamma: f32,
    pub lambda: f32,
    pub loss: LossCfg,
    pub max_grad: f32,
    /// Ticks before a world is thrown away for a new one.
    pub world_life: i64,
    pub regrow: (f64, f64),
    /// Decay the learning rate and the entropy bonus to zero over this many agent steps; 0 keeps them constant.
    pub total_steps: u64,
    pub reward_alive: f32,
    pub reward_food: f32,
    pub reward_starved: f32,
    /// 0: each agent earns for itself. 1: everyone in a world earns the average.
    pub share: f32,
}

#[derive(Default, Clone)]
pub struct Stats {
    pub steps: u64,
    pub reward: f64,
    pub lifespan: f64,
    pub lives: u64,
    pub starved: f64,
    pub policy_loss: f64,
    pub value_loss: f64,
    pub entropy: f64,
    pub kl: f64,
    pub clipped: f64,
    pub explained: f64,
    pub seconds_playing: f64,
    pub seconds_learning: f64,
}

pub struct Trainer {
    pub cfg: Cfg,
    pub shape: Shape,
    pub params: Vec<f32>,
    m: Vec<f32>,
    v: Vec<f32>,
    updates: i32,
    pub steps: u64,
    seed: u64,
    next_world: u64,
    set: Settings,
    worlds: Vec<World>,
    dice: Vec<Rng>,
    shuffle: Rng,
    // rollout, one contiguous block per world: [world][tick][agent]
    obs: Vec<f32>,
    bits: Vec<Bits>,
    action: Vec<u8>,
    logp: Vec<f32>,
    value: Vec<f32>,
    reward: Vec<f32>,
    done: Vec<bool>,
    advantage: Vec<f32>,
    target: Vec<f32>,
    // minibatch gather space, one per chunk
    chunks: Vec<ChunkSpace>,
}

#[derive(Default)]
struct ChunkSpace {
    obs: Vec<f32>,
    bits: Vec<Bits>,
    action: Vec<u8>,
    logp: Vec<f32>,
    adv: Vec<f32>,
    target: Vec<f32>,
    grad: Vec<f32>,
    scratch: Scratch,
    sums: Sums,
}

fn make_world(set: Settings, cfg: &Cfg, seed: u64, index: u64) -> World {
    // Scramble (run seed, index) and keep it below TRAIN_SEEDS.
    let mut r = Rng::from_seed(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ index);
    let s = ((r.0 as u64) << 31 ^ r.1 as u64) % TRAIN_SEEDS;
    let mut set = set;
    set.regrow = cfg.regrow.0 + (cfg.regrow.1 - cfg.regrow.0) * r.unit();
    World::new(set, s)
}

impl Trainer {
    pub fn new(cfg: Cfg, set: Settings, hidden: usize, seed: u64) -> Self {
        let shape = Shape { hidden };
        let mut rng = Rng::from_seed(seed ^ 0xA11CE);
        let params = init(shape, &mut rng);
        let n = cfg.worlds * cfg.horizon * set.agents;
        let worlds: Vec<World> = (0..cfg.worlds)
            .into_par_iter()
            .map(|i| {
                let mut w = make_world(set, &cfg, seed, i as u64);
                // Spread the renewals out, so they never all land on one iteration.
                w.tick = (i as i64 * cfg.world_life) / cfg.worlds as i64;
                w
            })
            .collect();
        Trainer {
            m: vec![0.0; params.len()],
            v: vec![0.0; params.len()],
            updates: 0,
            steps: 0,
            seed,
            next_world: cfg.worlds as u64,
            dice: (0..cfg.worlds).map(|i| Rng::from_seed(seed ^ (i as u64) << 20 ^ 0xD1CE)).collect(),
            shuffle: Rng::from_seed(seed ^ 0x5F1E),
            obs: vec![0.0; n * DENSE],
            bits: vec![Bits::default(); n],
            action: vec![0; n],
            logp: vec![0.0; n],
            value: vec![0.0; n],
            reward: vec![0.0; n],
            done: vec![false; n],
            advantage: vec![0.0; n],
            target: vec![0.0; n],
            chunks: vec![],
            cfg,
            shape,
            params,
            set,
            worlds,
        }
    }

    pub fn iterate(&mut self) -> Stats {
        let start = std::time::Instant::now();
        let mut stats = self.rollout();
        stats.seconds_playing = start.elapsed().as_secs_f64();
        self.learn(&mut stats);
        stats.seconds_learning = start.elapsed().as_secs_f64() - stats.seconds_playing;
        self.renew();
        self.steps += self.action.len() as u64;
        stats.steps = self.steps;
        stats
    }

    fn rollout(&mut self) -> Stats {
        let (n, t) = (self.set.agents, self.cfg.horizon);
        let block = n * t;
        let (cfg, shape, params) = (&self.cfg, self.shape, &self.params);
        let per_world: Vec<[f64; 4]> = self
            .worlds
            .par_iter_mut()
            .zip(self.dice.par_iter_mut())
            .zip(self.obs.par_chunks_mut(block * DENSE))
            .zip(self.bits.par_chunks_mut(block))
            .zip(self.action.par_chunks_mut(block))
            .zip(self.logp.par_chunks_mut(block))
            .zip(self.value.par_chunks_mut(block))
            .zip(self.reward.par_chunks_mut(block))
            .zip(self.done.par_chunks_mut(block))
            .zip(self.advantage.par_chunks_mut(block))
            .zip(self.target.par_chunks_mut(block))
            .map_init(
                || (Scratch::default(), vec![0.0f32; n * DENSE], vec![Bits::default(); n], vec![]),
                |(s, tail, tail_bits, found), ((((((((((world, dice), obs), bits), action), logp), value), reward), done), adv), target)| {
                    let mut sum = [0.0f64; 4]; // reward, ages at death, deaths, starved
                    for k in 0..t {
                        let r = k * n..(k + 1) * n;
                        let (ob, bi) = (&mut obs[r.start * DENSE..r.end * DENSE], &mut bits[r.clone()]);
                        for (i, (o, b)) in ob.chunks_exact_mut(DENSE).zip(bi.iter_mut()).enumerate() {
                            world.observe(i, o, b, found);
                        }
                        forward(shape, params, ob, bi, s);
                        for i in 0..n {
                            let row = &mut s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
                            log_softmax(row);
                            let a = sample(row, dice);
                            action[r.start + i] = a as u8;
                            logp[r.start + i] = row[a];
                            value[r.start + i] = s.value[i];
                        }
                        let ages: Vec<i32> = world.age.clone();
                        world.step(&action[r.clone()]);
                        for i in 0..n {
                            let mut w = cfg.reward_alive + cfg.reward_food * (world.gained[i] / FOOD_ENERGY) as f32;
                            let dead = world.died[i] != ALIVE;
                            if world.died[i] == STARVED {
                                w -= cfg.reward_starved;
                                sum[3] += 1.0;
                            }
                            if dead {
                                sum[1] += (ages[i] + 1) as f64;
                                sum[2] += 1.0;
                            }
                            reward[r.start + i] = w;
                            done[r.start + i] = dead;
                            sum[0] += w as f64;
                        }
                        if cfg.share > 0.0 {
                            let mean = reward[r.clone()].iter().sum::<f32>() / n as f32;
                            reward[r].iter_mut().for_each(|w| *w += cfg.share * (mean - *w));
                        }
                    }
                    // Bootstrap from the state after the last tick, then sweep backwards (GAE).
                    for (i, (o, b)) in tail.chunks_exact_mut(DENSE).zip(tail_bits.iter_mut()).enumerate() {
                        world.observe(i, o, b, found);
                    }
                    forward(shape, params, tail, tail_bits, s);
                    for i in 0..n {
                        let (mut next, mut run) = (s.value[i], 0.0f32);
                        for k in (0..t).rev() {
                            let j = k * n + i;
                            let live = !done[j] as u8 as f32;
                            let delta = reward[j] + cfg.gamma * next * live - value[j];
                            run = delta + cfg.gamma * cfg.lambda * live * run;
                            adv[j] = run;
                            target[j] = run + value[j];
                            next = value[j];
                        }
                    }
                    sum
                },
            )
            .collect();
        let mut st = Stats::default();
        let mut tot = [0.0; 4];
        for w in &per_world {
            (0..4).for_each(|i| tot[i] += w[i]);
        }
        st.reward = tot[0] / self.action.len() as f64;
        st.lives = tot[2] as u64;
        st.lifespan = tot[1] / tot[2].max(1.0);
        st.starved = tot[3] / tot[2].max(1.0);

        let len = self.value.len() as f64;
        let mean = |v: &[f32]| v.iter().map(|&x| x as f64).sum::<f64>() / len;
        let var = |v: &[f32], m: f64| v.iter().map(|&x| (x as f64 - m).powi(2)).sum::<f64>() / len;
        let (ma, mt) = (mean(&self.advantage), mean(&self.target));
        let (va, vt) = (var(&self.advantage, ma), var(&self.target, mt));
        st.explained = 1.0 - va / vt.max(1e-12);
        let (ma, sd) = (ma as f32, va.sqrt() as f32 + 1e-8);
        self.advantage.par_iter_mut().for_each(|a| *a = (*a - ma) / sd);
        st
    }

    fn learn(&mut self, st: &mut Stats) {
        let n = self.action.len();
        let mut order: Vec<u32> = (0..n as u32).collect();
        let (mut total, mut seen) = ([0.0f64; 5], 0usize);
        let progress = if self.cfg.total_steps > 0 { self.steps as f64 / self.cfg.total_steps as f64 } else { 0.0 };
        let left = (1.0 - progress).max(0.0) as f32;
        let lr = self.cfg.lr * left;
        let loss = LossCfg { entropy: self.cfg.loss.entropy * left, ..self.cfg.loss };
        for _ in 0..self.cfg.epochs {
            for i in (1..n).rev() {
                order.swap(i, self.shuffle.below(i + 1));
            }
            for batch in order.chunks(self.cfg.minibatch) {
                if batch.len() < self.cfg.minibatch.min(n) {
                    break;
                }
                let pieces = batch.len().div_ceil(CHUNK);
                if self.chunks.len() < pieces {
                    self.chunks.resize_with(pieces, ChunkSpace::default);
                }
                let scale = 1.0 / batch.len() as f32;
                let (shape, params) = (self.shape, &self.params);
                let (obs, bits, action, logp, adv, target) = (&self.obs, &self.bits, &self.action, &self.logp, &self.advantage, &self.target);
                self.chunks[..pieces].par_iter_mut().zip(batch.par_chunks(CHUNK)).for_each(|(c, ids)| {
                    c.obs.clear();
                    ids.iter().for_each(|&i| c.obs.extend_from_slice(&obs[i as usize * DENSE..(i as usize + 1) * DENSE]));
                    c.bits.clear();
                    c.bits.extend(ids.iter().map(|&i| bits[i as usize]));
                    let pick = |src: &[f32], dst: &mut Vec<f32>| {
                        dst.clear();
                        dst.extend(ids.iter().map(|&i| src[i as usize]));
                    };
                    pick(logp, &mut c.logp);
                    pick(adv, &mut c.adv);
                    pick(target, &mut c.target);
                    c.action.clear();
                    c.action.extend(ids.iter().map(|&i| action[i as usize]));
                    c.grad.clear();
                    c.grad.resize(params.len(), 0.0);
                    let b = Batch { obs: &c.obs, bits: &c.bits, action: &c.action, old_logp: &c.logp, advantage: &c.adv, target: &c.target };
                    c.sums = backward(shape, params, &b, loss, scale, &mut c.scratch, &mut c.grad);
                });
                for c in &self.chunks[..pieces] {
                    (0..5).for_each(|i| total[i] += c.sums[i]);
                }
                seen += batch.len();
                self.adam(pieces, lr);
            }
        }
        let k = 1.0 / seen.max(1) as f64;
        st.policy_loss = total[0] * k;
        st.value_loss = total[1] * k;
        st.entropy = total[2] * k;
        st.kl = total[3] * k;
        st.clipped = total[4] * k;
    }

    fn adam(&mut self, pieces: usize, lr: f32) {
        const BLOCK: usize = 4096;
        let (first, rest) = self.chunks[..pieces].split_first_mut().unwrap();
        let grad = &mut first.grad;
        grad.par_chunks_mut(BLOCK).enumerate().for_each(|(b, g)| {
            for c in rest.iter() {
                g.iter_mut().zip(&c.grad[b * BLOCK..]).for_each(|(x, y)| *x += y);
            }
        });
        let norm = grad.iter().map(|&g| g as f64 * g as f64).sum::<f64>().sqrt() as f32;
        let k = if norm > self.cfg.max_grad { self.cfg.max_grad / norm } else { 1.0 };
        self.updates += 1;
        let (b1, b2) = (0.9f32, 0.999f32);
        let c1 = 1.0 - b1.powi(self.updates);
        let c2 = 1.0 - b2.powi(self.updates);
        for (((p, m), v), g) in self.params.iter_mut().zip(&mut self.m).zip(&mut self.v).zip(grad.iter()) {
            let g = g * k;
            *m = b1 * *m + (1.0 - b1) * g;
            *v = b2 * *v + (1.0 - b2) * g * g;
            *p -= lr * (*m / c1) / ((*v / c2).sqrt() + 1e-5);
        }
    }

    /// Old worlds make way for new ones, so the policy cannot learn any map by heart.
    /// This happens only between rollouts, after the value of the last state has been used.
    fn renew(&mut self) {
        let (set, cfg, seed, first) = (self.set, &self.cfg, self.seed, self.next_world);
        let old: Vec<&mut World> = self.worlds.iter_mut().filter(|w| w.tick >= cfg.world_life).collect();
        self.next_world += old.len() as u64;
        old.into_par_iter().enumerate().for_each(|(k, w)| *w = make_world(set, cfg, seed, first + k as u64));
    }
}

pub fn sample(logp: &[f32], dice: &mut Rng) -> usize {
    let mut u = dice.unit() as f32;
    for (a, l) in logp.iter().enumerate() {
        u -= l.exp();
        if u < 0.0 {
            return a;
        }
    }
    logp.len() - 1
}
