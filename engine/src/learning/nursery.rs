//! Evolution under controlled conditions: many islands with a fixed population, side by side, and an
//! exchange of genomes between them now and then.

use rayon::prelude::*;

use super::colony::{Colony, Customs};
use super::genome::Genome;
use super::mind::{Mind, OPINIONS};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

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
    pub alive: usize,
    pub children: u32,
    /// What the living were born knowing about plants and animals, and what they know now. See `judge`.
    pub inborn: [f64; 2],
    pub known: [f64; 2],
    /// For every island: ticks lived, lives ended, and what they know of plants beyond what they were born with.
    pub each: Vec<[f64; 3]>,
}

/// How well opinions fit the facts of an island. Plants: how much likelier it is to eat one that feeds than
/// one that poisons. Animals: how much more it shuns those that bite than those that do not.
pub fn judge(w: &World, opinion: &[f32; OPINIONS]) -> [f64; 2] {
    let mean = |from: usize, facts: &[u8], kinds: &[u8]| {
        let hits = facts.iter().enumerate().filter(|(_, f)| kinds.contains(f)).map(|(k, _)| opinion[from + k] as f64);
        hits.sum::<f64>() / kinds.len() as f64
    };
    let (n, a) = (&w.facts.nature, &w.facts.animal_look);
    // animal_look lists the look of each kind; turn it round.
    let mut kind_of = [0u8; 4];
    a.iter().enumerate().for_each(|(kind, &look)| kind_of[look as usize] = kind as u8);
    [
        mean(0, n, &[STAPLE, SWEET, ROOT, JUICY]) - mean(0, n, &[POISON, SLY]),
        mean(LOOKS, &kind_of, &[STALKER, CHASER]) - mean(LOOKS, &kind_of, &[GRAZER]),
    ]
}

pub struct Nursery {
    pub islands: Vec<Colony>,
    founders: usize,
    dice: Rng,
    pub tick: u64,
}

impl Nursery {
    pub fn new(set: Settings, seed: u64, islands: usize, founders: usize, stock: &[Genome], customs: Customs) -> Self {
        let islands = (0..islands as u64)
            .into_par_iter()
            .map(|k| Colony::new(set, seed.wrapping_mul(1_000_003).wrapping_add(k), founders, stock, customs))
            .collect();
        Nursery { islands, founders, dice: Rng::from_seed(seed ^ 0xE1D0), tick: 0 }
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
                    r.lived += c.alive() as u64;
                    c.tick(false);
                    r.children += c.world.agents.born.iter().filter(|&&b| b > 0).count() as u32;
                    for (i, &a) in c.actions.iter().enumerate() {
                        r.actions[a as usize] += (c.world.agents.energy[i] > 0.0) as u64;
                        r.deaths[c.world.agents.died[i] as usize] += 1;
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
            all.children += r.children;
            all.deaths.iter_mut().zip(&r.deaths).for_each(|(a, b)| *a += b);
            all.meals.iter_mut().zip(&r.meals).for_each(|(a, b)| *a += b);
            all.actions.iter_mut().zip(&r.actions).for_each(|(a, b)| *a += b);
        }
        all.deaths[0] = 0;
        let mut n = 0.0f64;
        for (c, r) in self.islands.iter().zip(&parts) {
            let (mut learned, before) = (0.0, n);
            for (i, f) in c.foragers.iter().enumerate() {
                if let Some(f) = f {
                    n += 1.0;
                    all.units += f.mind.units as f64;
                    all.generation += c.world.agents.generation[i] as f64;
                    let birth = Mind::grow(&f.genome, c.customs.parts).opinions(&c.world);
                    let (then, now) = (judge(&c.world, &birth), judge(&c.world, &f.mind.opinions(&c.world)));
                    learned += now[0] - then[0];
                    for k in 0..2 {
                        all.inborn[k] += then[k];
                        all.known[k] += now[k];
                    }
                }
            }
            all.each.push([r.lived as f64, r.deaths[1..].iter().sum::<u32>() as f64, learned / (n - before).max(1.0)]);
        }
        all.alive = n as usize;
        all.units /= n.max(1.0);
        all.generation /= n.max(1.0);
        all.inborn.iter_mut().chain(&mut all.known).for_each(|v| *v /= n.max(1.0));
        all
    }

    /// Moves every island to new ground, with new hidden facts, and carries over genomes drawn from the
    /// whole nursery. What was learned on the old islands is lost; what was inherited is not.
    pub fn move_on(&mut self) {
        let stock = self.genomes();
        let set = self.islands[0].world.set;
        let customs = self.islands[0].customs;
        let founders = self.founders;
        let seeds: Vec<u64> = self.islands.iter().map(|_| (self.dice.unit() * 4e18) as u64).collect();
        self.islands = seeds.into_par_iter().map(|s| Colony::new(set, s, founders, &stock, customs)).collect();
    }

    /// Deals every island new hidden facts under the feet of those who live there. What they knew is now wrong.
    pub fn upheaval(&mut self) {
        self.islands.iter_mut().for_each(|c| c.world.draw_facts());
    }

    /// The genomes of everyone alive.
    pub fn genomes(&self) -> Vec<Genome> {
        self.islands.iter().flat_map(|c| c.foragers.iter().flatten().map(|f| f.genome.clone())).collect()
    }
}
