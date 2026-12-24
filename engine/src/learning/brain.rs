//! One brain per forager: grown from genes at birth, learning after every step until death.
//!
//! E1  a small network in the genome writes every starting connection from the labels of the two
//!     neurons it joins (after Shuvaev et al. 2024, the genomic bottleneck)
//! E2  streaming actor-critic with eligibility traces, normalised senses and bounded steps (after
//!     Elsayed et al. 2024, Stream-AC with the overshooting-bounded step)
//! E3  the reward is the drop in the body's own needs, whose weights are genes (Keramati & Gutkin 2014)

use crate::agent::body::capacity;
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

pub const WEDGES: usize = 8;
pub const PER_WEDGE: usize = 9;
pub const SELF: usize = 24;
pub const INPUTS: usize = WEDGES * PER_WEDGE + SELF;
pub const HIDDEN: usize = 32;

const LABEL: usize = 14;
const GROW: usize = 10;
/// Three writers (senses to hidden, hidden to actions, hidden to value for the critic share the first
/// kind of rule but not its genes): actor in, actor out, critic in, critic out.
const WRITERS: usize = 4;
const WRITER: usize = (LABEL + 1) * GROW + GROW + 1;
pub const DRIVES: usize = 4; // weight of energy, of cold, learning rate, exploration
pub const GENOME: usize = WRITERS * WRITER + DRIVES;

const PER_NET: usize = INPUTS * HIDDEN + HIDDEN;
pub const ACTOR: usize = PER_NET + HIDDEN * N_ACTIONS + N_ACTIONS;
pub const CRITIC: usize = PER_NET + HIDDEN + 1;

/// Wedge of a direction: the compass step (0..8) closest to it.
#[inline]
fn wedge(dx: f64, dy: f64) -> usize {
    let (ax, ay) = (dx.abs(), dy.abs());
    const T: f64 = 0.414_213_562_373_095;
    let diagonal = ax.min(ay) > T * ax.max(ay);
    match (dx >= 0.0, dy >= 0.0) {
        (true, true) => if diagonal { 1 } else if ax > ay { 0 } else { 2 },
        (false, true) => if diagonal { 3 } else if ay > ax { 2 } else { 4 },
        (false, false) => if diagonal { 5 } else if ax > ay { 4 } else { 6 },
        (true, false) => if diagonal { 7 } else if ay > ax { 6 } else { 0 },
    }
}

impl World {
    pub fn sense(&self, i: usize, out: &mut [f32; INPUTS]) {
        out.fill(0.0);
        let (px, py) = (self.px[i], self.py[i]);
        let reach = SIGHT as f64;
        let put = |out: &mut [f32; INPUTS], w: usize, k: usize, v: f64| {
            let o = &mut out[w * PER_WEDGE + k];
            *o = o.max(v as f32);
        };
        for &(f, d2) in &self.seen[i] {
            let f = f as usize;
            let t = self.foody[f] as usize * self.set.w + self.foodx[f] as usize;
            let near = 1.0 - d2.sqrt() / (reach + 1.0);
            put(out, wedge(self.midx[f] - px, self.midy[f] - py), 0, near * self.worth(i, t));
        }
        for j in 0..self.px.len() {
            if j != i && self.energy[j] > 0.0 {
                let d2 = self.apart2(i, j);
                if d2 <= reach * reach {
                    let k = if self.team[j] == self.team[i] { 1 } else { 2 };
                    put(out, wedge(self.px[j] - px, self.py[j] - py), k, 1.0 - d2.sqrt() / (reach + 1.0));
                }
            }
        }
        if self.told[i] >= 0 {
            let f = self.told[i] as usize;
            let (ex, ey) = (self.midx[f] - px, self.midy[f] - py);
            put(out, wedge(ex, ey), 7, 1.0 / (1.0 + 0.1 * (ex * ex + ey * ey).sqrt()));
        }
        if self.mate[i] >= 0 {
            let j = self.mate[i] as usize;
            put(out, wedge(self.px[j] - px, self.py[j] - py), 8, 1.0);
        }
        let (w, h, here) = (self.set.w as i32, self.set.h as i32, self.tile(i));
        let mine = self.map.level[here] as f32;
        for a in 1..9 {
            let o = &mut out[(a - 1) * PER_WEDGE..a * PER_WEDGE];
            let (sx, sy) = (DX[a].signum() as i32 * (DX[a] != 0.0) as i32, DY[a].signum() as i32 * (DY[a] != 0.0) as i32);
            let (x, y) = (self.tx[i] + sx, self.ty[i] + sy);
            if x < 0 || y < 0 || x >= w || y >= h {
                o[4] = 1.0;
                continue;
            }
            let t = (y * w + x) as usize;
            let d = self.map.level[t] as f32 - mine;
            o[3] = (d * 0.5).clamp(-1.0, 1.0);
            o[4] = (d.abs() > MAX_STEP as f32) as u8 as f32;
            o[5] = (1.0 - SPEED[self.map.ttype[t] as usize] / 1.2) as f32;
            let mut open = 0;
            let (mut cx, mut cy) = (x, y);
            while open < SIGHT && cx >= 0 && cy >= 0 && cx < w && cy < h && self.map.level[(cy * w + cx) as usize] as f32 <= mine + 1.0 {
                open += 1;
                cx += sx;
                cy += sy;
            }
            o[6] = open as f32 / SIGHT as f32;
        }
        let b = &mut out[WEDGES * PER_WEDGE..];
        let cap = capacity(self.age[i]);
        b[0] = (self.energy[i] / cap) as f32;
        b[1] = (self.energy[i] / 100.0) as f32;
        b[2] = self.age[i] as f32 / MAX_AGE as f32;
        b[3] = (self.map.ttype[here] == WATER) as u8 as f32;
        b[4] = self.blocked[i] as u8 as f32;
        b[5] = self.warmth[i] as f32;
        b[6] = crate::world::sunlight::brightness(self.tick) as f32;
        b[7] = self.ready[i] as u8 as f32;
        for g in 0..N_GENES {
            b[8 + g] = self.genes[i][g] as f32;
        }
        b[12] = (px - self.tx[i] as f64 - 0.5) as f32;
        b[13] = (py - self.ty[i] as f64 - 0.5) as f32;
        b[14 + self.last_action[i] as usize] = 1.0;
        b[23] = 1.0;
    }
}

/// Where a neuron sits: its compass direction, its kind as bits, and which layer it is in.
#[derive(Clone, Copy)]
struct Label {
    dir: Option<usize>,
    kind: usize,
}

fn input_label(i: usize) -> Label {
    if i < WEDGES * PER_WEDGE {
        Label { dir: Some(i / PER_WEDGE), kind: i % PER_WEDGE }
    } else if i >= WEDGES * PER_WEDGE + 15 && i < WEDGES * PER_WEDGE + 23 {
        Label { dir: Some(i - WEDGES * PER_WEDGE - 15), kind: 9 }
    } else {
        Label { dir: None, kind: 10 + (i - WEDGES * PER_WEDGE) }
    }
}

fn hidden_label(h: usize) -> Label {
    Label { dir: Some(h % 8), kind: h / 8 }
}

fn action_label(a: usize) -> Label {
    if a == 0 { Label { dir: None, kind: 1 } } else { Label { dir: Some(a - 1), kind: 0 } }
}

/// What the writer is told about a connection: do the two neurons face the same way, does either face
/// any way at all, and the bits of their kinds.
fn describe(a: Label, b: Label) -> [f32; LABEL] {
    let mut v = [0.0; LABEL];
    if let (Some(p), Some(q)) = (a.dir, b.dir) {
        let turn = ((p + 8 - q) % 8) as f32 * std::f32::consts::FRAC_PI_4;
        v[0] = turn.cos();
        v[1] = turn.sin();
        v[2] = (2.0 * turn).cos();
    }
    v[3] = a.dir.is_some() as u8 as f32;
    v[4] = b.dir.is_some() as u8 as f32;
    for k in 0..6 {
        v[5 + k] = if a.kind >> k & 1 == 1 { 1.0 } else { -1.0 };
    }
    for k in 0..3 {
        v[11 + k] = if b.kind >> k & 1 == 1 { 1.0 } else { -1.0 };
    }
    v
}

fn write(genes: &[f32], v: &[f32; LABEL]) -> f32 {
    let mut out = genes[WRITER - 1];
    for g in 0..GROW {
        let w = &genes[g * (LABEL + 1)..(g + 1) * (LABEL + 1)];
        let x: f32 = w[..LABEL].iter().zip(v).map(|(a, b)| a * b).sum::<f32>() + w[LABEL];
        out += genes[(LABEL + 1) * GROW + g] * x / (1.0 + x.abs());
    }
    out
}

pub struct Descriptions {
    first: Vec<[f32; LABEL]>,
    actions: Vec<[f32; LABEL]>,
    value: Vec<[f32; LABEL]>,
}

impl Descriptions {
    pub fn new() -> Self {
        let pairs = |n: usize, f: fn(usize) -> Label, m: usize, g: fn(usize) -> Label| {
            (0..n * m).map(|k| describe(f(k / m), g(k % m))).collect()
        };
        Descriptions {
            first: pairs(INPUTS, input_label, HIDDEN, hidden_label),
            actions: pairs(HIDDEN, hidden_label, N_ACTIONS, action_label),
            value: pairs(HIDDEN, hidden_label, 1, |_| Label { dir: None, kind: 0 }),
        }
    }
}

pub fn founder_genome(rng: &mut Rng) -> Vec<f32> {
    let mut g: Vec<f32> = (0..GENOME).map(|_| 0.7 * rng.normal() as f32).collect();
    for d in &mut g[WRITERS * WRITER..] {
        *d = rng.normal() as f32 * 0.5;
    }
    g
}

pub fn child_genome(a: &[f32], b: &[f32], rate: f64, size: f32, rng: &mut Rng) -> Vec<f32> {
    // Whole hidden units of the writers are inherited together, so working parts stay in one piece.
    let mut out = a.to_vec();
    let mut from_b = false;
    for (k, o) in out.iter_mut().enumerate() {
        if k % (LABEL + 1) == 0 {
            from_b = rng.unit() < 0.5;
        }
        if from_b {
            *o = b[k];
        }
        if rng.unit() < rate {
            *o += size * rng.normal() as f32;
        }
    }
    out
}

struct Net {
    w: Vec<f32>,
    z: Vec<f32>,
    outs: usize,
    // last forward pass
    raw: [f32; HIDDEN],
    act: [f32; HIDDEN],
    scale: f32,
}

const SLOPE: f32 = 0.01;

impl Net {
    fn new(outs: usize) -> Self {
        let n = PER_NET + HIDDEN * outs + outs;
        Net { w: vec![0.0; n], z: vec![0.0; n], outs, raw: [0.0; HIDDEN], act: [0.0; HIDDEN], scale: 1.0 }
    }

    #[inline(always)]
    fn forward(&mut self, x: &[f32; INPUTS], out: &mut [f32]) {
        let (first, rest) = self.w.split_at(INPUTS * HIDDEN);
        let mut h: [f32; HIDDEN] = rest[..HIDDEN].try_into().unwrap();
        for (row, &v) in first.chunks_exact(HIDDEN).zip(x) {
            if v != 0.0 {
                for k in 0..HIDDEN {
                    h[k] += v * row[k];
                }
            }
        }
        let mean = h.iter().sum::<f32>() / HIDDEN as f32;
        let var = h.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / HIDDEN as f32;
        self.scale = 1.0 / (var + 1e-5).sqrt();
        for k in 0..HIDDEN {
            let n = (h[k] - mean) * self.scale;
            self.raw[k] = n;
            self.act[k] = if n > 0.0 { n } else { SLOPE * n };
        }
        let last = &rest[HIDDEN..];
        out.copy_from_slice(&last[HIDDEN * self.outs..]);
        for (row, &v) in last.chunks_exact(self.outs).zip(&self.act) {
            out.iter_mut().zip(row).for_each(|(o, w)| *o += v * w);
        }
    }

    /// Decays the traces and adds the gradient of sum(d * out) with respect to the weights.
    #[inline(always)]
    fn trace(&mut self, x: &[f32; INPUTS], d: &[f32], decay: f32) {
        let outs = self.outs;
        let mut dh = [0.0f32; HIDDEN];
        let last = &self.w[PER_NET..];
        for k in 0..HIDDEN {
            let g: f32 = last[k * outs..(k + 1) * outs].iter().zip(d).map(|(w, d)| w * d).sum();
            dh[k] = if self.raw[k] > 0.0 { g } else { SLOPE * g };
        }
        // Back through the layer norm.
        let mean = dh.iter().sum::<f32>() / HIDDEN as f32;
        let along = dh.iter().zip(&self.raw).map(|(d, n)| d * n).sum::<f32>() / HIDDEN as f32;
        for k in 0..HIDDEN {
            dh[k] = (dh[k] - mean - self.raw[k] * along) * self.scale;
        }
        let (zf, zr) = self.z.split_at_mut(INPUTS * HIDDEN);
        for (row, &v) in zf.chunks_exact_mut(HIDDEN).zip(x) {
            for k in 0..HIDDEN {
                row[k] = decay * row[k] + v * dh[k];
            }
        }
        let (zb, zl) = zr.split_at_mut(HIDDEN);
        for k in 0..HIDDEN {
            zb[k] = decay * zb[k] + dh[k];
        }
        let (zw, zo) = zl.split_at_mut(HIDDEN * outs);
        for (row, &v) in zw.chunks_exact_mut(outs).zip(&self.act) {
            row.iter_mut().zip(d).for_each(|(z, d)| *z = decay * *z + v * d);
        }
        zo.iter_mut().zip(d).for_each(|(z, d)| *z = decay * *z + d);
    }

    /// The bounded step: never overshoots, whatever the size of the error or the trace.
    #[inline(always)]
    fn learn(&mut self, delta: f32, alpha: f32, kappa: f32) {
        let size: f32 = self.z.iter().map(|z| z.abs()).sum();
        let step = alpha / (alpha * kappa * delta.abs().max(1.0) * size).max(1.0) * delta;
        self.w.iter_mut().zip(&self.z).for_each(|(w, z)| *w += step * z);
    }
}

pub struct Brain {
    pub genome: Vec<f32>,
    actor: Net,
    critic: Net,
    mean: [f32; INPUTS],
    spread: [f32; INPUTS],
    count: f32,
    x: [f32; INPUTS],
    action: usize,
    probs: [f32; N_ACTIONS],
    value: f32,
    drive: f32,
    started: bool,
    // reward scaling
    ret: f32,
    ret_mean: f32,
    ret_var: f32,
    ret_n: f32,
}

#[derive(Clone, Copy)]
pub struct Learn {
    pub on: bool,
    pub gamma: f32,
    pub lambda: f32,
    pub alpha: f32,
    pub entropy: f32,
}

impl Brain {
    pub fn grow(genome: Vec<f32>, d: &Descriptions) -> Self {
        let mut b = Brain {
            actor: Net::new(N_ACTIONS), critic: Net::new(1), mean: [0.0; INPUTS], spread: [0.0; INPUTS], count: 0.0,
            x: [0.0; INPUTS], action: 0, probs: [0.0; N_ACTIONS], value: 0.0, drive: 0.0, started: false,
            ret: 0.0, ret_mean: 0.0, ret_var: 0.0, ret_n: 0.0, genome,
        };
        let part = |k: usize| k * WRITER..(k + 1) * WRITER;
        let scale = 1.0 / (INPUTS as f32).sqrt();
        for (w, v) in b.actor.w.iter_mut().zip(&d.first) {
            *w = scale * write(&b.genome[part(0)], v);
        }
        for (w, v) in b.actor.w[PER_NET..].iter_mut().zip(&d.actions) {
            *w = 0.5 * write(&b.genome[part(1)], v);
        }
        for (w, v) in b.critic.w.iter_mut().zip(&d.first) {
            *w = scale * write(&b.genome[part(2)], v);
        }
        for (w, v) in b.critic.w[PER_NET..].iter_mut().zip(&d.value) {
            *w = 0.1 * write(&b.genome[part(3)], v);
        }
        b
    }

    /// How badly the body wants something: weighted distance from its evolved set points.
    fn need(&self, world: &World, i: usize) -> f32 {
        let g = &self.genome[WRITERS * WRITER..];
        let want = |v: f32| (0.7 * v).exp().min(8.0);
        let hunger = (1.0 - (world.energy[i] / capacity(world.age[i])) as f32).max(0.0);
        let cold = (1.0 - crate::world::sunlight::brightness(world.tick) as f32) * (1.0 - world.warmth[i] as f32);
        want(g[0]) * hunger * hunger + 0.02 * want(g[1]) * cold
    }

    /// Look, learn from what the last action led to, and choose the next one.
    #[inline(always)]
    fn live_any(&mut self, world: &World, i: usize, cfg: Learn, dice: &mut Rng) -> u8 {
        let mut x = [0.0; INPUTS];
        world.sense(i, &mut x);
        if cfg.on {
            self.count += 1.0;
            for k in 0..INPUTS {
                let d = x[k] - self.mean[k];
                self.mean[k] += d / self.count;
                self.spread[k] += d * (x[k] - self.mean[k]);
            }
        }
        let drive = self.need(world, i);
        let mut v = [0.0];
        let g = &self.genome[WRITERS * WRITER..];
        let plastic = cfg.alpha * (1.0 / (1.0 + (-2.0 * g[2]).exp()));
        self.critic.forward(&x, &mut v);
        if cfg.on && self.started {
            let reward = self.scaled(self.drive - drive, cfg.gamma);
            let delta = reward + cfg.gamma * v[0] - self.value;
            self.update(delta, plastic, cfg);
            self.critic.forward(&x, &mut v);
        }
        let mut z = [0.0; N_ACTIONS];
        self.actor.forward(&x, &mut z);
        let top = z.iter().cloned().fold(f32::MIN, f32::max);
        let mut sum = 0.0;
        for a in 0..N_ACTIONS {
            self.probs[a] = (z[a] - top).exp();
            sum += self.probs[a];
        }
        let mut u = dice.unit() as f32 * sum;
        self.action = N_ACTIONS - 1;
        for a in 0..N_ACTIONS {
            u -= self.probs[a];
            if u < 0.0 {
                self.action = a;
                break;
            }
        }
        self.probs.iter_mut().for_each(|p| *p /= sum);
        self.x = x;
        self.value = v[0];
        self.drive = drive;
        self.started = true;
        self.action as u8
    }

    fn scaled(&mut self, r: f32, gamma: f32) -> f32 {
        self.ret = gamma * self.ret + r;
        self.ret_n += 1.0;
        let d = self.ret - self.ret_mean;
        self.ret_mean += d / self.ret_n;
        self.ret_var += d * (self.ret - self.ret_mean);
        let var = if self.ret_n < 2.0 { 1.0 } else { self.ret_var / (self.ret_n - 1.0) };
        r / (var + 1e-6).sqrt()
    }

    #[inline(always)]
    fn update(&mut self, delta: f32, alpha: f32, cfg: Learn) {
        // Gradient of log pi(a) + tau * sign(delta) * H(pi) with respect to the logits.
        let h: f32 = -self.probs.iter().map(|p| p * (p + 1e-9).ln()).sum::<f32>();
        let mut d = [0.0; N_ACTIONS];
        for a in 0..N_ACTIONS {
            let p = self.probs[a];
            d[a] = (a == self.action) as u8 as f32 - p - cfg.entropy * delta.signum() * p * ((p + 1e-9).ln() + h);
        }
        let decay = cfg.gamma * cfg.lambda;
        let x = self.x;
        // Forward activations of both nets still belong to the last step's input only for the actor.
        self.actor.trace(&x, &d, decay);
        let mut again = [0.0];
        self.critic.forward(&x, &mut again);
        self.critic.trace(&x, &[1.0], decay);
        self.actor.learn(delta, alpha, 3.0);
        self.critic.learn(delta, alpha, 2.0);
    }

    pub fn live(&mut self, world: &World, i: usize, cfg: Learn, dice: &mut Rng) -> u8 {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: the processor was just asked.
            return unsafe { self.live_avx2(world, i, cfg, dice) };
        }
        self.live_any(world, i, cfg, dice)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn live_avx2(&mut self, world: &World, i: usize, cfg: Learn, dice: &mut Rng) -> u8 {
        self.live_any(world, i, cfg, dice)
    }

    /// Death ends the story: the last thing done led here.
    pub fn end(&mut self, starved: bool, cfg: Learn) {
        if cfg.on && self.started {
            let r = if starved { -1.0 } else { 0.0 };
            let reward = self.scaled(r, cfg.gamma);
            self.update(reward - self.value, cfg.alpha, cfg);
        }
    }
}
