//! train SEED OUT [blind | plain]
//! Trains an untrained brain by gradient on islands with families, and saves it into OUT along the way.
//! blind: praise and blame are dealt out at random. plain: no hint of what a tool, a home or a store is worth.
use std::path::Path;

use isosim_engine::brain::genome::{self, Mutation};
use isosim_engine::evolution::population::{Creature, Customs};
use isosim_engine::evolution::stock;
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;

/// Everything but the layer that learns within a life.
const MIND: u32 = 29;
/// Millions of steps after which the brain is saved. Training ends with the last.
const SAVES: [f64; 13] = [0.0, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 28.0, 36.0, 48.0];
const RATE: f32 = 1e-3;
const ISLANDS: usize = 64;
/// With fewer than this many on an island, newcomers arrive: otherwise untrained peoples would be gone at once.
const LEAST: usize = 8;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let asked = |what: &str| args.get(2).is_some_and(|v| v == what);
    let seed: u64 = args[0].parse().unwrap();
    let out = Path::new(&args[1]);
    std::fs::create_dir_all(out).unwrap();

    // An untrained brain holds no strong views, so that it tries everything.
    let mut brain = genome::random(&mut Rng::from_seed(seed));
    brain[genome::ACT..genome::STORE].iter_mut().for_each(|v| *v *= 0.1);
    let parts = ((1 << PARTS.len()) - 1) & !if asked("plain") { HINTS } else { 0 };
    let set = Settings { w: 32, h: 32, shape: 0, founders: LEAST, parts };
    let customs = Customs {
        mind: MIND,
        mutation: Mutation::default(),
        least: LEAST,
        head_start: true,
        ..Customs::default()
    };
    let recipe = Recipe { islands: ISLANDS, blind: asked("blind"), ..RECIPE };
    let mut trainer = Trainer::new(set, seed, brain, customs, recipe);
    let (clock, mut saves, end) = (std::time::Instant::now(), SAVES.iter().peekable(), SAVES[SAVES.len() - 1]);
    loop {
        let steps = trainer.steps as f64 / 1e6;
        while let Some(at) = saves.next_if(|at| steps >= **at) {
            let one = Creature { brain: trainer.genome.clone(), body: None, generation: 0, success: 0.0 };
            stock::save(&out.join(format!("m{at:04.1}.stock")), &[one]).unwrap();
        }
        if steps >= end {
            break;
        }
        // Smaller steps towards the end.
        trainer.recipe.rate = RATE * (1.0 - 0.8 * (steps / end) as f32);
        let p = trainer.update();
        if (trainer.steps as f64 / 1e6).floor() > steps.floor() {
            let acts: Vec<String> = p.acts.iter().map(|a| format!("{:.1}", 100.0 * a)).collect();
            println!(
                "{:3.0}M people {:4.1} life {:5.0} foresight {:.2} entropy {:.2} acts {} {:.0}s",
                steps.floor() + 1.0, p.people, p.life, p.foresight, p.entropy, acts[9..].join(" "), clock.elapsed().as_secs_f64()
            );
        }
    }
}
