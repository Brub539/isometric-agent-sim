//! A world whose foragers have brains of their own.

use rayon::prelude::*;

use super::genome::Genome;
use super::mind::{Mind, COSTS};
use crate::recording::{Recorder, Rhythm};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// What one hidden unit costs, as a share of the resting rate. All 32 burn 20%, like a human brain.
pub const THOUGHT: f64 = 0.20 / 32.0;

/// How a colony lives: which parts of the brain are on, and how genes reach the next generation.
#[derive(Clone, Copy)]
pub struct Customs {
    pub parts: u32,
    pub inherit: Inherit,
    pub mutation_rate: f64,
    pub mutation_size: f32,
}

/// Where a newcomer's brain genes come from.
#[derive(Clone, Copy, PartialEq)]
pub enum Inherit {
    /// A random genome each time: learning without evolution.
    Nothing,
    Parents,
    /// One of the founders' genomes, unchanged: evolution stands still, so that brains can be compared.
    Stock,
}

pub struct Forager {
    pub genome: Genome,
    pub mind: Mind,
    dice: Rng,
}

pub struct Colony {
    pub world: World,
    pub customs: Customs,
    pub foragers: Vec<Option<Box<Forager>>>,
    unborn: Vec<Option<Genome>>,
    stock: Vec<Genome>,
    pub actions: Vec<u8>,
    /// What everyone did the tick before.
    pub before: Vec<u8>,
    pub recorder: Option<Box<Recorder>>,
    dice: Rng,
}

impl Forager {
    fn new(genome: Genome, parts: u32, seed: u64) -> Option<Box<Self>> {
        Some(Box::new(Forager { mind: Mind::grow(&genome, parts), genome, dice: Rng::from_seed(seed) }))
    }
}

impl Colony {
    /// Founders take their genomes from `stock`, in turn, or get random ones if it is empty.
    pub fn new(set: Settings, seed: u64, founders: usize, stock: &[Genome], customs: Customs) -> Self {
        let world = World::new(set, seed, &vec![0; founders]);
        let mut dice = Rng::from_seed(seed ^ 0xC01_0717);
        let n = set.slots;
        let mut c = Colony {
            foragers: (0..n).map(|_| None).collect(),
            unborn: vec![None; n],
            stock: if customs.inherit == Inherit::Stock { stock.to_vec() } else { vec![] },
            actions: vec![0; n],
            before: vec![0; n],
            recorder: None,
            customs,
            dice,
            world,
        };
        for i in 0..founders {
            if stock.is_empty() {
                c.found(i, Genome::founder(&mut dice));
            } else {
                c.settle(i, stock[dice.below(stock.len())].clone());
            }
        }
        c.dice = dice;
        c
    }

    pub fn record(&mut self, seed: u64, rhythm: Rhythm) {
        self.recorder = Some(Box::new(Recorder::new(self, seed, rhythm)));
    }

    /// The record so far, as a file. Recording goes on.
    pub fn recorded(&self) -> Option<Vec<u8>> {
        self.recorder.as_ref().map(|r| r.file(self))
    }

    /// Someone from elsewhere, who brings a body too.
    fn settle(&mut self, i: usize, genome: Genome) {
        self.world.embody(i, genome.body());
        self.found(i, genome);
    }

    /// Puts a brain into the body in slot i.
    fn found(&mut self, i: usize, mut genome: Genome) {
        genome.set_body(&self.world.genes[i]);
        let seed = (self.world.uid[i] as u64) << 32 ^ self.dice.0 as u64;
        self.foragers[i] = Forager::new(genome, self.customs.parts, seed);
        self.weigh(i);
    }

    fn weigh(&mut self, i: usize) {
        if self.customs.parts & COSTS != 0 {
            self.world.thinking[i] = THOUGHT * self.foragers[i].as_ref().unwrap().mind.units as f64;
        }
    }

    /// Everybody thinks. Minds only read the world, so they can do it side by side; each has its own dice,
    /// so the outcome is the same on any number of threads.
    fn think(&mut self, together: bool) {
        let (world, parts) = (&self.world, self.customs.parts);
        let one = |(i, (f, a)): (usize, (&mut Option<Box<Forager>>, &mut u8))| {
            if world.energy[i] > 0.0 {
                let f = f.as_mut().unwrap();
                *a = f.mind.live(world, i, parts, &mut f.dice);
            }
        };
        if together {
            self.foragers.par_iter_mut().zip(self.actions.par_iter_mut()).enumerate().with_min_len(8).for_each(one);
        } else {
            self.foragers.iter_mut().zip(self.actions.iter_mut()).enumerate().for_each(one);
        }
    }

    pub fn alive(&self) -> usize {
        self.world.energy.iter().filter(|&&e| e > 0.0).count()
    }

    pub fn tick(&mut self, together: bool) {
        self.before.copy_from_slice(&self.actions);
        self.think(together);
        let actions = std::mem::take(&mut self.actions);
        self.world.step(&actions);
        self.actions = actions;
        let mut recorder = self.recorder.take();
        if let Some(r) = &mut recorder {
            r.after_step(self);
        }
        self.pass_on();
        if let Some(r) = &mut recorder {
            r.after_births(self);
        }
        self.recorder = recorder;
    }

    /// A genome from outside the island's families.
    fn stranger(&mut self) -> Genome {
        if self.stock.is_empty() { Genome::founder(&mut self.dice) } else { self.stock[self.dice.below(self.stock.len())].clone() }
    }

    fn child_of(&mut self, a: usize, b: usize) -> Genome {
        if self.customs.inherit != Inherit::Parents {
            return self.stranger();
        }
        let (a, b) = (self.foragers[a].as_ref().unwrap(), self.foragers[b].as_ref().unwrap());
        Genome::child(&a.genome, &b.genome, self.customs.mutation_rate, self.customs.mutation_size, &mut self.dice)
    }

    /// Genes follow the births and conceptions of this tick.
    fn pass_on(&mut self) {
        let living = self.world.set.has(BIRTHS);
        // Children first: a slot freed by a death may hold a child already, and its parents' genomes
        // are still where they were.
        let mut newcomers = vec![];
        for c in 0..self.actions.len() {
            let mother = self.world.born[c];
            if mother == 0 {
                continue;
            }
            let genome = if mother < 0 {
                self.stranger()
            } else if living {
                self.unborn[mother as usize - 1].take().unwrap()
            } else {
                self.child_of(mother as usize - 1, self.world.conceived[c] as usize - 1)
            };
            newcomers.push((c, genome));
        }
        for (c, genome) in newcomers {
            if self.stock.is_empty() {
                self.found(c, genome);
            } else {
                self.settle(c, genome);
            }
        }
        if living {
            for a in 0..self.actions.len() {
                if self.world.conceived[a] > 0 {
                    self.unborn[a] = Some(self.child_of(a, self.world.conceived[a] as usize - 1));
                }
            }
        }
        for i in 0..self.actions.len() {
            if self.world.energy[i] <= 0.0 {
                self.foragers[i] = None;
            }
        }
    }
}
