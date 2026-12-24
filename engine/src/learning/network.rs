//! A two-hidden-layer actor-critic with hand-written gradients.
//!
//! All parameters live in one flat vector, in this order (weights are input x output, row-major):
//! W1 b1 W2 b2 Wpolicy bpolicy Wvalue bvalue. isosim/policy.py reads the same layout.

use crate::world::{Bits, DENSE, N_ACTIONS, OBS};
use matrixmultiply::sgemm;

#[derive(Clone, Copy)]
pub struct Shape {
    pub hidden: usize,
}

pub struct Offsets {
    w1: usize,
    b1: usize,
    w2: usize,
    b2: usize,
    wp: usize,
    bp: usize,
    wv: usize,
    bv: usize,
    pub len: usize,
}

impl Shape {
    pub fn offsets(self) -> Offsets {
        let h = self.hidden;
        let w1 = 0;
        let b1 = w1 + OBS * h;
        let w2 = b1 + h;
        let b2 = w2 + h * h;
        let wp = b2 + h;
        let bp = wp + h * N_ACTIONS;
        let wv = bp + N_ACTIONS;
        let bv = wv + h;
        Offsets { w1, b1, w2, b2, wp, bp, wv, bv, len: bv + 1 }
    }

    pub fn from_len(len: usize) -> Option<Self> {
        (1..=1024).map(|hidden| Shape { hidden }).find(|s| s.offsets().len == len)
    }
}

/// Calls `f` with the position of every set bit.
#[inline]
fn each_bit(bits: &Bits, mut f: impl FnMut(usize)) {
    for (w, &word) in bits.iter().enumerate() {
        let mut word = word;
        while word != 0 {
            f(w * 64 + word.trailing_zeros() as usize);
            word &= word - 1;
        }
    }
}

/// c = beta c + a b, with optional transposes, all row-major.
#[allow(clippy::too_many_arguments)]
fn mul(m: usize, k: usize, n: usize, a: &[f32], ta: bool, b: &[f32], tb: bool, beta: f32, c: &mut [f32]) {
    assert!(a.len() >= m * k && b.len() >= k * n && c.len() >= m * n);
    let (rsa, csa) = if ta { (1, m as isize) } else { (k as isize, 1) };
    let (rsb, csb) = if tb { (1, k as isize) } else { (n as isize, 1) };
    // SAFETY: the assert above covers every index these strides reach.
    unsafe {
        sgemm(m, k, n, 1.0, a.as_ptr(), rsa, csa, b.as_ptr(), rsb, csb, beta, c.as_mut_ptr(), n as isize, 1);
    }
}

#[derive(Default)]
pub struct Scratch {
    h1: Vec<f32>,
    h2: Vec<f32>,
    pub logits: Vec<f32>,
    pub value: Vec<f32>,
    d1: Vec<f32>,
    d2: Vec<f32>,
    dlogits: Vec<f32>,
    dvalue: Vec<f32>,
}

fn add_bias_relu(x: &mut [f32], bias: &[f32], relu: bool) {
    for row in x.chunks_exact_mut(bias.len()) {
        for (v, b) in row.iter_mut().zip(bias) {
            *v += b;
            if relu {
                *v = v.max(0.0);
            }
        }
    }
}

/// Fills `s.logits` (n x actions) and `s.value` (n).
pub fn forward(shape: Shape, p: &[f32], obs: &[f32], bits: &[Bits], s: &mut Scratch) {
    let (h, n, o) = (shape.hidden, bits.len(), shape.offsets());
    s.h1.resize(n * h, 0.0);
    s.h2.resize(n * h, 0.0);
    s.logits.resize(n * N_ACTIONS, 0.0);
    s.value.resize(n, 0.0);
    mul(n, DENSE, h, obs, false, &p[o.w1..o.b1], false, 0.0, &mut s.h1);
    let sparse = &p[o.w1 + DENSE * h..o.b1];
    for (row, bits) in s.h1.chunks_exact_mut(h).zip(bits) {
        each_bit(bits, |j| row.iter_mut().zip(&sparse[j * h..(j + 1) * h]).for_each(|(v, w)| *v += w));
    }
    add_bias_relu(&mut s.h1, &p[o.b1..o.w2], true);
    mul(n, h, h, &s.h1, false, &p[o.w2..o.b2], false, 0.0, &mut s.h2);
    add_bias_relu(&mut s.h2, &p[o.b2..o.wp], true);
    mul(n, h, N_ACTIONS, &s.h2, false, &p[o.wp..o.bp], false, 0.0, &mut s.logits);
    add_bias_relu(&mut s.logits, &p[o.bp..o.wv], false);
    mul(n, h, 1, &s.h2, false, &p[o.wv..o.bv], false, 0.0, &mut s.value);
    s.value.iter_mut().for_each(|v| *v += p[o.bv]);
}

/// Turns one row of logits into log-probabilities.
pub fn log_softmax(row: &mut [f32]) {
    let top = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let sum: f32 = row.iter().map(|z| (z - top).exp()).sum();
    let log_sum = sum.ln() + top;
    row.iter_mut().for_each(|z| *z -= log_sum);
}

pub struct Batch<'a> {
    pub obs: &'a [f32],
    pub bits: &'a [Bits],
    pub action: &'a [u8],
    pub old_logp: &'a [f32],
    pub advantage: &'a [f32],
    pub target: &'a [f32],
}

#[derive(Clone, Copy)]
pub struct LossCfg {
    pub clip: f32,
    pub value: f32,
    pub entropy: f32,
}

/// Sums over the batch: policy loss, value loss, entropy, approximate KL, clipped count.
pub type Sums = [f64; 5];

/// Adds the PPO loss gradient, scaled by `scale`, to `grad`.
pub fn backward(shape: Shape, p: &[f32], b: &Batch, cfg: LossCfg, scale: f32, s: &mut Scratch, grad: &mut [f32]) -> Sums {
    forward(shape, p, b.obs, b.bits, s);
    let (h, n, o) = (shape.hidden, b.action.len(), shape.offsets());
    s.dlogits.resize(n * N_ACTIONS, 0.0);
    s.dvalue.resize(n, 0.0);
    let mut sums = [0.0f64; 5];
    for i in 0..n {
        let row = &mut s.logits[i * N_ACTIONS..(i + 1) * N_ACTIONS];
        log_softmax(row);
        let a = b.action[i] as usize;
        let log_ratio = row[a] - b.old_logp[i];
        let ratio = log_ratio.exp();
        let adv = b.advantage[i];
        let plain = ratio * adv;
        let clipped = ratio.clamp(1.0 - cfg.clip, 1.0 + cfg.clip) * adv;
        let entropy: f32 = -row.iter().map(|l| l.exp() * l).sum::<f32>();
        // The clipped branch is flat, so only the plain one passes a gradient.
        let g = if plain <= clipped { -plain } else { 0.0 };
        for (j, d) in s.dlogits[i * N_ACTIONS..(i + 1) * N_ACTIONS].iter_mut().enumerate() {
            let prob = row[j].exp();
            let hit = (j == a) as u8 as f32;
            *d = scale * (g * (hit - prob) + cfg.entropy * prob * (row[j] + entropy));
        }
        let err = s.value[i] - b.target[i];
        s.dvalue[i] = scale * cfg.value * err;
        sums[0] -= plain.min(clipped) as f64;
        sums[1] += 0.5 * (err * err) as f64;
        sums[2] += entropy as f64;
        sums[3] += ((ratio - 1.0) - log_ratio) as f64;
        sums[4] += ((ratio - 1.0).abs() > cfg.clip) as u8 as f64;
    }

    let add_rows = |d: &[f32], bias: &mut [f32]| {
        for row in d.chunks_exact(bias.len()) {
            bias.iter_mut().zip(row).for_each(|(g, v)| *g += v);
        }
    };
    mul(h, n, N_ACTIONS, &s.h2, true, &s.dlogits, false, 1.0, &mut grad[o.wp..o.bp]);
    add_rows(&s.dlogits, &mut grad[o.bp..o.wv]);
    mul(h, n, 1, &s.h2, true, &s.dvalue, false, 1.0, &mut grad[o.wv..o.bv]);
    add_rows(&s.dvalue, &mut grad[o.bv..]);

    s.d2.resize(n * h, 0.0);
    mul(n, N_ACTIONS, h, &s.dlogits, false, &p[o.wp..o.bp], true, 0.0, &mut s.d2);
    mul(n, 1, h, &s.dvalue, false, &p[o.wv..o.bv], true, 1.0, &mut s.d2);
    s.d2.iter_mut().zip(&s.h2).for_each(|(d, &a)| *d = if a > 0.0 { *d } else { 0.0 });
    mul(h, n, h, &s.h1, true, &s.d2, false, 1.0, &mut grad[o.w2..o.b2]);
    add_rows(&s.d2, &mut grad[o.b2..o.wp]);

    s.d1.resize(n * h, 0.0);
    mul(n, h, h, &s.d2, false, &p[o.w2..o.b2], true, 0.0, &mut s.d1);
    s.d1.iter_mut().zip(&s.h1).for_each(|(d, &a)| *d = if a > 0.0 { *d } else { 0.0 });
    mul(DENSE, n, h, b.obs, true, &s.d1, false, 1.0, &mut grad[o.w1..o.b1]);
    let sparse = &mut grad[o.w1 + DENSE * h..o.b1];
    for (row, bits) in s.d1.chunks_exact(h).zip(b.bits) {
        each_bit(bits, |j| sparse[j * h..(j + 1) * h].iter_mut().zip(row).for_each(|(g, d)| *g += d));
    }
    add_rows(&s.d1, &mut grad[o.b1..o.w2]);
    sums
}

pub fn init(shape: Shape, rng: &mut crate::rng::Rng) -> Vec<f32> {
    let (h, o) = (shape.hidden, shape.offsets());
    let mut p = vec![0.0; o.len];
    let mut fill = |r: std::ops::Range<usize>, std: f64| {
        for v in &mut p[r] {
            let u = rng.unit().max(1e-12);
            *v = (std * (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * rng.unit()).cos()) as f32;
        }
    };
    fill(o.w1..o.b1, (2.0 / OBS as f64).sqrt());
    fill(o.w2..o.b2, (2.0 / h as f64).sqrt());
    fill(o.wp..o.bp, 0.01 / (h as f64).sqrt()); // start close to uniform
    fill(o.wv..o.bv, 1.0 / (h as f64).sqrt());
    p
}
