//! Proximal policy optimisation (Schulman et al. 2017) on living islands. Everyone shares one inborn network, and each
//! learns on top of it as it would in life, so what is trained is a network that is good to learn with.

use rayon::prelude::*;

use super::adam::Adam;
use super::critic;
use super::gradient::backward;
use crate::agent::senses::Senses;
use crate::brain::genome::*;
use crate::brain::network::{odds, store, think, Thought};
use crate::brain::{Brain, Choice};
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

/// One tick of one life, as it was lived.
#[derive(Clone)]
struct Moment {
    senses: Senses,
    choice: Choice,
    value: f32,
    reward: f32,
    /// The life ended with this tick.
    last: bool,
    advantage: f32,
    aim: f32,
}

impl Moment {
    fn new(brain: &Brain, value: f32) -> Self {
        let (senses, choice) = (brain.senses.clone(), brain.choice.clone());
        Moment { senses, choice, value, reward: 0.0, last: false, advantage: 0.0, aim: 0.0 }
    }
}

pub struct Trainer {
    pub recipe: Recipe,
    pub genome: Genome,
    islands: Vec<Population>,
    critic: Vec<f32>,
    policy_steps: Adam,
    critic_steps: Adam,
    dice: Rng,
    pub steps: u64,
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
    pub acts: [f64; N_ACTIONS],
    pub deaths: [f64; CAUSES],
}

impl Trainer {
    pub fn new(set: Settings, seed: u64, genome: Genome, customs: Customs, recipe: Recipe) -> Self {
        let mut dice = Rng::from_seed(seed ^ 0x9909);
        let customs = Customs { frozen: true, ..customs };
        let seeds: Vec<u64> = (0..recipe.islands).map(|_| (dice.unit() * 4e18) as u64).collect();
        let grow = |s: u64| {
            let mut p = Population::new(set, s, vec![], customs);
            // Each island is at another time of the year, so that every update has seen all seasons.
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
        }
    }

    pub fn update(&mut self) -> Progress {
        let (ticks, critic) = (self.recipe.ticks, &self.critic);
        let rolls: Vec<Roll> =
            self.islands.par_iter_mut().with_max_len(1).map(|p| roll(p, ticks, critic)).collect();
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
        let count = lives.iter().map(Vec::len).sum();
        self.steps += count as u64;
        if self.recipe.blind {
            self.deal_out(&mut lives);
        }
        let progress = self.look_at(&lives, count, deaths);
        self.learn(&lives);
        for p in &mut self.islands {
            p.share(&self.genome);
        }
        progress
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
        let n = count as f64;
        let mut acts = [0.0; N_ACTIONS];
        all().for_each(|m| acts[m.choice.act as usize] += 1.0 / n);
        let mean = all().map(|m| m.aim as f64).sum::<f64>() / n;
        let spread = all().map(|m| (m.aim as f64 - mean).powi(2)).sum::<f64>() / n;
        let miss = all().map(|m| (m.aim as f64 - m.value as f64).powi(2)).sum::<f64>() / n;
        Progress {
            people: n / (self.recipe.ticks * self.islands.len()) as f64,
            life: n / deaths.iter().sum::<f64>().max(1.0),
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
                    critic::learn(critic, &critic::view(&m.senses, &m.choice.memory), m.aim, share, &mut c);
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
        self.policy_steps.step(&mut self.genome[..], &g, self.recipe.rate);
        self.critic_steps.step(&mut self.critic, &c, 2.0 * self.recipe.rate);
    }
}

/// What one island went through: a row of moments for each place in the population, what the critic expects after
/// each, and how many died.
struct Roll {
    rows: Vec<Vec<Moment>>,
    after: Vec<f32>,
    deaths: [f64; CAUSES],
}

fn roll(p: &mut Population, ticks: usize, critic: &[f32]) -> Roll {
    let mut rows: Vec<Vec<Moment>> = vec![];
    let mut deaths = [0.0; CAUSES];
    for _ in 0..ticks {
        p.think();
        rows.resize_with(p.brains.len(), || Vec::with_capacity(ticks));
        let lives = |i: usize| p.brains[i].as_ref().filter(|_| p.world.agents.energy[i] > 0.0);
        let there: Vec<usize> = (0..rows.len()).filter(|&i| lives(i).is_some()).collect();
        for &i in &there {
            let brain = lives(i).unwrap();
            let value = critic::value(critic, &critic::view(&brain.senses, &brain.choice.memory));
            rows[i].push(Moment::new(brain, value));
        }
        p.act();
        for i in there {
            let m = rows[i].last_mut().unwrap();
            m.last = p.world.agents.died[i] != LIVING;
            m.reward = if m.last { -1.0 } else { p.rewards[i] };
            deaths[p.world.agents.died[i] as usize] += m.last as u8 as f64;
        }
    }
    let expected = |i: usize| match &p.brains[i] {
        Some(b) => critic::value(critic, &critic::view(&p.senses(i, b), &b.memory)),
        None => 0.0,
    };
    Roll { after: (0..rows.len()).map(expected).collect(), rows, deaths }
}

/// Generalised advantage estimation (Schulman et al. 2016), backwards through one row.
fn weigh(row: &mut [Moment], after: f32, r: &Recipe) {
    let (mut next, mut sum) = (after, 0.0);
    for m in row.iter_mut().rev() {
        let goes_on = if m.last { 0.0 } else { 1.0 };
        let surprise = m.reward + r.gamma * goes_on * next - m.value;
        sum = surprise + r.gamma * r.lambda * goes_on * sum;
        (m.advantage, m.aim, next) = (sum, sum + m.value, m.value);
    }
}

/// Lives a stretch again with the network as it is now, and adds the gradient of the loss, back through its memory.
fn relive(g: &Genome, stretch: &[Moment], r: &Recipe, (mean, spread, share): (f32, f32, f32), grad: &mut [f32]) {
    let mut memory = stretch[0].choice.memory;
    let mut path: Vec<([f32; MEMORY], Thought)> = Vec::with_capacity(stretch.len());
    for m in stretch {
        let mut thought = Thought::default();
        think(g, &m.senses, &memory, &mut thought);
        let after = store(g, &memory, &thought.hidden[0]);
        path.push((memory, thought));
        memory = if m.last { [0.0; MEMORY] } else { after };
    }
    let mut d_after = [0.0; MEMORY];
    for (m, (memory, thought)) in stretch.iter().zip(&path).rev() {
        if m.last {
            d_after = [0.0; MEMORY];
        }
        let logits = std::array::from_fn(|a| thought.logits[a] + m.choice.learned[a]);
        let p = odds(&logits, &m.choice.can);
        let d_logits = loss(m, &p, (m.advantage - mean) / spread, r, share);
        d_after = backward(g, (&m.senses, memory, thought), &d_logits, &d_after, grad);
    }
}

/// How the clipped objective and the bonus for keeping options open change with the preferences.
fn loss(m: &Moment, p: &[f32; N_ACTIONS], advantage: f32, r: &Recipe, share: f32) -> [f32; N_ACTIONS] {
    let act = m.choice.act as usize;
    let ratio = p[act] / m.choice.chance.max(1e-6);
    let clipped = (advantage > 0.0 && ratio > 1.0 + r.clip) || (advantage < 0.0 && ratio < 1.0 - r.clip);
    let pull = if clipped { 0.0 } else { -advantage * ratio };
    let entropy: f32 = -p.iter().filter(|&&p| p > 0.0).map(|p| p * p.ln()).sum::<f32>();
    std::array::from_fn(|a| {
        if !m.choice.can[a] {
            return 0.0;
        }
        let towards = pull * ((a == act) as u8 as f32 - p[a]);
        let open = if p[a] > 0.0 { p[a] * (p[a].ln() + entropy) } else { 0.0 };
        share * (towards + r.entropy * open)
    })
}
