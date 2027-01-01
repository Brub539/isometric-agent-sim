//! The mind of a forager: one recurrent network that it is born with, and a notebook for places,
//! plants and people.

pub mod genome;
pub mod math;
pub mod network;
pub mod notebook;
pub mod packed;
pub mod reasons;

use crate::agent::senses::Senses;
use crate::constants::*;
use crate::rng::Rng;
use genome::{Genome, MEMORY};
use network::Thought;
use notebook::Notebook;
use packed::Packed;

/// The parts of a mind that can be switched off, to see what each is worth.
pub const REMEMBERS: u32 = 1 << 0;
pub const TASTES: u32 = 1 << 1;
pub const PLACES_KNOWN: u32 = 1 << 2;
/// The hour, and how long it is until dark or light.
pub const HOURS: u32 = 1 << 3;
pub const FACULTIES: [&str; 4] = ["memory", "tastes", "places", "hours"];
pub const WHOLE: u32 = (1 << FACULTIES.len()) - 1;

/// A choice, with all it was made from besides the senses.
#[derive(Clone)]
pub struct Choice {
    /// What memory held before.
    pub memory: [f32; MEMORY],
    pub can: [bool; CHOICES],
    pub act: u8,
    /// The odds of doing just this.
    pub chance: f32,
    /// How much more or less than others this one is given to each sort of goal.
    pub bent: Bent,
}

pub type Bent = [f32; SORTS];

/// Adds what somebody is given to by nature to what it wants.
pub fn lean(logits: &mut [f32; CHOICES], bent: &Bent, at: u8) {
    let of = |goal: u8| bent[GOAL_KINDS[goal as usize].1 as usize];
    for (c, &(goal, _)) in OPTIONS.iter().enumerate() {
        logits[c] += of(goal);
    }
    logits[GO_ON] += of(at);
    for (j, &goal) in ON_GROUND.iter().enumerate() {
        (0..SITES).for_each(|k| logits[site_choice(j, k)] += of(goal));
    }
}

impl Default for Choice {
    fn default() -> Self {
        Choice { memory: [0.0; MEMORY], can: [false; CHOICES], act: 0, chance: 0.0, bent: [0.0; SORTS] }
    }
}

#[derive(Clone)]
pub struct Brain {
    pub genome: Genome,
    pub memory: [f32; MEMORY],
    pub notebook: Notebook,
    /// What went through it in the last tick.
    pub senses: Senses,
    /// The same senses, as the network takes them.
    pub told: Packed,
    pub thought: Thought,
    pub choice: Choice,
    /// Which way it goes when it goes nowhere in particular.
    pub heading: u8,
}

impl Brain {
    pub fn new(genome: Genome) -> Self {
        Brain {
            genome,
            memory: [0.0; MEMORY],
            notebook: Notebook::default(),
            senses: Senses::default(),
            told: Packed::default(),
            thought: Thought::default(),
            choice: Choice::default(),
            heading: 1,
        }
    }

    /// Thinks and chooses. `senses` hold what the eyes and the body report and what the notebook
    /// adds.
    pub fn decide(&mut self, can: &[bool; CHOICES], parts: u32, bent: Bent, dice: &mut Rng) -> u8 {
        if parts & REMEMBERS == 0 {
            self.memory = [0.0; MEMORY];
        }
        self.told.pack(&self.senses);
        network::think(&self.genome, &self.told, &self.memory, &mut self.thought);
        lean(&mut self.thought.logits, &bent, self.told.at);
        let (act, chance) = network::sample(&self.thought.logits, can, dice);
        self.choice = Choice { memory: self.memory, can: *can, act, chance, bent };
        self.memory = network::store(&self.genome, &self.memory, &self.thought.hidden[0]);
        act
    }
}
