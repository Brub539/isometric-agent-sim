//! train SEED OUT [blind]
//! From an untrained brain, first among grown-ups only, then in families. Saves the brain into OUT along the way.
use std::path::Path;

use isosim_engine::brain::genome::{self, Mutation};
use isosim_engine::evolution::population::{Creature, Customs};
use isosim_engine::evolution::stock;
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;

const ALL: u32 = (1 << PARTS.len()) - 1;
/// Everything but the layer that learns within a life.
const MIND: u32 = 29;
/// Millions of steps after which the brain is saved.
const SAVES: [f64; 13] = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 12.0, 16.0, 20.0, 28.0, 36.0, 48.0, 60.0];
/// Millions of steps among grown-ups.
const GROWN: f64 = 16.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args[0].parse().unwrap();
    let out = Path::new(&args[1]);
    std::fs::create_dir_all(out).unwrap();
    let mut brain = genome::random(&mut Rng::from_seed(seed));
    open_minded(&mut brain, 0.1);
    let customs = |least| Customs {
        mind: MIND,
        mutation: Mutation { odds: 0.0, size: 0.0 },
        frozen: true,
        least,
        rivals: 1,
        pairs: 0.0,
        head_start: true,
    };
    let recipe = Recipe { islands: 64, gamma: 0.998, entropy: 0.01, blind: args.len() > 2, ..RECIPE };
    let set = |founders, parts| Settings { w: 32, h: 32, shape: 0, founders, parts, lottery: true };
    let (clock, mut done, mut saved) = (std::time::Instant::now(), 0.0, 0);
    for (until, set, rate) in [(GROWN, set(8, ALL & !BIRTHS), 1e-3), (60.0, set(6, ALL), 5e-4)] {
        let customs = customs(if set.has(BIRTHS) { set.founders } else { 0 });
        let mut trainer = Trainer::new(set, seed, brain.clone(), customs, Recipe { rate, ..recipe });
        loop {
            let steps = done + trainer.steps as f64 / 1e6;
            if saved < SAVES.len() && steps >= SAVES[saved] {
                let one = Creature { brain: trainer.genome.clone(), body: None, generation: 0, success: 0.0 };
                stock::save(&out.join(format!("m{:04.1}.stock", SAVES[saved])), &[one]).unwrap();
                saved += 1;
            }
            if steps >= until {
                break;
            }
            let p = trainer.update();
            if trainer.steps / 1_000_000 != (trainer.steps - (p.people * 64.0 * 64.0) as u64) / 1_000_000 {
                let acts: Vec<String> = p.acts[9..].iter().map(|a| format!("{:.1}", 100.0 * a)).collect();
                println!("{steps:5.1}M people {:4.1} life {:5.0} foresight {:.2} entropy {:.2} acts {} {:.0}s", p.people, p.life, p.foresight, p.entropy, acts.join(" "), clock.elapsed().as_secs_f64());
            }
        }
        done += trainer.steps as f64 / 1e6;
        brain = trainer.genome;
        // What was no use among grown-ups may be in a family, so every option opens a little again.
        open_minded(&mut brain, 0.5);
    }
}

/// Weakens all preferences.
fn open_minded(brain: &mut genome::Genome, share: f32) {
    brain[genome::ACT..genome::STORE].iter_mut().for_each(|v| *v *= share);
}
