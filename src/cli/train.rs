//! Trains an untrained brain on all cores and saves it along the way. Stopped at any time, it goes on
//! from the last save when started again. At the end it opens the page with the new brains.
//! MILLIONS=200 before the command: so many million steps instead of 48.
//!
//! blind: praise and blame are dealt out at random. The name of a part of the mind (memory, tastes,
//! places) or of the world (night, sleep, homes) switches that part off. Several can be named.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::{island::SIZES, ppo::*, school::*};

use super::{all, page, Done};

/// Millions of steps after which the brain is saved. Training ends with the last, unless more are
/// asked for: then one more is saved every so often.
const SAVES: [f64; 13] = [0.0, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 40.0, 48.0];
const THEN: f64 = 24.0;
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

    let last = SAVES[SAVES.len() - 1];
    let end = std::env::var("MILLIONS").map_or(Ok(last), |v| v.parse::<f64>())?;
    let later = (1..).map(|k| last + THEN * k as f64);
    let mut saves: Vec<f64> = SAVES.into_iter().chain(later.take_while(|&at| at < end)).collect();
    saves.retain(|&at| at < end);
    saves.push(end);
    let done = steps(&teachers);
    if done > 0.0 {
        println!("goes on from {done:.1}M steps");
    }
    let mut saves = saves.iter().filter(|&&at| at == 0.0 || at > done).peekable();
    let mut log = fs::File::options().create(true).append(true).open(out.join("log.txt"))?;
    let without: Vec<&str> = args.iter().skip(2).map(String::as_str).collect();
    let mut story = Story::open(out, seed, &without)?;
    println!("  steps   life  winters  people left  steps/s");
    let (mut clock, mut news, mut lived, mut deaths) = (Instant::now(), done, 0.0, 0.0);
    loop {
        let at = steps(&teachers);
        while let Some(save) = saves.next_if(|&&save| at >= save) {
            let path = out.join(format!("m{save:04.1}.stock"));
            if !path.exists() {
                stock::save(&path, &[stock::one(&teachers[0].trainer.genome)])?;
                story.save(*save)?;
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
            story.stop()?;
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
        (story.lives, story.islands) = (story.lives + round.deaths, story.islands + round.ended);
    }
}

/// How a training went, for whoever tells of it later: training.txt. First what it was, then for each
/// brain that was saved the millions of steps, the seconds, the lives and the islands until then.
struct Story {
    file: fs::File,
    before: f64,
    clock: Instant,
    lives: f64,
    islands: f64,
}

impl Story {
    /// Begins one, or goes on with the one that is there.
    fn open(out: &Path, seed: u64, without: &[&str]) -> std::io::Result<Self> {
        let path = out.join("training.txt");
        let told = fs::read_to_string(&path).unwrap_or_default();
        let mut file = fs::File::options().create(true).append(true).open(&path)?;
        if told.is_empty() {
            let began = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            writeln!(file, "began {began}")?;
            let sizes = SIZES.map(|s| s.to_string()).join(" ");
            writeln!(file, "seed {seed}\nwithout {}", without.join(" "))?;
            writeln!(file, "cores {TEACHERS}\nsizes {sizes}")?;
        }
        let last = told.lines().rfind(|l| l.starts_with("save ") || l.starts_with("stop "));
        let mut all = last.unwrap_or("").split(' ').skip(2).filter_map(|v| v.parse::<f64>().ok());
        let mut next = || all.next();
        let first = TEACHERS as f64 * ISLANDS as f64;
        let (before, lives) = (next().unwrap_or(0.0), next().unwrap_or(0.0));
        let islands = next().unwrap_or(first);
        Ok(Story { file, before, clock: Instant::now(), lives, islands })
    }

    fn line(&mut self, what: &str) -> std::io::Result<()> {
        let seconds = self.before + self.clock.elapsed().as_secs_f64();
        writeln!(self.file, "{what} {seconds:.0} {:.0} {:.0}", self.lives, self.islands)
    }

    fn save(&mut self, millions: f64) -> std::io::Result<()> {
        self.line(&format!("save {millions}"))
    }

    /// From here it goes on if somebody ends it now.
    fn stop(&mut self) -> std::io::Result<()> {
        self.line("stop -")
    }
}
