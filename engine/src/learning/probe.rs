//! A feasibility test: do per-agent brains run fast enough, evolve, and gain from learning?

use rayon::prelude::*;

use super::brain::*;
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// Returns one row per report: tick, mean length of the lives that ended, share that died old, births so far,
/// seconds spent, mean plasticity gene.
pub fn run(set: Settings, worlds: usize, ticks: usize, every: usize, cfg: Learn, rate: f64, size: f32, seed: u64) -> Vec<[f64; 6]> {
    let labels = Descriptions::new();
    struct Island {
        world: World,
        brains: Vec<Option<Brain>>,
        dice: Rng,
        lives: Vec<(i32, bool)>,
        births: usize,
    }
    let mut islands: Vec<Island> = (0..worlds)
        .into_par_iter()
        .map(|k| {
            let founders = vec![0u8; set.slots];
            let world = World::new(set, seed * 1000 + k as u64, &founders);
            let mut dice = Rng::from_seed(seed * 77_777 + k as u64);
            let brains = (0..set.slots).map(|_| Some(Brain::grow(founder_genome(&mut dice), &labels))).collect();
            Island { world, brains, dice, lives: vec![], births: 0 }
        })
        .collect();
    let mut rows = vec![];
    let start = std::time::Instant::now();
    for block in 0..ticks / every {
        islands.par_iter_mut().for_each(|s| {
            let n = s.world.px.len();
            let mut actions = vec![0u8; n];
            for _ in 0..every {
                for i in 0..n {
                    if s.world.energy[i] > 0.0 {
                        actions[i] = s.brains[i].as_mut().unwrap().live(&s.world, i, cfg, &mut s.dice);
                    }
                }
                let ages: Vec<i32> = s.world.age.clone();
                s.world.step(&actions);
                for i in 0..n {
                    if s.world.died[i] != LIVING {
                        s.brains[i].as_mut().unwrap().end(s.world.died[i] == STARVED, cfg);
                        s.lives.push((ages[i] + 1, s.world.died[i] == OLD_AGE));
                    }
                }
                for k in 0..s.world.births.len() {
                    let (c, a, b) = s.world.births[k];
                    let genome = if a < 0 {
                        founder_genome(&mut s.dice)
                    } else {
                        let ga = s.brains[a as usize].as_ref().unwrap().genome.clone();
                        let gb = &s.brains[b as usize].as_ref().unwrap().genome;
                        child_genome(&ga, gb, rate, size, &mut s.dice)
                    };
                    s.brains[c] = Some(Brain::grow(genome, &labels));
                    s.births += 1;
                }
            }
        });
        let lives: Vec<(i32, bool)> = islands.iter_mut().flat_map(|s| std::mem::take(&mut s.lives)).collect();
        let n = lives.len().max(1) as f64;
        let plastic: f64 = islands.iter().flat_map(|s| s.brains.iter().flatten()).map(|b| b.genome[GENOME - 2] as f64).sum::<f64>()
            / (worlds * set.slots) as f64;
        rows.push([
            ((block + 1) * every) as f64,
            lives.iter().map(|l| l.0 as f64).sum::<f64>() / n,
            lives.iter().filter(|l| l.1).count() as f64 / n,
            islands.iter().map(|s| s.births).sum::<usize>() as f64,
            start.elapsed().as_secs_f64(),
            plastic,
        ]);
    }
    rows
}
