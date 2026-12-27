//! The mind of a forager: one recurrent network that it is born with, and a notebook for places,
//! plants and people.

pub mod genome;
pub mod math;
pub mod network;
pub mod notebook;
pub mod packed;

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
pub const FACULTIES: [&str; 3] = ["memory", "tastes", "places"];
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
    /// What it had a whim for just then, and how strong.
    pub whim: (u8, f32),
}

impl Default for Choice {
    fn default() -> Self {
        Choice { memory: [0.0; MEMORY], can: [false; CHOICES], act: REST, chance: 0.0, whim: (REST, 0.0) }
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
    /// The tile it is on its way to, or -1, ticks until it thinks again, and which way it goes when
    /// it goes nowhere in particular.
    pub goal: i32,
    /// The row of the animal it runs after, or -1.
    pub prey: i32,
    /// What it is going to do to the tile that it goes to, or REST.
    pub job: u8,
    pub busy: u8,
    pub heading: u8,
    /// The tiles with food that it knew of when it began to pick, or -1.
    pub meals: [i32; 3],
    /// In training only: a choice that it likes for a while for no reason, how much, and until when.
    pub whim: (u8, f32),
    pub whim_until: i32,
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
            goal: -1,
            prey: -1,
            job: REST,
            busy: 0,
            heading: 1,
            meals: [-1; 3],
            whim: (REST, 0.0),
            whim_until: 0,
        }
    }

    /// Thinks and chooses. `senses` hold what the eyes and the body report and what the notebook
    /// adds.
    pub fn decide(&mut self, can: &[bool; CHOICES], parts: u32, dice: &mut Rng) -> u8 {
        if parts & REMEMBERS == 0 {
            self.memory = [0.0; MEMORY];
        }
        self.told.pack(&self.senses);
        network::think(&self.genome, &self.told, &self.memory, &mut self.thought);
        self.thought.logits[self.whim.0 as usize] += self.whim.1;
        let (act, chance) = network::sample(&self.thought.logits, can, dice);
        self.choice = Choice { memory: self.memory, can: *can, act, chance, whim: self.whim };
        self.memory = network::store(&self.genome, &self.memory, &self.thought.hidden[0]);
        act
    }
}
