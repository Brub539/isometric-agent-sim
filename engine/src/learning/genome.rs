//! The genes of a brain. They do not list its connections; they give every neuron an identity of six
//! numbers, and a few small tables of rules turn the identities of two neurons into the strength of the
//! connection between them (after Barabasi & Barabasi 2020, "A Genetic Model of the Connectome"). About
//! 1,300 genes write about 6,900 connections, and a mutation in one identity changes everything that
//! neuron is connected to, in step.
//!
//! What a brain learns in life never comes back here.

use super::mind::{NEEDS, PULL, ROWS, VALUE_ROWS, WANTS};
use crate::rng::Rng;
use crate::settings::*;

pub const HIDDEN: usize = 32;
pub const VALUE_HIDDEN: usize = 16;
pub const MEMORY: usize = 16;
/// What can be done right here: rest, and the fifteen things after the eight steps.
pub const OUT: usize = N_ACTIONS - 8;
/// Signals that can open or close learning.
pub const CHEM: usize = 8;

const ID: usize = 6;
const NEURONS: usize = PLACE + SELF + MEMORY + HIDDEN + OUT + 1 + VALUE_HIDDEN;
const RULES: usize = 5 * ID * ID + ID * CHEM;
/// Share of a mistake that one step of learning takes back, for a brain with average genes.
const RATE: f32 = 0.05;
const TEMPERS: usize = 17 + MEMORY;
pub const GENES: usize = NEURONS * ID + RULES + TEMPERS;

type Id = [f32; ID];

#[derive(Clone)]
pub struct Genome(pub Vec<f32>);

/// Character: what a brain wants, how fast it learns, how far it looks ahead.
#[derive(Clone, Copy)]
pub struct Temper {
    /// Weight of hunger, thirst, cold, hurt, tiredness, loneliness and nausea.
    pub wants: [f32; NEEDS],
    pub sweet: f32,
    pub bitter: f32,
    pub curiosity: f32,
    pub explore: f32,
    pub imitate: f32,
    pub rate: f32,
    pub gamma: f32,
    pub lambda: f32,
    pub forget: f32,
    pub units: usize,
    pub keep: [f32; MEMORY],
}

/// A brain at birth.
pub struct Blueprint {
    pub actor: Vec<[f32; HIDDEN]>,
    pub act: Vec<[f32; OUT]>,
    pub act_bias: [f32; OUT],
    pub habit: Vec<[f32; OUT]>,
    pub lure: [f32; PULL],
    pub stride: [f32; HIDDEN],
    pub stride_bias: f32,
    pub critic: Vec<[f32; VALUE_HIDDEN]>,
    pub recall: Vec<[f32; MEMORY]>,
    pub gates: [[f32; HIDDEN]; CHEM],
    pub temper: Temper,
}

impl Genome {
    pub fn founder(rng: &mut Rng) -> Self {
        Genome((0..GENES).map(|_| 0.7 * rng.normal() as f32).collect())
    }

    /// A child's genome. A neuron's identity comes whole from one parent, so working parts stay together.
    pub fn child(a: &Genome, b: &Genome, rate: f64, size: f32, rng: &mut Rng) -> Self {
        let mut from_b = false;
        let mix = a.0.iter().zip(&b.0).enumerate().map(|(k, (&x, &y))| {
            if k % ID == 0 || k >= NEURONS * ID + RULES {
                from_b = rng.unit() < 0.5;
            }
            let v = if from_b { y } else { x };
            if rng.unit() < rate { (v + size * rng.normal() as f32).clamp(-4.0, 4.0) } else { v }
        });
        Genome(mix.collect())
    }

    fn ids(&self) -> &[Id] {
        self.0[..NEURONS * ID].as_chunks().0
    }

    /// Rule table n turned into one row for each of the receiving neurons: rules x identity.
    fn toward<const C: usize>(&self, n: usize, to: &[Id], scale: f32) -> [[f32; C]; ID] {
        let table = &self.0[NEURONS * ID + n * ID * ID..][..ID * ID];
        let mut out = [[0.0; C]; ID];
        for g in 0..ID {
            for (c, id) in to.iter().enumerate() {
                out[g][c] = scale * (0..ID).map(|h| table[g * ID + h] * id[h]).sum::<f32>();
            }
        }
        out
    }

    pub fn express(&self, parts: u32) -> Blueprint {
        let ids = self.ids();
        let inputs = &ids[..ROWS];
        let hidden = &ids[ROWS..ROWS + HIDDEN];
        let out = &ids[ROWS + HIDDEN..ROWS + HIDDEN + OUT];
        let step = &ids[ROWS + HIDDEN + OUT..][..1];
        let value = &ids[ROWS + HIDDEN + OUT + 1..];
        fn join<const C: usize>(from: &Id, to: &[[f32; C]; ID]) -> [f32; C] {
            let mut w = [0.0; C];
            for (x, row) in from.iter().zip(to) {
                for c in 0..C {
                    w[c] += x * row[c];
                }
            }
            w
        }
        let to_hidden = self.toward(0, hidden, 0.12);
        let to_out = self.toward(1, out, 0.10);
        let to_step = self.toward::<1>(1, step, 0.10);
        let to_value = self.toward(2, value, 0.10);
        let straight = self.toward(4, out, 0.10);
        let straight_on = self.toward::<1>(4, step, 0.10);
        let to_memory = self.toward(3, &inputs[PLACE + SELF..], 0.10);
        let actor: Vec<[f32; HIDDEN]> = inputs.iter().map(|i| join(i, &to_hidden)).collect();
        let critic: Vec<[f32; VALUE_HIDDEN]> = (0..VALUE_ROWS)
            .map(|k| join(&inputs[if k < PLACE { k } else { k - PLACE }], &to_value))
            .collect();
        let chem = &self.0[NEURONS * ID + 5 * ID * ID..][..ID * CHEM];
        let mut gates = [[0.0; HIDDEN]; CHEM];
        for (k, id) in hidden.iter().enumerate() {
            for c in 0..CHEM {
                gates[c][k] = 0.7 * (0..ID).map(|h| id[h] * chem[h * CHEM + c]).sum::<f32>();
            }
        }
        Blueprint {
            actor,
            act: hidden.iter().map(|h| join(h, &to_out)).collect(),
            act_bias: join(&inputs[PLACE + SELF - 1], &to_out),
            habit: inputs[..PLACE].iter().map(|i| join(i, &straight)).collect(),
            lure: std::array::from_fn(|k| if k < PLACE { join(&inputs[k], &straight_on)[0] } else { 0.0 }),
            stride: std::array::from_fn(|h| join(&hidden[h], &to_step)[0]),
            stride_bias: join(&inputs[PLACE + SELF - 1], &to_step)[0],
            critic,
            recall: hidden.iter().map(|h| join(h, &to_memory)).collect(),
            gates,
            temper: self.temper(parts),
        }
    }

    fn temper(&self, parts: u32) -> Temper {
        let t = &self.0[NEURONS * ID + RULES..];
        // Without evolved wants everybody weighs their needs the same, as a programmer would set them.
        let own = if parts & WANTS != 0 { 1.0 } else { 0.0 };
        let around = |base: f32, gene: f32, spread: f32| base * (spread * gene).exp();
        let mut wants = [1.0, 1.0, 0.5, 1.5, 0.05, 0.02, 0.5];
        let genes = t[..NEEDS - 1].iter().chain(&t[16 + MEMORY..]);
        for (w, g) in wants.iter_mut().zip(genes) {
            *w = around(*w, own * g, 1.0);
        }
        let mut keep = [0.0; MEMORY];
        for (m, k) in keep.iter_mut().enumerate() {
            *k = 1.0 - around((-0.4 * m as f32).exp() * 0.6, t[16 + m], 0.5).min(0.9);
        }
        Temper {
            wants,
            sweet: around(0.03, own * t[6], 1.0),
            bitter: around(0.10, own * t[7], 1.0),
            curiosity: around(0.02, own * t[8], 1.0),
            explore: around(0.002, t[9], 1.0),
            imitate: around(0.10, t[10], 1.0).min(1.0),
            rate: around(RATE, t[11], 1.0).min(1.0),
            gamma: 1.0 - around(0.01, t[12], 0.5).clamp(0.001, 0.1),
            lambda: 1.0 - around(0.15, t[13], 0.5).clamp(0.01, 0.9),
            forget: around(0.0007, t[14], 1.0),
            units: 8 * (1 + (4.0 / (1.0 + (-t[15] - 0.5).exp())) as usize).min(4),
            keep,
        }
    }
}
