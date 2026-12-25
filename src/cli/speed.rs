//! How fast the world runs, alone and in training.

use std::path::Path;
use std::time::Instant;

use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;
use rayon::prelude::*;

use super::{all, Done};

pub fn run(path: &str) -> Done {
    let brains = stock::load(Path::new(path))?;
    let set = Settings { w: 96, h: 96, founders: 200, parts: all() };
    let customs = Customs { mind: WHOLE, frozen: true, ..Customs::default() };
    let grow = |k: u64| Population::new(set, k, brains.clone(), customs);
    let count = 2 * rayon::current_num_threads() as u64;
    let mut islands: Vec<Population> = (0..count).map(grow).collect();
    let clock = Instant::now();
    let tick = |p: &mut Population| {
        p.tick();
        p.world.alive()
    };
    let live = |p: &mut Population| (0..2000).map(|_| tick(p)).sum::<usize>();
    let steps: usize = islands.par_iter_mut().with_max_len(1).map(live).sum();
    let speed = steps as f64 / clock.elapsed().as_secs_f64() / 1e3;
    println!("living: {speed:.0} thousand steps a second");

    let mut trainer = Trainer::untrained(1, RECIPE, all(), WHOLE);
    trainer.go_on_from(&brains[0].brain[..]);
    let clock = Instant::now();
    (0..3).for_each(|_| {
        trainer.update();
    });
    let speed = trainer.steps as f64 / clock.elapsed().as_secs_f64() / 1e3;
    println!("training: {speed:.0} thousand steps a second");
    Ok(())
}
