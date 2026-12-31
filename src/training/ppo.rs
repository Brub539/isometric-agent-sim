//! Proximal policy optimisation (Schulman et al. 2017) on living islands, where everyone shares one
//! network. Here is what is learned, and how it is weighed; who lives and learns when, see `school`.

use std::sync::Arc;

use super::adam::Adam;
use super::critic;
use super::even::Even;
use super::island::{Credit, Horizon, Moment, Stage};
use super::usual::Usual;
use crate::brain::genome::*;
use crate::brain::math::Turned;
use crate::rng::Rng;

#[derive(Clone, Copy)]
pub struct Recipe {
    /// Decisions that one step of learning looks at, and times that each is looked at.
    pub look: usize,
    pub epochs: usize,
    pub rate: f32,
    pub credit: Credit,
    pub clip: f32,
    pub entropy: f32,
    /// Pulls every act that can be done back towards even odds, with a force that does not fade as
    /// the act becomes rare. It names no act.
    pub never: f32,
    /// How strong the whims are that people have in training; 0: none.
    pub whims: f32,
    /// The most that a decision counts for because something unusual was told; 1: all the same.
    pub unusual: f32,
    /// Spread below which a fact counts for no more in the steps of learning; 0: facts as they are.
    pub even: f32,
    /// Learning from a round ends early when choices have become this different from those made in it
    /// (the Kullback-Leibler divergence).
    pub drift: f32,
    /// A control: praise and blame are dealt out at random, so nothing can be learned from them.
    pub blind: bool,
    /// The critic is told how things really stand. See `truth`.
    pub truth: bool,
    /// How far summer and winter lie apart at first, 1 for as far as in the end.
    pub mild: f64,
    /// The stages of life in which islands begin. Each is drawn as often as it stands here.
    pub stages: [Stage; 4],
}

pub const RECIPE: Recipe = Recipe {
    look: 2_000,
    epochs: 4,
    rate: 2e-3,
    credit: Credit {
        views: [
            Horizon { gamma: 0.998, lambda: 0.8, aim: 1.0 },
            Horizon { gamma: 0.9995, lambda: 0.99, aim: 0.99 },
        ],
        far: 0.0,
    },
    clip: 0.2,
    entropy: 0.03,
    never: 0.005,
    even: 0.0,
    unusual: 8.0,
    whims: 3.0,
    drift: 0.1,
    blind: false,
    truth: true,
    mild: 0.3,
    stages: [Stage::Landing, Stage::Landing, Stage::Landing, Stage::Lean],
};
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
pub(super) fn judge(
    critic: &[f32],
    (stretch, turned): (&[Moment], &Turned),
    r: &Recipe,
    share: f32,
    c: &mut [f32],
) {
    let views: Vec<_> = stretch.iter().map(|m| &m.scene.view[..]).collect();
    let aims: Vec<_> = stretch.iter().map(|m| m.aim).collect();
    critic::learn(critic, (&views, turned), &aims, (share, r.credit.far > 0.0), c);
}

pub struct Trainer {
    pub recipe: Recipe,
    pub genome: Genome,
    pub(super) parts: u32,
    pub(super) mind: u32,
    pub critic: Vec<f32>,
    pub(super) policy_steps: Adam,
    pub(super) critic_steps: Adam,
    pub(super) even: Even,
    pub(super) usual: Usual,
    pub(super) dice: Rng,
    /// How far summer and winter lie apart by now.
    pub swing: f64,
    /// Ticks lived by everyone so far.
    pub steps: u64,
    /// Rounds from which only the critic learns, so that a brain from elsewhere is not judged by
    /// one that knows nothing yet.
    pub(super) listening: u32,
}

impl Trainer {
    /// An untrained brain. It holds no strong views, so that it tries everything.
    pub fn untrained(seed: u64, recipe: Recipe, parts: u32, mind: u32) -> Self {
        let mut dice = Rng::from_seed(seed);
        let mut genome = random(&mut dice);
        let first = Arc::make_mut(&mut genome);
        first[ACT..STORE].iter_mut().for_each(|v| *v *= 0.1);
        first[PUT..].iter_mut().for_each(|v| *v *= 0.1);
        Trainer {
            critic: critic::begin(&mut dice),
            policy_steps: Adam::new(GENES),
            critic_steps: Adam::new(critic::SIZE),
            steps: 0,
            swing: recipe.mild,
            listening: 0,
            even: Even::new(recipe.even),
            usual: Usual::default(),
            recipe,
            genome,
            parts,
            mind,
            dice,
        }
    }

    /// Goes on from a brain whose critic is lost.
    pub fn go_on_from(&mut self, brain: &[f32]) {
        self.genome = of(brain);
        self.listening = 1;
    }

    /// Everything that another one has learned and that belongs to learning. Its dice stay its own.
    pub(super) fn learn_from(&mut self, other: &Trainer) {
        self.genome = other.genome.clone();
        self.critic.copy_from_slice(&other.critic);
        self.policy_steps.clone_from(&other.policy_steps);
        self.critic_steps.clone_from(&other.critic_steps);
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
        self.genome = of(genome);
        self.critic.copy_from_slice(critic);
        self.policy_steps.load(policy_steps);
        self.critic_steps.load(critic_steps);
        (self.steps, self.swing) = (rest[0] as u64, rest[1] as f64);
    }
}
