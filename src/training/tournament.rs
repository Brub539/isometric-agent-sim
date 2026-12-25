//! A tournament of brains (population based training, Jaderberg et al. 2017). Several brains learn
//! side by side, each in its own way: how large its steps are, how much it tries out, in which stages
//! of life its islands begin. Every so often all are judged on the same islands, which nobody has
//! seen before. The weakest then go on from what the strongest have learned, with a way of learning
//! that differs a little from theirs.
//!
//! What people live for is the same for all of them, or the winners would be those with the easiest
//! wishes. Nothing in here knows what a brain looks like inside.

use rayon::prelude::*;

use super::island::{Stage, ROOM_FOR_ONE};
use super::ppo::{Recipe, Trainer};
use super::school::{round, Teacher};
use crate::brain::genome::Genome;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::rng::Rng;
use crate::settings::*;

#[derive(Clone, Copy)]
pub struct Rules {
    pub brains: usize,
    /// Steps of each brain between two judgings, and in all.
    pub steps: f64,
    pub end: f64,
    /// Islands of a judging, and years that it lasts, in the first half and in the second. What pays
    /// late only counts where people live long enough for it.
    pub islands: [usize; 2],
    pub years: [i32; 2],
    /// How many of the weakest go on from as many of the strongest. At 0 all learn by themselves.
    pub give_way: usize,
    /// They only do if they are behind by so many standard errors, or it would be luck.
    pub clearly: f64,
    /// Decisions after which a brain learns, and islands that it lives on at a time.
    pub enough: usize,
    pub grounds: usize,
}

pub const RULES: Rules = Rules {
    brains: 8,
    steps: 4e6,
    end: 24e6,
    islands: [32, 24],
    years: [2, 5],
    give_way: 2,
    clearly: 1.5,
    enough: 12_000,
    grounds: 6,
};

/// Tiles across the islands of a judging.
const SIZE: usize = 64;
/// By how much a way of learning differs from the one it comes from, and how far apart they begin.
const NUDGE: f64 = 1.25;
const APART: f64 = 2.0;
/// Odds that one stage in four changes, and that a stage is a landing when it is drawn.
const OTHER_STAGE: f64 = 0.25;
const LANDINGS: f64 = 0.7;
/// How much smaller the steps are at the end.
const SMALLER: f64 = 0.8;

/// One brain between two judgings: a row of the family tree.
#[derive(Clone, Debug)]
pub struct Branch {
    pub judging: usize,
    pub brain: usize,
    /// Which brain it went on from at the end of the last stretch. Usually itself.
    pub from: usize,
    pub recipe: (f32, f32, f32, [Stage; 4]),
    /// What the judging said, with its standard error.
    pub lived: f64,
    pub error: f64,
}

struct Player {
    teacher: Teacher,
    /// Its way of learning, with the size of the steps that it began with.
    recipe: Recipe,
    /// What the last judgings said, for it or for the brain that it goes on from.
    told: Vec<(f64, f64)>,
    from: usize,
}

pub struct Tournament {
    pub rules: Rules,
    players: Vec<Player>,
    dice: Rng,
    judgings: usize,
    pub tree: Vec<Branch>,
}

impl Tournament {
    pub fn new(seed: u64, recipe: Recipe, parts: u32, mind: u32, rules: Rules) -> Self {
        let mut dice = Rng::from_seed(seed ^ 0x7031);
        let begin = |k: usize| {
            let recipe = if rules.brains > 1 { drawn(recipe, &mut dice) } else { recipe };
            let trainer = Trainer::untrained(seed * 1000 + k as u64, recipe, parts, mind);
            Player {
                teacher: Teacher::new(trainer, rules.grounds, 0.0),
                recipe,
                told: vec![],
                from: k,
            }
        };
        let players = (0..rules.brains).map(begin).collect();
        Tournament { rules, players, dice, judgings: 0, tree: vec![] }
    }

    /// All learn until the next judging.
    pub fn learn(&mut self) {
        self.judgings += 1;
        let rules = self.rules;
        let until = self.until();
        self.players.par_iter_mut().with_max_len(1).for_each(|p| {
            while (p.teacher.trainer.steps as f64) < until {
                let done = p.teacher.trainer.steps as f64 / rules.end;
                p.teacher.trainer.recipe.rate = p.recipe.rate * (1.0 - SMALLER * done) as f32;
                round(std::slice::from_mut(&mut p.teacher), rules.enough, 25);
            }
        });
    }

    fn until(&self) -> f64 {
        (self.rules.steps * self.judgings as f64).min(self.rules.end)
    }

    /// All are judged, and the weakest give way. Says whether that was the last time.
    pub fn examine(&mut self) -> bool {
        let (rules, until) = (self.rules, self.until());
        let genomes: Vec<Genome> =
            self.players.iter().map(|p| p.teacher.trainer.genome.clone()).collect();
        let parts = self.players[0].teacher.trainer.parts;
        let mind = self.players[0].teacher.trainer.mind;
        let seed = (self.dice.unit() * 1e9) as u64 + 1_000_000_000;
        let late = (2.0 * until > rules.end) as usize;
        let long = (rules.islands[late], rules.years[late]);
        let said = judge(&genomes, seed, long, (parts, mind));
        for (k, (p, said)) in self.players.iter_mut().zip(&said).enumerate() {
            p.told.push(*said);
            let r = &p.recipe;
            self.tree.push(Branch {
                judging: self.judgings,
                brain: k,
                from: p.from,
                recipe: (r.rate, r.entropy, r.clip, r.stages),
                lived: said.0,
                error: said.1,
            });
            p.from = k;
        }
        let over = until >= rules.end;
        if !over {
            self.give_way();
        }
        over
    }

    fn give_way(&mut self) {
        let order = self.order();
        let n = order.len();
        for k in 0..self.rules.give_way {
            let (strong, weak) = (order[k], order[n - 1 - k]);
            let (a, b) = (self.players[strong].standing(), self.players[weak].standing());
            if strong == weak || a.0 - b.0 < self.rules.clearly * a.1.hypot(b.1) {
                continue;
            }
            let state = self.players[strong].teacher.trainer.state();
            let recipe = nudged(self.players[strong].recipe, &mut self.dice);
            let told = self.players[strong].told.clone();
            let p = &mut self.players[weak];
            p.teacher.follow(&state, recipe);
            (p.recipe, p.told, p.from) = (recipe, told, strong);
        }
    }

    /// The brains from the strongest to the weakest.
    pub fn order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.players.len()).collect();
        order.sort_by(|&a, &b| {
            self.players[b].standing().0.total_cmp(&self.players[a].standing().0)
        });
        order
    }

    pub fn genome(&self, k: usize) -> &Genome {
        &self.players[k].teacher.trainer.genome
    }
}

impl Player {
    /// The mean of the last two judgings, since one alone is half luck, and its standard error.
    fn standing(&self) -> (f64, f64) {
        let last = &self.told[self.told.len().saturating_sub(2)..];
        let n = last.len() as f64;
        let error = last.iter().map(|t| t.1 * t.1).sum::<f64>().sqrt();
        (last.iter().map(|t| t.0).sum::<f64>() / n, error / n)
    }
}

/// A way of learning to begin with.
fn drawn(recipe: Recipe, dice: &mut Rng) -> Recipe {
    let mut some = || APART.powf(2.0 * dice.unit() - 1.0) as f32;
    let (rate, entropy, clip) = (some(), some(), some());
    let mut stages = [Stage::Landing; 4];
    for stage in &mut stages[1..] {
        *stage = any_stage(dice);
    }
    Recipe {
        rate: recipe.rate * rate,
        entropy: recipe.entropy * entropy,
        clip: recipe.clip * clip.sqrt(),
        stages,
        ..recipe
    }
}

fn nudged(recipe: Recipe, dice: &mut Rng) -> Recipe {
    let mut some = || (if dice.unit() < 0.5 { NUDGE } else { 1.0 / NUDGE }) as f32;
    let (rate, entropy, clip) = (some(), some(), some());
    let mut stages = recipe.stages;
    if dice.unit() < OTHER_STAGE {
        // The first stays a landing, since that is where everyone is judged.
        stages[1 + dice.below(3)] = any_stage(dice);
    }
    Recipe {
        rate: recipe.rate * rate,
        entropy: recipe.entropy * entropy,
        clip: recipe.clip * clip.sqrt(),
        stages,
        ..recipe
    }
}

fn any_stage(dice: &mut Rng) -> Stage {
    if dice.unit() < LANDINGS {
        Stage::Landing
    } else {
        Stage::ALL[1 + dice.below(Stage::ALL.len() - 1)]
    }
}

/// People over so many years with full winters, as a share of those who landed, for each brain: the
/// mean over the islands, the same for all, and its standard error.
pub fn judge(
    brains: &[Genome],
    seed: u64,
    (islands, years): (usize, i32),
    (parts, mind): (u32, u32),
) -> Vec<(f64, f64)> {
    let set = Settings { w: SIZE, h: SIZE, founders: SIZE * SIZE / ROOM_FOR_ONE, parts };
    let live = |job: usize| {
        let stock = vec![stock::one(&brains[job / islands])];
        let customs = Customs { mind, frozen: true, ..Customs::default() };
        let mut p = Population::new(set, seed + (job % islands) as u64, stock, customs);
        p.world.swing = 1.0;
        let (landed, mut lived) = (p.world.alive() as f64, 0.0);
        while p.world.tick < years * YEAR && p.world.alive() > 0 {
            p.tick();
            lived += p.world.alive() as f64;
        }
        lived / landed / (years * YEAR) as f64
    };
    let all: Vec<f64> =
        (0..brains.len() * islands).into_par_iter().with_max_len(1).map(live).collect();
    let tell = |one: &[f64]| {
        let n = one.len() as f64;
        let mean = one.iter().sum::<f64>() / n;
        let spread = one.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
        (mean, (spread / n).sqrt())
    };
    all.chunks(islands).map(tell).collect()
}
