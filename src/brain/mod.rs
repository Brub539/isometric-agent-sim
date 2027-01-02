//! The mind of a forager: one recurrent network that it is born with, and a notebook for places,
//! plants and people.

pub mod genome;
pub mod math;
pub mod network;
pub mod notebook;
pub mod packed;
pub mod reasons;

use crate::agent::places::way_from;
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

/// A number for each sort of goal, then how much a tile of the way there counts against it, and what it counts to fetch wood first.
pub type Bent = [f32; SORTS + 2];

/// Adds what somebody is given to by nature to what it wants, and takes off what it is to get there. What it has begun, and
/// what others ask it to do, is not measured by the way.
pub fn lean(logits: &mut [f32; CHOICES], bent: &Bent, told: &Packed) {
    let of = |goal: u8| bent[GOAL_KINDS[goal as usize].1 as usize];
    let way = |place: &[(u16, f32)]| if bent[SORTS] == 0.0 { 0.0 } else { bent[SORTS] * tiles_to(place) };
    let first = |goal: u8| if TAKES_WOOD.contains(&goal) { bent[SORTS + 1] } else { 0.0 };
    for (c, &(goal, q)) in OPTIONS.iter().enumerate() {
        logits[c] += of(goal) - first(goal);
        if q > 0 && q != AT_IT {
            logits[c] -= way(told.place(q));
        }
    }
    logits[GO_ON] += of(told.at);
    for k in 0..SITES {
        let far = if k < told.tiles() { way(told.near(k)) } else { 0.0 };
        for (j, &goal) in ON_GROUND.iter().enumerate() {
            logits[site_choice(j, k)] += of(goal) - far - first(goal);
        }
    }
}

/// The way to a place, from how near it looks.
fn tiles_to(place: &[(u16, f32)]) -> f32 {
    let near = place.iter().find(|f| f.0 == P_NEAR as u16).map_or(1.0, |f| f.1);
    way_from(near).min(FAR_ENOUGH)
}

impl Default for Choice {
    fn default() -> Self {
        Choice { memory: [0.0; MEMORY], can: [false; CHOICES], act: 0, chance: 0.0, bent: [0.0; SORTS + 2] }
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

    /// Lets go of what went through it. The next decision works all of it out anew; until then it can't say why.
    pub fn forget_thoughts(&mut self) {
        (self.senses, self.told, self.thought) = (Senses::default(), Packed::default(), Thought::default());
    }

    /// Thinks and chooses. `senses` hold what the eyes and the body report and what the notebook
    /// adds.
    pub fn decide(&mut self, can: &[bool; CHOICES], parts: u32, bent: Bent, dice: &mut Rng) -> u8 {
        if parts & REMEMBERS == 0 {
            self.memory = [0.0; MEMORY];
        }
        self.told.pack(&self.senses);
        network::think(&self.genome, &self.told, &self.memory, &mut self.thought);
        lean(&mut self.thought.logits, &bent, &self.told);
        let (act, chance) = network::sample(&self.thought.logits, can, dice);
        self.choice = Choice { memory: self.memory, can: *can, act, chance, bent };
        self.memory = network::store(&self.genome, &self.memory, &self.thought.hidden[0]);
        act
    }
}
