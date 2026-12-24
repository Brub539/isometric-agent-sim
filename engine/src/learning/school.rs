//! Instincts by gradient. One genome is trained with PPO, not by changing the brain that grows from it but by
//! changing the genes, through the same growth rules that every newborn follows. What comes out is a founder
//! like any other: it can be inherited, mutated and mixed, and the brain it grows goes on learning in life.
//!
//! Evolution alone gets there too, but it needs a whole life to grade a genome with one number. A gradient
//! says for each act, and for each gene, which way was better.

use rayon::prelude::*;

use super::colony::THOUGHT;
use super::genome::{Genome, BRAIN, GENES, MEMORY};
use super::mind::{Mind, REMEMBERS, WANTS};
use super::ppo::{Batch, Pupil, Scratch, LOOK};
use crate::agent::senses::Senses;
use crate::settings::*;

const PARTS: u32 = WANTS | REMEMBERS;

pub struct Schooled {
    genes: Vec<f32>,
    mind: Mind,
}

impl Schooled {
    pub fn new(genome: &Genome) -> Self {
        Schooled { genes: genome.0.clone(), mind: Mind::grow(genome, PARTS) }
    }
}

fn read(look: &[f32], mask: u32, s: &mut Senses) -> ([f32; MEMORY], [bool; N_ACTIONS]) {
    let (places, rest) = look.split_at(PLACES * PLACE);
    s.places.as_flattened_mut().copy_from_slice(places);
    s.me.copy_from_slice(&rest[..SELF]);
    (rest[SELF..].try_into().unwrap(), std::array::from_fn(|a| mask >> a & 1 == 1))
}

impl Pupil for Schooled {
    const RATE: f32 = 3e-3;
    const THINKING: f64 = THOUGHT * 32.0;

    fn connections(&self) -> usize {
        Mind::WEIGHTS
    }

    fn genes(&self) -> &[f32] {
        &self.genes
    }

    fn genes_mut(&mut self) -> &mut [f32] {
        &mut self.genes
    }

    fn regrow(&mut self) {
        self.mind = Mind::grow(&Genome(self.genes.clone()), PARTS);
    }

    fn forward(&self, looks: &[f32], masks: &[u32], s: &mut Scratch) {
        s.logits.clear();
        s.value.clear();
        s.next.clear();
        let mut senses = Senses::default();
        for (look, &mask) in looks.chunks_exact(LOOK).zip(masks) {
            let (memory, possible) = read(look, mask, &mut senses);
            let (probs, value, next) = self.mind.answer(&senses, &memory, &possible);
            s.logits.extend(probs.iter().zip(&possible).map(|(p, &ok)| if ok { p.max(1e-30).ln() } else { -1e9 }));
            s.value.push(value);
            s.next.push(next);
        }
    }

    fn backward(&self, b: &Batch, bonus: f32, scale: f32, _: &mut Scratch, grad: &mut [f32]) {
        let mut senses = Senses::default();
        for (i, look) in b.looks.chunks_exact(LOOK).enumerate() {
            let (memory, possible) = read(look, b.masks[i], &mut senses);
            self.mind.slopes(&senses, &memory, &possible, grad, |probs, value| {
                let row: [f32; N_ACTIONS] = std::array::from_fn(|a| if possible[a] { probs[a].max(1e-30).ln() } else { -1e9 });
                b.wants(i, &row, value, bonus, scale)
            });
        }
    }

    /// Every connection is linear in each single gene but for the few that set its sharpness, so the
    /// difference between two grown brains gives the exact slope, with no separate rule to keep in step.
    fn pull(&self, grad: Vec<f32>) -> Vec<f32> {
        const NUDGE: f32 = 0.05;
        (0..GENES)
            .into_par_iter()
            .with_min_len(64)
            .map_init(
                || Genome(self.genes.clone()),
                |g, k| {
                    if k >= BRAIN {
                        return 0.0;
                    }
                    let [up, down] = [NUDGE, -NUDGE].map(|by| {
                        g.0[k] = self.genes[k] + by;
                        Mind::born_with(&g.express(PARTS))
                    });
                    g.0[k] = self.genes[k];
                    up.iter().zip(&down).zip(&grad).map(|((u, d), g)| (u - d) * g).sum::<f32>() / (2.0 * NUDGE)
                },
            )
            .collect()
    }
}

#[test]
fn gradients_are_slopes() {
    let mut dice = crate::rng::Rng::from_seed(9);
    let genome = Genome::founder(&mut dice);
    super::ppo::check_slopes(Schooled::new(&genome), (0..BRAIN).step_by(7), 40);
}
