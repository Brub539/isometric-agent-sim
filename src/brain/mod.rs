//! The mind of a forager: one recurrent network that it is born with, a small layer that learns
//! while it lives, and a notebook for places, plants and people.

pub mod genome;
pub mod learning;
pub mod math;
pub mod network;
pub mod notebook;

use crate::agent::senses::Senses;
use crate::constants::*;
use crate::rng::Rng;
use genome::{Genome, GAIN, KEEP, MEMORY, NOVELTY, RATE};
use learning::Learner;
use math::squash;
use network::Thought;
use notebook::Notebook;

/// The parts of a mind that can be switched off, to see what each is worth.
pub const REMEMBERS: u32 = 1 << 0;
pub const LEARNS: u32 = 1 << 1;
pub const TASTES: u32 = 1 << 2;
pub const PLACES_KNOWN: u32 = 1 << 3;
pub const WATCHES: u32 = 1 << 4;
pub const FACULTIES: [&str; 5] = ["memory", "learning", "tastes", "places", "watching"];
/// Learning within a life is left out, because brains trained with it do worse.
pub const WHOLE: u32 = ((1 << FACULTIES.len()) - 1) & !LEARNS;

/// A choice, with all it was made from besides the senses.
#[derive(Clone, Default)]
pub struct Choice {
    /// What memory held before.
    pub memory: [f32; MEMORY],
    /// What learning in life added to the inborn preferences.
    pub learned: [f32; CHOICES],
    pub can: [bool; CHOICES],
    pub act: u8,
    /// The odds of doing just this.
    pub chance: f32,
}

#[derive(Clone)]
pub struct Brain {
    pub genome: Genome,
    pub memory: [f32; MEMORY],
    pub learner: Learner,
    pub notebook: Notebook,
    /// What went through it in the last tick.
    pub senses: Senses,
    pub thought: Thought,
    pub choice: Choice,
    /// The tile it is on its way to, or -1, ticks until it thinks again, and which way it goes when
    /// it goes nowhere in particular.
    pub goal: i32,
    pub walks: u8,
    pub heading: u8,
}

impl Brain {
    pub fn new(genome: Genome) -> Self {
        Brain {
            genome,
            memory: [0.0; MEMORY],
            learner: Learner::default(),
            notebook: Notebook::default(),
            senses: Senses::default(),
            thought: Thought::default(),
            choice: Choice::default(),
            goal: -1,
            walks: 0,
            heading: 1,
        }
    }

    /// Learns from what the last act brought, thinks, and chooses. `senses` hold what the eyes and
    /// the body report and what the notebook adds.
    pub fn decide(&mut self, reward: f32, can: &[bool; CHOICES], parts: u32, dice: &mut Rng) -> u8 {
        if parts & REMEMBERS == 0 {
            self.memory = [0.0; MEMORY];
        }
        network::think(&self.genome, &self.senses, &self.memory, &mut self.thought);
        let mut learned = [0.0; CHOICES];
        if parts & LEARNS != 0 {
            let rate = 0.1 * squash(self.genome[RATE]).max(0.0);
            self.learner.learn(reward, &self.thought, &self.senses, rate);
            let (gain, novelty) =
                (20.0 * self.genome[GAIN].max(0.0), self.genome[NOVELTY].max(0.0));
            for a in (0..CHOICES).filter(|&a| can[a]) {
                let x = learning::features(&self.thought, &self.senses, a);
                learned[a] =
                    gain * self.learner.advantage(a, &x) + novelty * self.learner.novelty(a, &x);
            }
        }
        let logits = std::array::from_fn(|a| self.thought.logits[a] + learned[a]);
        let (act, chance) = network::sample(&logits, can, dice);
        if parts & LEARNS != 0 {
            let x = learning::features(&self.thought, &self.senses, act as usize);
            self.learner.chose(act as usize, &x);
        }
        self.choice = Choice { memory: self.memory, learned, can: *can, act, chance };
        self.memory = network::store(&self.genome, &self.memory, &self.thought.hidden[0]);
        act
    }

    /// Does as its mother does: while she carries it, it sees what she sees.
    pub fn watch(&mut self, mother: &Brain) {
        let a = mother.choice.act as usize;
        let x = learning::features(&mother.thought, &mother.senses, a);
        self.learner.copy(a, &x);
    }

    /// Share of its memory that each unit keeps from tick to tick.
    pub fn keeps(&self) -> [f32; MEMORY] {
        std::array::from_fn(|m| genome::keep(self.genome[KEEP + m]))
    }
}
