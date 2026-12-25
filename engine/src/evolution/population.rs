//! One island and the brains of everyone on it.

use crate::agent::senses::Senses;
use crate::brain::genome::{cross, mutate, random, Genome, Mutation};
use crate::brain::{Brain, LEARNS, PLACES_KNOWN, TASTES, WATCHES};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// A whole creature: the genes of its brain and those of its body.
#[derive(Clone)]
pub struct Creature {
    pub brain: Genome,
    /// None takes whatever body the world gives.
    pub body: Option<[f64; N_GENES]>,
    pub generation: i32,
}

#[derive(Clone, Copy)]
pub struct Customs {
    /// The parts of a mind that are switched on.
    pub mind: u32,
    pub mutation: Mutation,
    /// Newcomers are drawn from the stock instead of being children of the living: evolution stands still.
    pub frozen: bool,
}

fn sense(world: &World, i: usize, brain: &Brain, mind: u32, s: &mut Senses) {
    world.sense(i, s);
    brain.notebook.read(world, i, s, mind & TASTES != 0, mind & PLACES_KNOWN != 0);
}

/// Tiles from which one can make out what someone is eating.
const WATCHING: f64 = 3.0;

pub struct Population {
    pub world: World,
    pub brains: Vec<Option<Box<Brain>>>,
    pub customs: Customs,
    stock: Vec<Creature>,
    actions: Vec<u8>,
    comfort: Vec<f64>,
    /// What the last tick brought each.
    pub rewards: Vec<f32>,
    /// Genes of children not yet born, by the row of the mother.
    unborn: Vec<Option<Genome>>,
    dice: Rng,
}

impl Population {
    /// Founders are drawn from the stock. Without one they have random brains.
    pub fn new(set: Settings, seed: u64, stock: Vec<Creature>, customs: Customs) -> Self {
        let mut p = Population {
            world: World::new(set, seed),
            brains: vec![],
            customs,
            stock,
            actions: vec![],
            comfort: vec![],
            rewards: vec![],
            unborn: vec![],
            dice: Rng::from_seed(seed ^ 0xB4A1_4D1C_E000),
        };
        for i in 0..set.founders {
            p.make_room();
            p.arrive(i);
        }
        p
    }

    fn make_room(&mut self) {
        let n = self.world.agents.len();
        self.brains.resize_with(n, || None);
        self.unborn.resize_with(n, || None);
        self.actions.resize(n, REST);
        self.comfort.resize(n, 0.0);
        self.rewards.resize(n, 0.0);
    }

    fn begin(&mut self, i: usize, genome: Genome) {
        self.brains[i] = Some(Box::new(Brain::new(genome)));
        self.comfort[i] = self.world.comfort(i);
        self.rewards[i] = 0.0;
    }

    /// Someone from outside takes row i.
    fn arrive(&mut self, i: usize) {
        let brain = if self.stock.is_empty() {
            random(&mut self.dice)
        } else {
            let c = self.stock[self.dice.below(self.stock.len())].clone();
            if let Some(body) = c.body {
                self.world.embody(i, body);
            }
            self.world.agents.generation[i] = c.generation;
            c.brain
        };
        self.begin(i, brain);
    }

    fn child_of(&mut self, a: usize, b: usize) -> Option<Genome> {
        let (mother, father) = (self.brains[a].as_ref()?, self.brains[b].as_ref()?);
        let mut genome = cross(&mother.genome, &father.genome, &mut self.dice);
        mutate(&mut genome, self.customs.mutation, &mut self.dice);
        Some(genome)
    }

    pub fn tick(&mut self) {
        self.think();
        self.act();
    }

    /// Everyone does what they chose, and finds out what came of it.
    pub fn act(&mut self) {
        // Whoever dies this tick may be replaced in it by a child of two others, so keep their brains until then.
        self.world.step(&self.actions);
        self.make_room();
        for i in (0..self.brains.len()).filter(|&i| self.brains[i].is_some()) {
            self.rewards[i] = self.world.reward(i, self.comfort[i]) as f32;
            self.comfort[i] = self.world.comfort(i);
        }
        self.births();
        self.look_back();
    }

    /// What i senses, with what it remembers of places, plants and people.
    pub fn senses(&self, i: usize, brain: &Brain) -> Senses {
        let mut s = Senses::default();
        sense(&self.world, i, brain, self.customs.mind, &mut s);
        s
    }

    pub fn think(&mut self) {
        let Population { world, brains, actions, rewards, customs, dice, .. } = self;
        let mut senses = Senses::default();
        for (i, slot) in brains.iter_mut().enumerate() {
            let Some(brain) = slot else { continue };
            if world.agents.energy[i] <= 0.0 {
                continue;
            }
            sense(world, i, brain, customs.mind, &mut senses);
            brain.senses.clone_from(&senses);
            actions[i] = brain.decide(rewards[i], &world.possible(i), customs.mind, dice);
        }
    }

    fn births(&mut self) {
        for i in 0..self.brains.len() {
            let (born, conceived) = (self.world.agents.born[i], self.world.agents.conceived[i]);
            if born == 0 && conceived > 0 {
                self.unborn[i] = self.child_of(i, conceived as usize - 1);
            }
        }
        for i in 0..self.brains.len() {
            let born = self.world.agents.born[i];
            if born == 0 {
                if self.world.agents.energy[i] <= 0.0 {
                    self.brains[i] = None;
                }
                continue;
            }
            let grown = !self.world.set.has(BIRTHS);
            if born < 0 || (grown && self.customs.frozen) {
                self.arrive(i);
                continue;
            }
            let mother = born as usize - 1;
            let genome = if grown {
                self.child_of(mother, self.world.agents.conceived[i] as usize - 1)
            } else {
                self.unborn[mother].take()
            };
            let genome = genome.unwrap_or_else(|| random(&mut self.dice));
            self.begin(i, genome);
        }
    }

    /// Everyone notes what happened to them, and the young watch their elders.
    fn look_back(&mut self) {
        for i in 0..self.brains.len() {
            if let Some(brain) = &mut self.brains[i] {
                brain.notebook.write(&self.world, i);
            }
        }
        if self.customs.mind & WATCHES == 0 {
            return;
        }
        for i in 0..self.brains.len() {
            if self.world.agents.age[i] >= ADULT || self.world.agents.energy[i] <= 0.0 {
                continue;
            }
            let Some(mut young) = self.brains[i].take() else { continue };
            if self.customs.mind & LEARNS != 0 && self.world.agents.carried[i] {
                let mother = self.world.mother_near(i).and_then(|m| self.brains[m].as_ref());
                mother.inspect(|m| young.watch(m));
            }
            self.world.each_near(i, WATCHING, |j| {
                let look = self.world.agents.ate[j];
                let older = self.world.agents.age[j] > self.world.agents.age[i];
                if let Some(elder) = self.brains[j].as_ref().filter(|_| older && (look as usize) < LOOKS) {
                    young.notebook.watch(look as usize, &elder.notebook);
                }
            });
            self.brains[i] = Some(young);
        }
    }

    /// Gives everyone the same inborn network, newcomers too. What each has learned stays.
    pub fn share(&mut self, genome: &Genome) {
        for brain in self.brains.iter_mut().flatten() {
            brain.genome.copy_from_slice(&genome[..]);
        }
        self.stock = vec![Creature { brain: genome.clone(), body: None, generation: 0 }];
    }

    pub fn creatures(&self) -> Vec<Creature> {
        let creature = |(i, b): (usize, &Option<Box<Brain>>)| {
            let a = &self.world.agents;
            b.as_ref().map(|b| Creature {
                brain: b.genome.clone(),
                body: Some(a.genes[i]),
                generation: a.generation[i],
            })
        };
        self.brains.iter().enumerate().filter_map(creature).collect()
    }
}
