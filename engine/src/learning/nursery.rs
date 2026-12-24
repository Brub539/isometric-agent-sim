//! Evolution under controlled conditions: many islands with a fixed population, side by side, and an
//! exchange of genomes between them now and then.

use rayon::prelude::*;

use super::colony::{Colony, Customs};
use super::genome::Genome;
use crate::rng::Rng;
use crate::settings::*;

/// One line of the record: tick, lives ended, ticks lived in all, causes of death, mean and spread of
/// what matters.
#[derive(Clone, Default)]
pub struct Report {
    pub tick: u64,
    pub seconds: f64,
    pub lived: u64,
    pub deaths: [u32; 10],
    pub meals: [f64; 9],
    pub actions: [u64; N_ACTIONS],
    pub units: f64,
    pub generation: f64,
}

pub struct Nursery {
    pub islands: Vec<Colony>,
    dice: Rng,
    pub tick: u64,
}

impl Nursery {
    pub fn new(set: Settings, seed: u64, islands: usize, founders: usize, stock: &[Genome], customs: Customs) -> Self {
        let islands = (0..islands as u64)
            .into_par_iter()
            .map(|k| Colony::new(set, seed.wrapping_mul(1_000_003).wrapping_add(k), founders, stock, customs))
            .collect();
        Nursery { islands, dice: Rng::from_seed(seed ^ 0xE1D0), tick: 0 }
    }

    /// Runs every island for a while. Each stays on one core, where its brains are already in the cache.
    pub fn run(&mut self, ticks: usize) -> Report {
        let start = std::time::Instant::now();
        let parts: Vec<Report> = self
            .islands
            .par_iter_mut()
            .with_max_len(1)
            .map(|c| {
                let mut r = Report::default();
                for _ in 0..ticks {
                    r.lived += c.world.energy.iter().filter(|&&e| e > 0.0).count() as u64;
                    c.tick(false);
                    for (i, &a) in c.actions.iter().enumerate() {
                        r.actions[a as usize] += (c.world.energy[i] > 0.0) as u64;
                        r.deaths[c.world.died[i] as usize] += 1;
                    }
                    for &(_, look, bite) in &c.world.meals {
                        r.meals[c.world.nature_of(look)] += bite as f64;
                    }
                }
                r
            })
            .collect();
        self.tick += ticks as u64;
        let mut all = Report { tick: self.tick, seconds: start.elapsed().as_secs_f64(), ..Report::default() };
        for r in &parts {
            all.lived += r.lived;
            all.deaths.iter_mut().zip(&r.deaths).for_each(|(a, b)| *a += b);
            all.meals.iter_mut().zip(&r.meals).for_each(|(a, b)| *a += b);
            all.actions.iter_mut().zip(&r.actions).for_each(|(a, b)| *a += b);
        }
        all.deaths[0] = 0;
        let mut n = 0.0f64;
        for c in &self.islands {
            for (i, f) in c.foragers.iter().enumerate() {
                if let Some(f) = f {
                    n += 1.0;
                    all.units += f.mind.units as f64;
                    all.generation += c.world.generation[i] as f64;
                }
            }
        }
        all.units /= n.max(1.0);
        all.generation /= n.max(1.0);
        all
    }

    /// Moves every island to new ground, with new hidden facts, and carries over genomes drawn from the
    /// whole nursery. What was learned on the old islands is lost; what was inherited is not.
    pub fn move_on(&mut self) {
        let stock = self.genomes();
        let set = self.islands[0].world.set;
        let customs = self.islands[0].customs;
        let founders = set.slots;
        let seeds: Vec<u64> = self.islands.iter().map(|_| (self.dice.unit() * 4e18) as u64).collect();
        self.islands = seeds.into_par_iter().map(|s| Colony::new(set, s, founders, &stock, customs)).collect();
    }

    /// The genomes of everyone alive.
    pub fn genomes(&self) -> Vec<Genome> {
        self.islands.iter().flat_map(|c| c.foragers.iter().flatten().map(|f| f.genome.clone())).collect()
    }
}
