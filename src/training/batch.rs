//! One batch: some islands where everyone has the same brain, from the day the first families land
//! until everyone is dead or the time is up. Nobody is added and no brain changes on the way.

use rayon::prelude::*;

use super::critic;
use super::ppo::STRETCH;
use crate::agent::senses::Senses;
use crate::brain::genome::Genome;
use crate::brain::Choice;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::rng::Rng;
use crate::settings::*;

/// Tiles across the islands of a batch, repeating, and tiles of map for each person who lands.
pub const SIZES: [usize; 4] = [64, 32, 48, 40];
pub const ROOM_FOR_ONE: usize = 90;
/// Ticks after which a people that still lives is left alone: two years.
pub const LASTS: i32 = 2 * YEAR;

/// What a decision was made from. Kept for some of them only, because it is large.
#[derive(Clone)]
pub struct Scene {
    pub senses: Senses,
    pub choice: Choice,
    /// The same as the critic saw it.
    pub view: critic::View,
}

/// One decision, and what came of it until the next.
#[derive(Clone, Default)]
pub struct Moment {
    pub scene: Option<Box<Scene>>,
    pub value: f32,
    pub reward: f32,
    /// Ticks until the next decision.
    pub ticks: i32,
    /// The life ended with it.
    pub last: bool,
    pub advantage: f32,
    pub aim: f32,
}

/// One island of a batch, and everything that was decided on it, a row for each row of people.
struct Island {
    people: Population,
    rows: Vec<Vec<Moment>>,
    /// Whether the stretch that each row is in is kept.
    keeps: Vec<bool>,
    dice: Rng,
    deaths: f64,
    lived: f64,
    over: bool,
}

/// How a batch is lived.
#[derive(Clone, Copy)]
pub struct Terms {
    pub parts: u32,
    pub mind: u32,
    pub gamma: f32,
    /// Share of all stretches that is kept to learn from.
    pub share: f64,
}

pub struct Batch {
    islands: Vec<Island>,
    terms: Terms,
}

/// What an island of a batch is like: its place in the batch says how large it is.
pub fn island(k: usize, parts: u32) -> Settings {
    let size = SIZES[k % SIZES.len()];
    Settings { w: size, h: size, founders: size * size / ROOM_FOR_ONE, parts }
}

impl Batch {
    pub fn new(islands: usize, seed: u64, genome: &Genome, terms: Terms) -> Self {
        let begin = |k: usize| {
            let customs = Customs { mind: terms.mind, frozen: true, ..Customs::default() };
            let seed = seed + k as u64;
            let everyone = vec![stock::one(genome)];
            Island {
                people: Population::new(island(k, terms.parts), seed, everyone, customs),
                rows: vec![],
                keeps: vec![],
                dice: Rng::from_seed(seed ^ 0xD1A2),
                deaths: 0.0,
                lived: 0.0,
                over: false,
            }
        };
        Batch { islands: (0..islands).into_par_iter().map(begin).collect(), terms }
    }

    /// Lives on for so many ticks. Says whether it is over everywhere.
    pub fn live(&mut self, ticks: usize, critic: &[f32]) -> bool {
        let terms = self.terms;
        self.islands.par_iter_mut().with_max_len(1).for_each(|island| {
            for _ in 0..ticks {
                if !island.over {
                    island.tick(critic, terms);
                }
            }
        });
        self.islands.iter().all(|i| i.over)
    }

    /// Everything that happened, ready to learn from, and what became of the islands.
    pub fn close(self, critic: &[f32], lambda: f32) -> (Vec<Vec<Moment>>, Outcome) {
        let gamma = self.terms.gamma;
        let mut outcome = Outcome::default();
        let n = self.islands.len() as f64;
        for i in &self.islands {
            outcome.deaths += i.deaths;
            outcome.lived += i.lived;
            outcome.lasted += i.people.world.tick as f64 / n;
            outcome.left += i.people.world.alive() as f64 / n;
        }
        let weighed = |mut island: Island| {
            for (i, row) in island.rows.iter_mut().enumerate() {
                let brain = island.people.senses(i);
                let after = brain
                    .map_or(0.0, |b| critic::value(critic, &critic::view(&b.senses, &b.memory)));
                weigh(row, after, gamma, lambda);
            }
            island.rows
        };
        let rows: Vec<Vec<Moment>> = self.islands.into_par_iter().flat_map(weighed).collect();
        outcome.foresight = foresight(&rows, gamma);
        (rows, outcome)
    }
}

/// What became of a batch.
#[derive(Clone, Copy, Default, Debug)]
pub struct Outcome {
    pub deaths: f64,
    /// Ticks lived by everyone together.
    pub lived: f64,
    /// Mean ticks until an island was empty or the time was up, and people left on it then.
    pub lasted: f64,
    pub left: f64,
    /// Share of the differences between lives, in what was still to come, that the critic foresaw.
    pub foresight: f64,
}

impl Island {
    fn tick(&mut self, critic: &[f32], terms: Terms) {
        self.people.think();
        let n = self.people.brains.len();
        self.rows.resize_with(n, Vec::new);
        self.keeps.resize(n, false);
        for i in (0..n).filter(|&i| self.people.thought[i]) {
            let brain = self.people.brains[i].as_ref().unwrap();
            let view = critic::view(&brain.senses, &brain.choice.memory);
            let value = critic::value(critic, &view);
            if self.rows[i].len() % STRETCH == 0 {
                self.keeps[i] = self.dice.unit() < terms.share;
            }
            let (senses, choice) = (&brain.senses, &brain.choice);
            let scene = || Scene { senses: senses.clone(), choice: choice.clone(), view };
            let scene = self.keeps[i].then(|| Box::new(scene()));
            self.rows[i].push(Moment { scene, value, ..Moment::default() });
        }
        let there: Vec<usize> =
            (0..n).filter(|&i| self.people.world.agents.energy[i] > 0.0).collect();
        self.people.act();
        for &i in &there {
            let died = self.people.world.agents.died[i] != LIVING;
            self.deaths += died as u8 as f64;
            let Some(m) = self.rows[i].last_mut().filter(|m| !m.last) else { continue };
            m.last = died;
            let reward = if died { -1.0 } else { self.people.rewards[i] };
            m.reward += terms.gamma.powi(m.ticks) * reward;
            m.ticks += 1;
        }
        self.lived += there.len() as f64;
        self.over = self.people.world.alive() == 0 || self.people.world.tick >= LASTS;
    }
}

/// Generalised advantage estimation (Schulman et al. 2016), backwards through one row.
pub fn weigh(row: &mut [Moment], after: f32, gamma: f32, lambda: f32) {
    let (mut next, mut sum) = (after, 0.0);
    for m in row.iter_mut().rev() {
        let gamma = if m.last { 0.0 } else { gamma.powi(m.ticks) };
        let surprise = m.reward + gamma * next - m.value;
        sum = surprise + gamma * lambda * sum;
        (m.advantage, m.aim, next) = (sum, sum + m.value, m.value);
    }
}

/// Compares the critic with what lives that ended really brought, not with its own guesses.
fn foresight(rows: &[Vec<Moment>], gamma: f32) -> f64 {
    let (mut n, mut sum, mut squares, mut misses) = (0.0, 0.0, 0.0, 0.0);
    for row in rows {
        let mut to_come = None;
        for m in row.iter().rev() {
            if m.last {
                to_come = Some(0.0);
            }
            let Some(later) = to_come else { continue };
            let real = m.reward as f64 + (gamma.powi(m.ticks) as f64) * later;
            to_come = Some(real);
            n += 1.0;
            sum += real;
            squares += real * real;
            misses += (real - m.value as f64).powi(2);
        }
    }
    let spread = squares - sum * sum / f64::max(n, 1.0);
    1.0 - misses / spread.max(1e-9)
}
