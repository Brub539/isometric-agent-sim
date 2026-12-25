//! Proximal policy optimisation (Schulman et al. 2017) on living islands, where everyone shares one
//! network.

use rayon::prelude::*;

use super::adam::Adam;
use super::critic;
use super::experience::{roll, weigh, Moment, Roll};
use super::lesson::relive;
use crate::brain::genome::*;
use crate::evolution::population::{Customs, Population};
use crate::rng::Rng;
use crate::settings::*;

#[derive(Clone, Copy)]
pub struct Recipe {
    pub islands: usize,
    /// Ticks between two updates, a multiple of STRETCH.
    pub ticks: usize,
    pub rate: f32,
    pub gamma: f32,
    pub lambda: f32,
    pub clip: f32,
    pub entropy: f32,
    pub epochs: usize,
    /// Parts that each epoch is cut into.
    pub batches: usize,
    /// A control: praise and blame are dealt out at random, so nothing can be learned from them.
    pub blind: bool,
}

pub const RECIPE: Recipe = Recipe {
    islands: 64,
    ticks: 64,
    rate: 1e-3,
    gamma: 0.998,
    lambda: 0.95,
    clip: 0.2,
    entropy: 0.01,
    epochs: 3,
    batches: 8,
    blind: false,
};
/// Ticks that memory is trained through.
pub const STRETCH: usize = 32;
/// Numbers in the state of a trainer.
pub const STATE: usize = GENES + critic::SIZE + Adam::saved(GENES) + Adam::saved(critic::SIZE) + 1;

pub struct Trainer {
    pub recipe: Recipe,
    pub genome: Genome,
    islands: Vec<Population>,
    critic: Vec<f32>,
    policy_steps: Adam,
    critic_steps: Adam,
    dice: Rng,
    pub steps: u64,
    /// Updates in which only the critic learns, so that a brain from elsewhere is not judged by one
    /// that knows nothing yet.
    pub listening: u32,
}

/// What one update did.
#[derive(Clone, Copy, Default, Debug)]
pub struct Progress {
    /// Mean number alive on an island.
    pub people: f64,
    pub life: f64,
    pub reward: f64,
    /// Share of the variance of the returns that the critic foresaw.
    pub foresight: f64,
    pub entropy: f64,
    /// Share of the time spent on each act, and deaths by cause.
    pub acts: [f64; CHOICES],
    pub deaths: [f64; CAUSES],
}

/// With fewer than this many on an island newcomers arrive, or untrained peoples would be gone at
/// once.
const LEAST: usize = 8;

impl Trainer {
    /// An untrained brain on small islands with families. It holds no strong views, so that it tries
    /// everything.
    pub fn untrained(seed: u64, recipe: Recipe, parts: u32, mind: u32) -> Self {
        let mut brain = random(&mut Rng::from_seed(seed));
        brain[ACT..STORE].iter_mut().for_each(|v| *v *= 0.1);
        let set = Settings { w: 32, h: 32, shape: 0, founders: LEAST, parts };
        let customs = Customs { mind, least: LEAST, head_start: true, ..Customs::default() };
        Trainer::new(set, seed, brain, customs, recipe)
    }

    /// Goes on from a brain whose critic is lost.
    pub fn go_on_from(&mut self, brain: &[f32]) {
        self.genome.copy_from_slice(brain);
        self.listening = 20;
        self.share();
    }

    pub fn new(set: Settings, seed: u64, genome: Genome, customs: Customs, recipe: Recipe) -> Self {
        let mut dice = Rng::from_seed(seed ^ 0x9909);
        let customs = Customs { frozen: true, ..customs };
        let seeds: Vec<u64> = (0..recipe.islands).map(|_| (dice.unit() * 4e18) as u64).collect();
        let grow = |s: u64| {
            let mut p = Population::new(set, s, vec![], customs);
            // Each island is at another time of the year, so that every update has seen all
            // seasons.
            p.world.tick = (s % YEAR as u64) as i32;
            p.share(&genome);
            p
        };
        Trainer {
            islands: seeds.into_par_iter().map(grow).collect(),
            critic: critic::begin(&mut dice),
            policy_steps: Adam::new(GENES),
            critic_steps: Adam::new(critic::SIZE),
            recipe,
            genome,
            dice,
            steps: 0,
            listening: 0,
        }
    }

    pub fn update(&mut self) -> Progress {
        let (ticks, gamma, critic) = (self.recipe.ticks, self.recipe.gamma, &self.critic);
        let rolls: Vec<Roll> = self
            .islands
            .par_iter_mut()
            .with_max_len(1)
            .map(|p| roll(p, ticks, critic, gamma))
            .collect();
        let deaths = std::array::from_fn(|c| rolls.iter().map(|r| r.deaths[c]).sum());
        let mut lives: Vec<Vec<Moment>> = vec![];
        for roll in rolls {
            for (mut row, after) in roll.rows.into_iter().zip(roll.after) {
                weigh(&mut row, after, &self.recipe);
                if !row.is_empty() {
                    lives.push(row);
                }
            }
        }
        let count = lives.iter().flatten().map(|m| m.ticks as usize).sum();
        self.steps += count as u64;
        if self.recipe.blind {
            self.deal_out(&mut lives);
        }
        let progress = self.look_at(&lives, count, deaths);
        self.learn(&lives);
        self.listening = self.listening.saturating_sub(1);
        self.share();
        progress
    }

    fn share(&mut self) {
        let genome = &self.genome;
        self.islands.iter_mut().for_each(|p| p.share(genome));
    }

    /// All that has been learned so far, to go on from later or elsewhere. The islands are not in
    /// it.
    pub fn state(&self) -> Vec<f32> {
        let mut all = Vec::with_capacity(STATE);
        all.extend(&self.genome[..]);
        all.extend(&self.critic);
        self.policy_steps.save(&mut all);
        self.critic_steps.save(&mut all);
        all.push(self.steps as f32);
        all
    }

    /// Goes on from a state.
    pub fn resume(&mut self, state: &[f32]) {
        let (genome, rest) = state.split_at(GENES);
        let (critic, rest) = rest.split_at(critic::SIZE);
        let (policy_steps, rest) = rest.split_at(Adam::saved(GENES));
        let (critic_steps, rest) = rest.split_at(Adam::saved(critic::SIZE));
        self.genome.copy_from_slice(genome);
        self.critic.copy_from_slice(critic);
        self.policy_steps.load(policy_steps);
        self.critic_steps.load(critic_steps);
        self.steps = rest[0] as u64;
        self.share();
    }

    fn deal_out(&mut self, lives: &mut [Vec<Moment>]) {
        let mut all: Vec<f32> = lives.iter().flatten().map(|m| m.advantage).collect();
        for k in (1..all.len()).rev() {
            all.swap(k, self.dice.below(k + 1));
        }
        lives.iter_mut().flatten().zip(all).for_each(|(m, a)| m.advantage = a);
    }

    fn look_at(&self, lives: &[Vec<Moment>], count: usize, deaths: [f64; CAUSES]) -> Progress {
        let all = || lives.iter().flatten();
        let lived = count as f64;
        let n = all().count() as f64;
        let mut acts = [0.0; CHOICES];
        all().for_each(|m| acts[m.choice.act as usize] += 1.0 / n);
        let mean = all().map(|m| m.aim as f64).sum::<f64>() / n;
        let spread = all().map(|m| (m.aim as f64 - mean).powi(2)).sum::<f64>() / n;
        let miss = all().map(|m| (m.aim as f64 - m.value as f64).powi(2)).sum::<f64>() / n;
        Progress {
            people: lived / (self.recipe.ticks * self.islands.len()) as f64,
            life: lived / deaths.iter().sum::<f64>().max(1.0),
            reward: all().map(|m| m.reward as f64).sum::<f64>() / n,
            foresight: 1.0 - miss / spread.max(1e-9),
            entropy: -all().map(|m| m.choice.chance.ln() as f64).sum::<f64>() / n,
            acts,
            deaths,
        }
    }

    fn learn(&mut self, lives: &[Vec<Moment>]) {
        let mut stretches: Vec<&[Moment]> = lives.iter().flat_map(|l| l.chunks(STRETCH)).collect();
        let n = lives.iter().map(Vec::len).sum::<usize>() as f32;
        let all = || lives.iter().flatten().map(|m| m.advantage);
        let mean = all().sum::<f32>() / n;
        let spread = (all().map(|a| (a - mean).powi(2)).sum::<f32>() / n).sqrt() + 1e-6;
        for _ in 0..self.recipe.epochs {
            for k in (1..stretches.len()).rev() {
                stretches.swap(k, self.dice.below(k + 1));
            }
            for batch in stretches.chunks(stretches.len().div_ceil(self.recipe.batches)) {
                self.step(batch, mean, spread);
            }
        }
    }

    fn step(&mut self, batch: &[&[Moment]], mean: f32, spread: f32) {
        let share = 1.0 / batch.iter().map(|s| s.len()).sum::<usize>() as f32;
        let (genome, critic, recipe) = (&self.genome, &self.critic, &self.recipe);
        let part = |some: &[&[Moment]]| {
            let (mut g, mut c) = (vec![0.0; GENES], vec![0.0; critic::SIZE]);
            for stretch in some {
                relive(genome, stretch, recipe, (mean, spread, share), &mut g);
                for m in *stretch {
                    critic::learn(
                        critic,
                        &critic::view(&m.senses, &m.choice.memory),
                        m.aim,
                        share,
                        &mut c,
                    );
                }
            }
            (g, c)
        };
        let add = |mut a: (Vec<f32>, Vec<f32>), b: (Vec<f32>, Vec<f32>)| {
            a.0.iter_mut().zip(&b.0).for_each(|(x, y)| *x += y);
            a.1.iter_mut().zip(&b.1).for_each(|(x, y)| *x += y);
            a
        };
        let blank = || (vec![0.0; GENES], vec![0.0; critic::SIZE]);
        let (g, c) = batch.par_chunks(16).map(part).reduce(blank, add);
        if self.listening == 0 {
            self.policy_steps.step(&mut self.genome[..], &g, self.recipe.rate);
        }
        self.critic_steps.step(&mut self.critic, &c, 2.0 * self.recipe.rate);
    }
}
