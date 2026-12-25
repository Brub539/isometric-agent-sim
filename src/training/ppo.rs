//! Proximal policy optimisation (Schulman et al. 2017) on living islands, where everyone shares one
//! network. A batch of them is lived to its end; then the network learns from all of it, and the
//! next batch begins on new islands.

use rayon::prelude::*;

use super::adam::Adam;
use super::batch::{Batch, Credit, Horizon, Moment, Outcome, Terms};
use super::critic;
use super::lesson::relive;
use crate::brain::genome::*;
use crate::rng::Rng;
use crate::settings::{DRINK_UP, WALLS, WEAPONS};

#[derive(Clone, Copy)]
pub struct Recipe {
    /// Islands in a batch.
    pub islands: usize,
    /// Decisions of a batch that are learned from, drawn by lot if there are more.
    pub kept: usize,
    /// Decisions that one step of learning looks at, and times that each is looked at.
    pub look: usize,
    pub epochs: usize,
    pub rate: f32,
    pub credit: Credit,
    pub clip: f32,
    pub entropy: f32,
    /// Learning from a batch ends early when choices have become this different from those in it
    /// (the Kullback-Leibler divergence).
    pub drift: f32,
    /// A control: praise and blame are dealt out at random, so nothing can be learned from them.
    pub blind: bool,
    /// The critic is told how things really stand. See `truth`.
    pub truth: bool,
    /// Years after which an island is given up, or 0 for two years in one batch. See `Terms`.
    pub years: i32,
    /// An untrained mind walks about, rests and puts things into its mouth. All else that hands can
    /// do it tries too, but this much less.
    pub rare: f32,
    /// Steps for which people learn to live in a world that has no weapons and walls yet.
    pub first: u64,
    /// How far summer and winter lie apart at first, 1 for as far as in the end.
    pub mild: f64,
    /// One island in four begins where people have lived for a while.
    pub lived_in: bool,
}

pub const RECIPE: Recipe = Recipe {
    islands: 16,
    kept: 300_000,
    look: 4_000,
    epochs: 10,
    rate: 1e-3,
    credit: Credit {
        views: [
            Horizon { gamma: 0.998, lambda: 0.95, aim: 0.95 },
            Horizon { gamma: 0.9995, lambda: 0.99, aim: 0.99 },
        ],
        far: 0.0,
    },
    clip: 0.2,
    entropy: 0.01,
    drift: 0.1,
    blind: false,
    truth: false,
    years: 0,
    rare: 1.25,
    first: 0,
    mild: 0.3,
    lived_in: false,
};
/// The parts that come after `Recipe::first`.
const LATER: u32 = WEAPONS | WALLS;
/// The share of people left after two years above which seasons get harder, that below which they get
/// milder, and by how much.
pub(super) const ENOUGH: f64 = 0.25;
pub(super) const FEW: f64 = 0.12;
pub(super) const HARDER: f64 = 0.04;
/// Decisions in a row that memory is trained through.
pub const STRETCH: usize = 32;
/// Numbers in the state of a trainer.
pub const STATE: usize = GENES + critic::SIZE + Adam::saved(GENES) + Adam::saved(critic::SIZE) + 2;

/// Adds the gradient of the critic for one stretch.
pub(super) fn judge(critic: &[f32], stretch: &[Moment], r: &Recipe, share: f32, c: &mut [f32]) {
    let views: Vec<_> = stretch.iter().map(|m| &m.scene.as_ref().unwrap().view[..]).collect();
    let aims: Vec<_> = stretch.iter().map(|m| m.aim).collect();
    critic::learn(critic, &views, &aims, (share, r.credit.far > 0.0), c);
}

pub struct Trainer {
    pub recipe: Recipe,
    pub genome: Genome,
    pub(super) parts: u32,
    pub(super) mind: u32,
    batch: Option<Batch>,
    /// Decisions in the last batch, to guess how many the next will hold.
    before: f64,
    pub critic: Vec<f32>,
    pub(super) policy_steps: Adam,
    pub(super) critic_steps: Adam,
    pub(super) dice: Rng,
    /// How far summer and winter lie apart by now.
    pub swing: f64,
    /// Ticks lived by everyone so far.
    pub steps: u64,
    /// Batches from which only the critic learns, so that a brain from elsewhere is not judged by
    /// one that knows nothing yet.
    pub(super) listening: u32,
}

impl Trainer {
    /// An untrained brain. It holds no strong views, so that it tries everything.
    pub fn untrained(seed: u64, recipe: Recipe, parts: u32, mind: u32) -> Self {
        let mut dice = Rng::from_seed(seed);
        let mut genome = random(&mut dice);
        genome[ACT..STORE].iter_mut().for_each(|v| *v *= 0.1);
        genome[PUT..].iter_mut().for_each(|v| *v *= 0.1);
        genome[ACT_BIAS + DRINK_UP as usize - 7..STEP].fill(-recipe.rare);
        Trainer {
            critic: critic::begin(&mut dice),
            policy_steps: Adam::new(GENES),
            critic_steps: Adam::new(critic::SIZE),
            batch: None,
            before: 0.0,
            steps: 0,
            swing: recipe.mild,
            listening: 0,
            recipe,
            genome,
            parts,
            mind,
            dice,
        }
    }

    /// Goes on from a brain whose critic is lost.
    pub fn go_on_from(&mut self, brain: &[f32]) {
        self.genome.copy_from_slice(brain);
        self.listening = 1;
    }

    /// Lands the people of the next batch, on islands that nobody has seen. Returns the seed of the
    /// first island; the others count on from it.
    pub fn begin_batch(&mut self) -> u64 {
        let seed = (self.dice.unit() * 4e9) as u64 * 64;
        let r = &self.recipe;
        let share = (r.kept as f64 / (1.2 * self.before).max(1.0)).min(1.0);
        let terms = Terms {
            parts: if self.steps < self.recipe.first { self.parts & !LATER } else { self.parts },
            mind: self.mind,
            credit: r.credit,
            share,
            swing: self.swing,
            lived_in: r.lived_in,
            truth: r.truth,
            years: r.years,
        };
        self.batch = Some(match self.batch.take().filter(|_| r.years > 0) {
            Some(lived) => lived.go_on(seed, &self.genome, terms),
            None => Batch::new(r.islands, seed, &self.genome, terms),
        });
        seed
    }

    /// Lets the batch live on. Says whether it is over.
    pub fn live(&mut self, ticks: usize) -> bool {
        self.batch.as_mut().is_none_or(|b| b.live(ticks, &self.critic))
    }

    /// Learns from the batch, now that it is over.
    pub fn learn(&mut self) -> Outcome {
        let Some(mut batch) = self.batch.take() else { return Outcome::default() };
        let (rows, outcome) = batch.close(&self.critic);
        self.batch = Some(batch).filter(|_| self.recipe.years > 0);
        self.steps += outcome.lived as u64;
        self.season_up(outcome.kept);
        self.learn_from(rows);
        outcome
    }

    /// Where nobody lives through the winter whatever they do, there is nothing to learn. So the
    /// seasons begin mild, and lie further apart the more people come through them (after automatic
    /// domain randomisation, Akkaya et al. 2019).
    fn season_up(&mut self, kept: f64) {
        if self.recipe.mild < 1.0 {
            let step = if kept > ENOUGH { HARDER } else { -HARDER * (kept < FEW) as u8 as f64 };
            self.swing = (self.swing + step).clamp(self.recipe.mild, 1.0);
        }
    }

    /// Learns from decisions already weighed, wherever they were lived.
    pub fn learn_from(&mut self, mut rows: Vec<Vec<Moment>>) {
        self.before = rows.iter().map(Vec::len).sum::<usize>() as f64;
        if self.recipe.blind {
            self.deal_out(&mut rows);
        }
        self.study(&rows);
        self.listening = self.listening.saturating_sub(1);
    }

    /// One whole batch.
    pub fn update(&mut self) -> Outcome {
        self.begin_batch();
        while !self.live(100) {}
        self.learn()
    }

    fn deal_out(&mut self, rows: &mut [Vec<Moment>]) {
        let mut all: Vec<f32> = rows.iter().flatten().map(|m| m.advantage).collect();
        for k in (1..all.len()).rev() {
            all.swap(k, self.dice.below(k + 1));
        }
        rows.iter_mut().flatten().zip(all).for_each(|(m, a)| m.advantage = a);
    }

    fn study(&mut self, rows: &[Vec<Moment>]) {
        let kept = |s: &&[Moment]| s[0].scene.is_some();
        let mut stretches: Vec<&[Moment]> =
            rows.iter().flat_map(|row| row.chunks(STRETCH)).filter(kept).collect();
        stretches.truncate(3 * self.recipe.kept / STRETCH);
        let n = stretches.iter().map(|s| s.len()).sum::<usize>() as f32;
        let all = || stretches.iter().copied().flatten().map(|m| m.advantage);
        let mean = all().sum::<f32>() / n;
        let spread = (all().map(|a| (a - mean).powi(2)).sum::<f32>() / n).sqrt() + 1e-6;
        let looks = (n as usize / self.recipe.look).max(1);
        for _ in 0..self.recipe.epochs {
            for k in (1..stretches.len()).rev() {
                stretches.swap(k, self.dice.below(k + 1));
            }
            let mut drift = 0.0;
            for some in stretches.chunks(stretches.len().div_ceil(looks)) {
                drift += self.step(some, mean, spread) / looks as f32;
            }
            if drift > self.recipe.drift {
                return;
            }
        }
    }

    /// One step of learning. Returns how different the choices have become.
    fn step(&mut self, some: &[&[Moment]], mean: f32, spread: f32) -> f32 {
        let share = 1.0 / some.iter().map(|s| s.len()).sum::<usize>() as f32;
        let (genome, critic, recipe) = (&self.genome, &self.critic, &self.recipe);
        let blank = || (vec![0.0; GENES], vec![0.0; critic::SIZE], 0.0);
        let part = |some: &[&[Moment]]| {
            let (mut g, mut c, mut drift) = blank();
            let mut path = vec![];
            for stretch in some {
                drift += relive(genome, stretch, recipe, (mean, spread, share), &mut path, &mut g);
                judge(critic, stretch, recipe, share, &mut c);
            }
            (g, c, drift)
        };
        let add = |mut a: (Vec<f32>, Vec<f32>, f32), b: (Vec<f32>, Vec<f32>, f32)| {
            a.0.iter_mut().zip(&b.0).for_each(|(x, y)| *x += y);
            a.1.iter_mut().zip(&b.1).for_each(|(x, y)| *x += y);
            a.2 += b.2;
            a
        };
        let (g, c, drift) = some.par_chunks(8).map(part).reduce(blank, add);
        if self.listening == 0 {
            self.policy_steps.step(&mut self.genome[..], &g, self.recipe.rate);
        }
        self.critic_steps.step(&mut self.critic, &c, 2.0 * self.recipe.rate);
        drift * share
    }

    /// All that has been learned so far, to go on from later or elsewhere. The islands are not in
    /// it.
    pub fn state(&self) -> Vec<f32> {
        let mut all = Vec::with_capacity(STATE);
        all.extend(&self.genome[..]);
        all.extend(&self.critic);
        self.policy_steps.save(&mut all);
        self.critic_steps.save(&mut all);
        all.extend([self.steps as f32, self.swing as f32]);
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
        (self.steps, self.swing) = (rest[0] as u64, rest[1] as f64);
    }
}
