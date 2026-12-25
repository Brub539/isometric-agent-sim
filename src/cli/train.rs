//! Trains an untrained brain on all cores and saves it along the way. Stopped at any time, it goes on
//! from the last save when started again. At the end it opens the page with the new brains.
//!
//! blind: praise and blame are dealt out at random. The name of a part of the mind (memory, tastes,
//! places) or of the world (night, sleep, homes) switches that part off. Several can be named.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::{ppo::*, school::*};

use super::{all, page, Done};

/// Millions of steps after which the brain is saved. Training ends with the last.
const SAVES: [f64; 14] =
    [0.0, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 40.0, 56.0, 72.0];
/// Teachers, islands of each, decisions in a round, and ticks that an island lives on at a time.
const TEACHERS: u64 = 4;
const ISLANDS: usize = 6;
const ROUND: usize = 12_000;
const SLICE: usize = 25;
/// Millions of steps between two lines of news.
const NEWS: f64 = 0.5;

pub fn run(args: &[String]) -> Done {
    let out = Path::new(args.first().map_or("runs/1", String::as_str));
    let seed: u64 = args.get(1).map_or(Ok(1), |v| v.parse())?;
    let asked = |what: &str| args.iter().skip(2).any(|v| v == what);
    fs::create_dir_all(out)?;

    let named = |all: &[&str]| -> u32 {
        all.iter().enumerate().map(|(k, part)| (asked(part) as u32) << k).sum()
    };
    let (parts, mind) = (all() & !named(&PARTS), WHOLE & !named(&FACULTIES));
    let recipe = Recipe { blind: asked("blind"), ..RECIPE };
    let saved = out.join("state.f32");
    let state = stock::load_numbers(&saved)
        .unwrap_or_else(|_| Trainer::untrained(seed, recipe, parts, mind).state());
    let teacher = |k| {
        let mut trainer = Trainer::untrained(seed * 1000 + k, recipe, parts, mind);
        trainer.resume(&state);
        Teacher::new(trainer, ISLANDS, 0.0)
    };
    let mut teachers: Vec<Teacher> = (0..TEACHERS).map(teacher).collect();
    let steps = |teachers: &[Teacher]| teachers[0].trainer.steps as f64 / 1e6;

    let end = SAVES[SAVES.len() - 1];
    let done = steps(&teachers);
    if done > 0.0 {
        println!("goes on from {done:.1}M steps");
    }
    let mut saves = SAVES.iter().filter(|&&at| at == 0.0 || at > done).peekable();
    let mut log = fs::File::options().create(true).append(true).open(out.join("log.txt"))?;
    println!("  steps   life  winters  people left  steps/s");
    let (mut clock, mut news, mut lived, mut deaths) = (Instant::now(), done, 0.0, 0.0);
    loop {
        let at = steps(&teachers);
        while let Some(save) = saves.next_if(|&&save| at >= save) {
            let path = out.join(format!("m{save:04.1}.stock"));
            if !path.exists() {
                stock::save(&path, &[stock::one(&teachers[0].trainer.genome)])?;
            }
        }
        if at >= news + NEWS || at >= end {
            let speed = lived / clock.elapsed().as_secs_f64() / 1e3;
            let (life, swing) = (lived / f64::max(deaths, 1.0), 100.0 * teachers[0].trainer.swing);
            let left = 100.0 * teachers[0].kept;
            let line = format!("{at:6.1}M {life:6.0} {swing:7.0}% {left:11.0}% {speed:7.0}k");
            println!("{line}");
            writeln!(log, "{line}")?;
            stock::save_numbers(&saved, &teachers[0].trainer.state())?;
            (clock, news, lived, deaths) = (Instant::now(), at, 0.0, 0.0);
        }
        if at >= end {
            return page::run(out, true);
        }
        // Smaller steps towards the end.
        let rate = RECIPE.rate * (1.0 - 0.8 * (at / end) as f32);
        teachers.iter_mut().for_each(|t| t.trainer.recipe.rate = rate);
        let round = round(&mut teachers, ROUND, SLICE);
        (lived, deaths) = (lived + round.lived, deaths + round.deaths);
    }
}
