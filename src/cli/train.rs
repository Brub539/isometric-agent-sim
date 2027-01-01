//! Trains an untrained brain on all cores and saves it along the way. Stopped at any time, it goes on
//! from the last save when started again. At the end it opens the page with the new brains.
//!
//! until-done: it doesn't end after 48 million steps, but when people no longer gain by it, some 200
//! million. See `patience`.
//! blind: praise and blame are dealt out at random. The name of a part of the mind (memory, tastes,
//! places) or of the world (night, sleep, homes) switches that part off. Several can be named.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::{
    island::SIZES,
    patience::{Patience, LOOK},
    ppo::*,
    school::*,
};

use super::{all, page, Done};

/// Millions of steps after which the brain is saved. Training ends with the last.
const SAVES: [f64; 13] = [0.0, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 40.0, 48.0];
/// And between two saves after that, if it goes on.
const LATER: f64 = 24.0;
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
    let knob = |name: &str, usual: f32| -> f32 {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual)
    };
    let recipe = Recipe {
        blind: asked("blind"),
        entropy: knob("ENTROPY", RECIPE.entropy),
        never: knob("NEVER", RECIPE.never),
        even: knob("EVEN", RECIPE.even),
        unusual: knob("UNUSUAL", RECIPE.unusual),
        ..RECIPE
    };
    let mut recipe = recipe;
    if knob("LEAN", 1.0) == 0.0 {
        recipe.stages = [isosim_engine::training::island::Stage::Landing; 4];
    }
    // STAGES: which stages of life islands begin in, as four numbers, such as 0013.
    if let Ok(v) = std::env::var("STAGES") {
        let all = isosim_engine::training::island::Stage::ALL;
        for (k, c) in v.chars().take(4).enumerate() {
            recipe.stages[k] = all[(c as usize).saturating_sub('0' as usize).min(all.len() - 1)];
        }
    }
    recipe.credit.views[0].lambda = knob("LAMBDA", recipe.credit.views[0].lambda);
    recipe.credit.views[0].gamma = knob("GAMMA", recipe.credit.views[0].gamma);
    recipe.credit.far = knob("FAR", recipe.credit.far);
    recipe.credit.views[1].gamma = knob("FAR_GAMMA", recipe.credit.views[1].gamma);
    recipe.credit.views[1].lambda = knob("FAR_LAMBDA", recipe.credit.views[1].lambda);
    let saved = out.join("state.f32");
    let state = stock::load_numbers(&saved)
        .unwrap_or_else(|_| Trainer::untrained(seed, recipe, parts, mind).state());
    if state.len() != STATE {
        let out = out.display();
        return Err(format!("{out} holds the training of an older brain: name another folder").into());
    }
    // START: a trained brain to go on from, in another world or with other wants. The judge learns
    // alone for a while first, since it knows nothing yet.
    let start = std::env::var_os("START").filter(|_| !saved.exists());
    let start = start.map(|from| stock::load(Path::new(&from))).transpose()?;
    let teacher = |k| {
        let mut trainer = Trainer::untrained(seed * 1000 + k, recipe, parts, mind);
        trainer.resume(&state);
        if let Some(from) = &start {
            trainer.go_on_from(&from[0].brain[..]);
            trainer.swing = 1.0;
        }
        let mut teacher = Teacher::new(trainer, ISLANDS, 0.0);
        if start.is_some() {
            teacher.listen(40);
        }
        teacher
    };
    let mut teachers: Vec<Teacher> = (0..TEACHERS).map(teacher).collect();
    let steps = |teachers: &[Teacher]| teachers[0].trainer.steps as f64 / 1e6;

    let last = SAVES[SAVES.len() - 1];
    let until_done = asked("until-done");
    let most = if until_done || std::env::var("LONG").is_ok() { f64::MAX } else { last };
    let mut end = std::env::var("MILLIONS").map_or(Ok(most), |v| v.parse::<f64>())?.min(most);
    // How people fared at each look, a line for each.
    let looks = out.join("looks.txt");
    let mut patience = Patience::default();
    for line in fs::read_to_string(&looks).unwrap_or_default().lines() {
        patience.tell(line.parse()?);
    }
    let done = steps(&teachers);
    if done > 0.0 {
        println!("goes on from {done:.1}M steps");
    }
    let mut look = patience.next(done);
    let later = (1..).map(|k| last + LATER * k as f64);
    let saves = SAVES.into_iter().chain(later);
    let mut saves = saves.filter(|&at| at == 0.0 || at > done).peekable();
    let mut log = fs::File::options().create(true).append(true).open(out.join("log.txt"))?;
    let without: Vec<&str> =
        args.iter().skip(2).map(String::as_str).filter(|v| *v != "until-done").collect();
    let mut slow = teachers[0].trainer.genome.clone();
    let mut story = Story::open(out, seed, &without)?;
    println!("  steps   life  winters  people left  steps/s");
    let (mut clock, mut news, mut lived, mut deaths) = (Instant::now(), done, 0.0, 0.0);
    loop {
        let at = steps(&teachers);
        while let Some(save) = saves.next_if(|&save| at >= save) {
            let path = out.join(format!("m{save:04.1}.stock"));
            if !path.exists() {
                stock::save(&path, &[stock::one(&teachers[0].trainer.genome)])?;
                stock::save(&out.join(format!("s{save:04.1}.stock")), &[stock::one(&slow)])?;
                story.save(save)?;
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
            if until_done || !SAVES.contains(&end) {
                stock::save(
                    &out.join(format!("m{end:04.1}.stock")),
                    &[stock::one(&teachers[0].trainer.genome)],
                )?;
                stock::save(&out.join(format!("s{end:04.1}.stock")), &[stock::one(&slow)])?;
                story.save(end)?;
            }
            return page::run(out, true);
        }
        let smaller = if until_done {
            if at >= look {
                let fared: Vec<f64> =
                    teachers.iter_mut().flat_map(|t| std::mem::take(&mut t.fared)).collect();
                let fared = fared.iter().sum::<f64>() / fared.len().max(1) as f64;
                patience.tell(fared);
                look += LOOK;
                writeln!(fs::File::options().create(true).append(true).open(&looks)?, "{fared}")?;
                stock::save_numbers(&saved, &teachers[0].trainer.state())?;
            }
            patience.steps()
        } else {
            // Towards the end.
            1.0 - 0.8 * (at / end) as f32
        };
        if patience.over() {
            end = at;
            continue;
        }
        let rate = RECIPE.rate * knob("RATE", 1.0) * smaller;
        let left = if knob("FADE", 0.0) > 0.0 { smaller } else { 1.0 };
        teachers.iter_mut().for_each(|t| {
            let r = &mut t.trainer.recipe;
            (r.rate, r.entropy, r.never) = (rate, recipe.entropy * left, recipe.never * left);
        });
        let round = round(&mut teachers, ROUND, SLICE);
        (lived, deaths) = (lived + round.lived, deaths + round.deaths);
        // The mean of the brains of the last few million steps, where what chance did to one of them
        // evens out.
        let share = (round.lived / 1e6 / knob("CALM", 3.0) as f64).min(1.0) as f32;
        let now = &teachers[0].trainer.genome;
        let slow = Arc::make_mut(&mut slow);
        slow.iter_mut().zip(now.iter()).for_each(|(s, g)| *s += share * (g - *s));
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
