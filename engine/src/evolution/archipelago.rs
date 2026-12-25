//! Many islands side by side. Now and then everyone moves on to new ones: what they were born with goes along, what
//! they learned does not, so instinct can only hold what is true everywhere.

use std::sync::Arc;

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use crate::rng::Rng;
use crate::settings::*;

/// What happened on one island over a stretch of time.
#[derive(Clone, Default)]
pub struct Report {
    /// Ticks lived by all together, and lives that ended.
    pub lived: u64,
    pub dead: u64,
    pub alive: u64,
    pub generation: f64,
    pub deaths: [u64; CAUSES],
    /// How often each act succeeded.
    pub acts: [u64; N_ACTIONS],
}

impl Report {
    pub fn life(&self) -> f64 {
        self.lived as f64 / self.dead.max(1) as f64
    }

    pub fn total(all: &[Report]) -> Report {
        let mut sum = Report::default();
        for r in all {
            sum.lived += r.lived;
            sum.dead += r.dead;
            sum.alive += r.alive;
            sum.generation += r.generation * r.alive as f64;
            sum.deaths.iter_mut().zip(&r.deaths).for_each(|(a, b)| *a += b);
            sum.acts.iter_mut().zip(&r.acts).for_each(|(a, b)| *a += b);
        }
        sum.generation /= sum.alive.max(1) as f64;
        sum
    }
}

impl Population {
    pub fn run(&mut self, ticks: usize) -> Report {
        let mut r = Report::default();
        for _ in 0..ticks {
            self.tick();
            let a = &self.world.agents;
            for i in 0..a.len() {
                r.lived += (a.energy[i] > 0.0) as u64;
                r.deaths[a.died[i] as usize] += (a.died[i] != LIVING) as u64;
                r.acts[a.last_action[i] as usize] += a.worked[i] as u64;
            }
        }
        r.dead = r.deaths.iter().sum();
        let a = &self.world.agents;
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            r.alive += 1;
            r.generation += a.generation[i] as f64;
        }
        r.generation /= r.alive.max(1) as f64;
        r
    }
}

pub struct Archipelago {
    pub islands: Vec<Population>,
    dice: Rng,
}

impl Archipelago {
    pub fn new(set: Settings, seed: u64, islands: usize, stock: &[Creature], customs: Customs) -> Self {
        let mut dice = Rng::from_seed(seed);
        let seeds: Vec<u64> = (0..islands).map(|_| (dice.unit() * 4e18) as u64).collect();
        let grow = |s: u64| {
            let mut p = Population::new(set, s, stock.to_vec(), customs);
            // Each island is at another time of the year.
            p.world.tick = (s % YEAR as u64) as i32;
            p
        };
        Archipelago { islands: seeds.into_par_iter().map(grow).collect(), dice }
    }

    /// Runs every island for a while. Each stays on one core, where its brains are already in the cache.
    pub fn run(&mut self, ticks: usize) -> Vec<Report> {
        self.islands.par_iter_mut().with_max_len(1).map(|p| p.run(ticks)).collect()
    }

    /// The same, but parents are drawn from everyone alive anywhere, by a list renewed every so often.
    pub fn evolve(&mut self, ticks: usize) -> Report {
        const RENEW: usize = 100;
        let mut all = vec![];
        for _ in 0..ticks / RENEW {
            let stock = Arc::new(self.creatures());
            self.islands.iter_mut().for_each(|p| p.stock = stock.clone());
            all.push(Report::total(&self.run(RENEW)));
        }
        let mut sum = Report::total(&all);
        sum.alive /= all.len() as u64;
        sum
    }

    pub fn creatures(&self) -> Vec<Creature> {
        self.islands.iter().flat_map(Population::creatures).collect()
    }

    pub fn move_on(&mut self) {
        let stock = self.creatures();
        let (set, customs) = (self.islands[0].world.set, self.islands[0].customs);
        let seeds: Vec<u64> = self.islands.iter().map(|_| (self.dice.unit() * 4e18) as u64).collect();
        let grow = |s: u64| Population::new(set, s, stock.clone(), customs);
        self.islands = seeds.into_par_iter().map(grow).collect();
    }
}
