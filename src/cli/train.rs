//! Trains an untrained brain on all cores and saves it along the way. Stopped at any time, it goes on
//! from the last save when started again. At the end it opens the page with the new brains.
//!
//! blind: praise and blame are dealt out at random. plain: no hint of what a tool, a home or a store
//! is worth. The name of a part of the mind (memory, tastes, places) or of the world (weapons, fire
//! and so on) switches that part off.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;

use super::{page, Done, ALL};

/// Millions of steps after which the brain is saved. Training ends with the last.
const SAVES: [f64; 13] = [0.0, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 28.0, 36.0, 48.0];

pub fn run(args: &[String]) -> Done {
    let out = Path::new(args.first().map_or("runs/1", String::as_str));
    let seed: u64 = args.get(1).map_or(Ok(1), |v| v.parse())?;
    let asked = |what: &str| args.iter().skip(2).any(|v| v == what);
    fs::create_dir_all(out)?;

    let without = PARTS.iter().enumerate().filter(|part| asked(part.1)).map(|(k, _)| 1 << k);
    let parts = without.fold(ALL & !if asked("plain") { HINTS } else { 0 }, |all, k: u32| all & !k);
    let off = FACULTIES.iter().position(|part| asked(part)).map_or(0, |k| 1 << k);
    let recipe = Recipe { blind: asked("blind"), ..RECIPE };
    let mut trainer = Trainer::untrained(seed, recipe, parts, WHOLE & !off);
    let mut batches = fs::read_to_string(out.join("log.txt")).map_or(0, |log| log.lines().count());
    let saved = out.join("state.f32");
    if let Ok(state) = stock::load_numbers(&saved) {
        trainer.resume(&state);
        println!("goes on from {:.0}M steps", trainer.steps as f64 / 1e6);
    }

    let end = SAVES[SAVES.len() - 1];
    let done = trainer.steps as f64 / 1e6;
    let mut saves = SAVES.iter().filter(|&&at| at == 0.0 || at > done).peekable();
    let mut log = fs::File::options().create(true).append(true).open(out.join("log.txt"))?;
    println!("batch   steps   life  days  people left  foresight  steps/s");
    loop {
        let steps = trainer.steps as f64 / 1e6;
        while let Some(at) = saves.next_if(|&&at| steps >= at) {
            let path = out.join(format!("m{at:04.1}.stock"));
            if !path.exists() {
                stock::save(&path, &[stock::one(&trainer.genome)])?;
            }
        }
        if steps >= end {
            break;
        }
        // Smaller steps towards the end.
        trainer.recipe.rate = RECIPE.rate * (1.0 - 0.8 * (steps / end) as f32);
        let clock = Instant::now();
        let b = trainer.update();
        batches += 1;
        let speed = b.lived / clock.elapsed().as_secs_f64() / 1e3;
        let (at, life) = (trainer.steps as f64 / 1e6, b.lived / b.deaths.max(1.0));
        let (days, left) = (b.lasted / DAY as f64, b.left);
        let sure = b.foresight;
        let line = format!(
            "{batches:5} {at:6.2}M {life:6.0} {days:5.1} {left:12.1} {sure:10.2} {speed:7.0}k"
        );
        println!("{line}");
        writeln!(log, "{line}")?;
        stock::save_numbers(&saved, &trainer.state())?;
    }
    page::run(out, true)
}
