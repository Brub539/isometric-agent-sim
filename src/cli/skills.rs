//! What each skill is worth to foragers that follow written rules: how many can live where all have
//! it and where nobody has, and whether it spreads where some have it.

use isosim_engine::planner::*;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

use super::{error, mean, Done, ALL};

const EVERY: u32 = (1 << SKILLS.len()) - 1;
const ISLANDS: u64 = 24;
const DAYS: usize = 12;
/// Shares of the families that begin with a skill: rare, even and common.
const SHARES: [f64; 3] = [0.08, 0.5, 0.92];

struct Island {
    world: World,
    planner: Planner,
    acts: Vec<u8>,
}

impl Island {
    fn new(seed: u64, skills: [u32; 2], share: f64) -> Self {
        let set = Settings { w: 64, h: 64, shape: 0, founders: 160, parts: ALL };
        Island {
            world: World::new(set, 300 + seed),
            planner: Planner::new(seed, skills, share),
            acts: vec![],
        }
    }

    fn live(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.planner.decide(&self.world, &mut self.acts);
            self.world.step(&self.acts);
        }
    }

    /// The odds that someone alive is of the first kind, as a logarithm.
    fn odds(&self) -> f64 {
        let a = &self.world.agents;
        let living = (0..a.len()).filter(|&i| a.energy[i] > 0.0);
        let first = living.filter(|&i| self.planner.first(a.line[i])).count() as f64;
        ((first + 0.5) / (self.world.alive() as f64 - first + 0.5)).ln()
    }
}

/// Mean number alive after the first year.
fn people(seed: u64, skills: u32) -> f64 {
    let mut island = Island::new(seed, [skills; 2], 1.0);
    island.live(YEAR as usize);
    let days = DAYS - (YEAR / DAY) as usize;
    let count = |_| {
        island.live(DAY as usize);
        island.world.alive() as f64
    };
    (0..days).map(count).sum::<f64>() / days as f64
}

/// Growth of the odds of having a skill, % a day.
fn spread(seed: u64, skill: u32, share: f64) -> f64 {
    let mut island = Island::new(seed, [EVERY, EVERY & !skill], share);
    let before = island.odds();
    island.live(DAYS * DAY as usize);
    100.0 * (island.odds() - before) / DAYS as f64
}

pub fn run() -> Done {
    let each = |f: &(dyn Fn(u64) -> f64 + Sync)| -> Vec<f64> {
        (0..ISLANDS).into_par_iter().map(f).collect()
    };
    let show = |v: &[f64]| format!("{:+6.1} ({:4.1})", mean(v), error(v));
    let all = each(&|s| people(s, EVERY));
    println!(
        "people with every skill {:.0} ({:.0}), with none {:.0}",
        mean(&all),
        error(&all),
        mean(&each(&|s| people(s, 0)))
    );
    println!(
        "{:10} {:>15}   spread, % a day: {:>5} {:>13} {:>13}",
        "", "people without", "rare", "even", "common"
    );
    for (k, name) in SKILLS.iter().enumerate() {
        let without = each(&|s| people(s, EVERY & !(1 << k)));
        let spreads = SHARES.map(|share| show(&each(&|s| spread(s, 1 << k, share))));
        println!(
            "{name:10} {:8.0} ({:4.0})   {}",
            mean(&without),
            error(&without),
            spreads.join(" ")
        );
    }
    Ok(())
}
