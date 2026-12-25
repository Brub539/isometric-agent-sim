//! How fast the world runs, alone and in training.

use std::path::Path;
use std::time::Instant;

use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;
use rayon::prelude::*;

use super::{Done, ALL};

pub fn run(path: &str) -> Done {
    let brains = stock::load(Path::new(path))?;
    let set = Settings { w: 64, h: 64, shape: 0, founders: 100, parts: ALL };
    let customs = Customs { mind: WHOLE, least: 100, frozen: true, ..Customs::default() };
    let grow = |k: u64| Population::new(set, k, brains.clone(), customs);
    let mut islands: Vec<Population> =
        (0..rayon::current_num_threads() as u64 * 2).map(grow).collect();
    let clock = Instant::now();
    let live = |p: &mut Population| {
        (0..4000)
            .map(|_| {
                p.tick();
                p.world.alive()
            })
            .sum::<usize>()
    };
    let steps: usize = islands.par_iter_mut().with_max_len(1).map(live).sum();
    println!(
        "living: {:.0} thousand steps a second",
        steps as f64 / clock.elapsed().as_secs_f64() / 1e3
    );

    let small = Settings { w: 32, h: 32, founders: 8, ..set };
    let genome = brains[0].brain.clone();
    let mut trainer = Trainer::new(small, 1, genome, Customs { least: 8, ..customs }, RECIPE);
    let clock = Instant::now();
    for _ in 0..40 {
        trainer.update();
    }
    let speed = trainer.steps as f64 / clock.elapsed().as_secs_f64() / 1e3;
    println!("training: {speed:.0} thousand steps a second");
    Ok(())
}
