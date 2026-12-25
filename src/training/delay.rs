//! Small worlds with a known right answer, to see how late a payoff can come and still be learned.
//! They use the same brain, critic and learning as the island; only the world is replaced.

use rayon::prelude::*;

use super::batch::{weigh, Moment, Scene};
use super::critic;
use super::ppo::{Recipe, Trainer};
use super::truth::{Truth, TRUTH};
use crate::agent::senses::Senses;
use crate::brain::genome::Genome;
use crate::brain::{Brain, WHOLE};
use crate::constants::*;
use crate::rng::Rng;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Trial only: ticks lived into winter, lives, and what was held as it came.
pub static TICKS: AtomicU64 = AtomicU64::new(0);
pub static LIVES: AtomicU64 = AtomicU64::new(0);
pub static HOLDS: AtomicU64 = AtomicU64::new(0);

/// Ticks that a decision takes here, about as many as on the island.
pub const STEP: i32 = 4;
/// Spread of the rewards that have nothing to do with the choice, for each decision.
pub const NOISE: f64 = 0.075;
/// What a choice brings at once, and what the better one brings later.
const NOW: f64 = 0.1;
const LATER: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    /// Once in a life: a little now, or three times as much after so many ticks. Whether the body
    /// feels that something is on its way.
    Fork { delay: i32, seen: bool },
    /// Eat from a herd, or let it grow. It gains a head for every two about once in so many ticks.
    Herd { growth: i32 },
    /// Autumn with plenty, then a winter with nothing that is longer than a full body lasts. An
    /// armful held back brings one through. `midway` lives in a hundred begin as winter comes, with
    /// or without an armful, by lot.
    /// For `decisive` lives in a hundred it is the armful that decides; half of the others would live
    /// anyway, and half die whatever they do. Holding costs `burden` in a hundred more food. There
    /// is food here `plenty` times in a hundred, and one choice picks `handful` in a hundred of an
    /// armful.
    /// Food stays for `spell` choices on average, and with `carry` one choice to pick goes on until
    /// the hands are full or the food is gone.
    Winter {
        midway: i32,
        decisive: i32,
        burden: i32,
        plenty: i32,
        handful: i32,
        spell: i32,
        carry: bool,
    },
}

/// Ticks of winter, ticks that a full body lasts, what an armful feeds of a body, and a meal.
const WINTER: i32 = 400;
const LASTS: f64 = 350.0;
const ARMFUL: f64 = 0.5;
const BITE: f64 = 0.15;
const PICK: usize = TAKE as usize - 8 + WAYS;

fn nourished(full: f64) -> f64 {
    full * (2.0 - full)
}

/// Most animals in a herd, how long a herder lives, and what an animal feeds.
const HEAD: usize = 8;
const HERDER: i32 = 2000;
const MEAL: f64 = 0.1;

#[derive(Clone, Default)]
struct Life {
    age: i32,
    /// When the fork comes, and what was chosen: 0 nothing yet, 1 now, 2 later.
    fork: i32,
    chose: u8,
    /// Which place holds the better choice, and which one the small everyday reward.
    side: usize,
    herd: usize,
    /// Ticks until winter comes, how full the body is, what the hands hold, and whether there is food
    /// here.
    autumn: i32,
    full: f64,
    held: f64,
    here: bool,
    /// How much this winter takes out of this body next to others. Nobody feels it beforehand.
    need: f64,
}

impl Life {
    fn new(task: Task, dice: &mut Rng) -> Self {
        if let Task::Winter { midway, decisive, .. } = task {
            let late = dice.unit() * 100.0 < midway as f64;
            let autumn = if late { 0 } else { 200 + dice.below(200) as i32 };
            let held = if late && dice.unit() < 0.5 { ARMFUL } else { 0.0 };
            let full = if late { 0.8 + 0.2 * dice.unit() } else { 0.4 + 0.5 * dice.unit() };
            let lot = dice.unit() * 100.0;
            let rest = (100.0 - decisive as f64) / 2.0;
            let need = if lot < rest {
                0.5
            } else if lot < 2.0 * rest {
                2.0
            } else {
                1.0
            };
            return Life { autumn, held, full, here: !late, need, ..Life::default() };
        }
        Life {
            fork: STEP * (5 + dice.below(20) as i32),
            herd: 2,
            side: dice.below(2),
            ..Life::default()
        }
    }

    fn sense(&self, task: Task, s: &mut Senses) -> [bool; CHOICES] {
        *s = Senses::default();
        s.me[S_ONE] = 1.0;
        s.goals = [0; PLACES];
        let mut can = [false; CHOICES];
        match task {
            Task::Fork { seen, .. } => {
                let (one, two) = (1 + self.side, 2 - self.side);
                (can[1], can[2]) = (true, true);
                if self.age == self.fork {
                    s.places[one][P_PLANT + 1] = 1.0;
                    s.places[two][P_PLANT] = 1.0;
                } else {
                    s.places[one][P_WATER] = 1.0;
                }
                s.me[S_HOLDS] = (seen && self.chose == 2) as u8 as f32;
            }
            Task::Winter { .. } => {
                can[0] = true;
                can[1 + WAYS..PLAIN].fill(true);
                can[EAT as usize - 8 + WAYS] = self.here || self.held > 0.0;
                can[TAKE as usize - 8 + WAYS] = self.here && self.held < ARMFUL;
                s.goals = [-1; PLACES];
                s.places[0][P_PLANT] = self.here as u8 as f32;
                s.me[S_ENERGY] = self.full as f32;
                s.me[S_HOLDS] = (self.held / ARMFUL) as f32;
                s.me[S_SEASON] = ((self.autumn - self.age) as f32 / 300.0).clamp(-1.0, 1.0);
            }
            Task::Herd { .. } => {
                can[0] = true;
                can[1] = self.herd > 0;
                s.places[1][P_ANIMAL] = self.herd as f32 / HEAD as f32;
                s.me[S_AGE] = self.age as f32 / HERDER as f32;
            }
        }
        can
    }

    /// How things really stand, for a critic that is told.
    fn truth(&self, task: Task, told: bool) -> Truth {
        let mut t = [0.0; TRUTH];
        if let (Task::Fork { delay, .. }, true) = (task, told) {
            t[0] = (self.chose == 2) as u8 as f32;
            t[1] = t[0] * (self.age - self.fork) as f32 / delay as f32;
        }
        t
    }

    /// What the choice brings, and whether life ends with it.
    fn act(&mut self, task: Task, choice: usize, dice: &mut Rng) -> (f64, bool) {
        // Meals and hunger are part of a winter, so less is left to pure chance there.
        let chance = if matches!(task, Task::Winter { .. }) { 0.4 * NOISE } else { NOISE };
        let mut reward = chance * dice.normal();
        match task {
            Task::Fork { delay, .. } => {
                let better = choice == 1 + self.side;
                if self.age == self.fork {
                    self.chose = 1 + better as u8;
                    reward += if better { 0.0 } else { NOW };
                } else if better {
                    reward += 0.02;
                }
                if self.age == self.fork + delay && self.chose == 2 {
                    reward += LATER;
                }
                self.side = dice.below(2);
                self.age += STEP;
                (reward, self.age > self.fork + delay + 100)
            }
            Task::Winter { burden, plenty, handful, spell, .. } => {
                let before = nourished(self.full);
                let winter = if self.age >= self.autumn { self.need } else { 1.0 };
                let load = 1.0 + burden as f64 / 100.0 * self.held / ARMFUL;
                self.full -= STEP as f64 / LASTS * winter * load;
                if choice == EAT as usize - 8 + WAYS {
                    let bite = if self.here { BITE } else { self.held.min(BITE) };
                    self.held -= if self.here { 0.0 } else { bite };
                    self.full = (self.full + bite).min(1.0);
                } else if choice == TAKE as usize - 8 + WAYS {
                    self.held = (self.held + ARMFUL * handful as f64 / 100.0).min(ARMFUL);
                }
                self.age += STEP;
                let (often, leave) = (plenty as f64 / 100.0, 1.0 / spell as f64);
                let next = if self.here { 1.0 - leave * (1.0 - often) } else { leave * often };
                self.here = self.age < self.autumn && dice.unit() < next;
                if self.full <= 0.0 {
                    return (reward - 1.0 - before, true);
                }
                (reward + nourished(self.full) - before, self.age >= self.autumn + WINTER)
            }
            Task::Herd { growth } => {
                if choice == 1 {
                    self.herd -= 1;
                    reward += MEAL;
                }
                if self.herd >= 2 && dice.unit() < STEP as f64 / growth as f64 {
                    self.herd = (self.herd + self.herd / 2).min(HEAD);
                }
                self.age += STEP;
                (reward, self.age >= HERDER)
            }
        }
    }
}

/// The most that a herder can expect to eat in a life, worked out backwards from its end, and what
/// one gets who eats whenever there is something.
pub fn best_herder(growth: i32) -> (f64, f64) {
    let p = STEP as f64 / growth as f64;
    let mut after = [0.0; HEAD + 1];
    for _ in 0..HERDER / STEP {
        let grown = |n: usize| {
            let more = if n >= 2 { after[(n + n / 2).min(HEAD)] } else { after[n] };
            p * more + (1.0 - p) * after[n]
        };
        after =
            std::array::from_fn(|n| grown(n).max(if n > 0 { MEAL + grown(n - 1) } else { 0.0 }));
    }
    (after[2], 2.0 * MEAL)
}

/// One batch of lives. Returns the decisions, ready to learn from, and how well the task was done:
/// the share of right choices, or what was eaten in a life.
pub fn live(
    t: &Trainer,
    task: Task,
    people: usize,
    decisions: usize,
    seed: u64,
) -> (Vec<Vec<Moment>>, f64) {
    let (genome, critic, recipe) = (&t.genome, &t.critic, &t.recipe);
    let one = |k: usize| person(genome, critic, task, decisions, recipe, seed ^ (k as u64) << 32);
    let all: Vec<_> = (0..people).into_par_iter().map(one).collect();
    let (good, of) = all.iter().fold((0.0, 0.0), |s, r| (s.0 + r.1, s.1 + r.2));
    (all.into_iter().map(|r| r.0).collect(), good / f64::max(of, 1.0))
}

fn person(
    genome: &Genome,
    critic: &[f32],
    task: Task,
    decisions: usize,
    recipe: &Recipe,
    seed: u64,
) -> (Vec<Moment>, f64, f64) {
    let mut dice = Rng::from_seed(seed);
    let mut brain = Brain::new(genome.clone());
    let mut life = Life::new(task, &mut dice);
    let (mut row, mut good, mut of) = (Vec::with_capacity(decisions), 0.0, 0.0);
    for _ in 0..decisions {
        let can = life.sense(task, &mut brain.senses);
        let choice = brain.decide(&can, WHOLE, &mut dice) as usize;
        let view =
            critic::view(&brain.senses, &brain.choice.memory, &life.truth(task, recipe.truth));
        let scene =
            Scene { told: brain.told.clone(), choice: brain.choice.clone(), view: view.clone() };
        let value = critic::value(critic, &view);
        let at_fork = life.age == life.fork;
        let began = life.age;
        let (mut reward, mut last) = life.act(task, choice, &mut dice);
        if let Task::Winter { carry: true, .. } = task {
            let mut weight = 1.0;
            while !last && choice == PICK && life.here && life.held < ARMFUL {
                weight *= (recipe.credit.views[0].gamma as f64).powi(STEP);
                let (more, over) = life.act(task, choice, &mut dice);
                (reward, last) = (reward + weight * more, over);
            }
        }
        match task {
            Task::Winter { .. } if life.autumn > 0 && !last && began < life.autumn && life.age >= life.autumn => {
                HOLDS.fetch_add((life.held / ARMFUL * 100.0) as u64, Relaxed);
            }
            Task::Fork { .. } if at_fork => {
                (good, of) = (good + (life.chose == 2) as u8 as f64, of + 1.0)
            }
            Task::Winter { .. } if last && life.autumn > 0 => {
                (good, of) = (good + (life.full > 0.0) as u8 as f64, of + 1.0);
                TICKS.fetch_add((life.age - life.autumn).max(0) as u64, Relaxed);
                LIVES.fetch_add(1, Relaxed);
            }
            Task::Herd { .. } => {
                (good, of) = (good + (choice == 1) as u8 as f64 * MEAL, of + last as u8 as f64)
            }
            _ => {}
        }
        row.push(Moment {
            scene: Some(Box::new(scene)),
            value,
            rewards: [reward as f32; critic::VIEWS],
            ticks: life.age - began,
            last,
            ..Moment::default()
        });
        if last {
            life = Life::new(task, &mut dice);
            brain = Brain::new(genome.clone());
        }
    }
    life.sense(task, &mut brain.senses);
    let after = critic::value(
        critic,
        &critic::view(&brain.senses, &brain.memory, &life.truth(task, recipe.truth)),
    );
    weigh(&mut row, after, &recipe.credit);
    (row, good, of)
}

/// What two plain rules get out of a winter: eat whenever a whole meal fits in, and with `holds`
/// first fill the hands in autumn, and leave what they hold alone until winter. Says how many of a
/// hundred live, and what a life brings in all, seen from its beginning with this discount.
pub fn winter_by_rule(task: Task, holds: bool, gamma: f64) -> (f64, f64, f64) {
    let mut dice = Rng::from_seed(3);
    let (mut through, mut worth, lives) = (0, 0.0, 20_000);
    let (mut had, mut came) = (0.0, 0.0);
    for _ in 0..lives {
        let (mut life, mut weight) = (Life::new(task, &mut dice), 1.0);
        loop {
            let (eat, take) = (EAT as usize - 8 + WAYS, TAKE as usize - 8 + WAYS);
            let hungry = life.full < 1.0 - BITE;
            let winter = life.age >= life.autumn;
            let choice = if hungry && (life.here || life.held > 0.0 && (winter || !holds)) {
                eat
            } else if holds && life.here && life.held < ARMFUL {
                take
            } else {
                0
            };
            let before = life.age < life.autumn;
            let (reward, last) = life.act(task, choice, &mut dice);
            if before && life.age >= life.autumn {
                (had, came) = (had + life.held / ARMFUL, came + 1.0);
            }
            worth += weight * reward;
            weight *= gamma.powi(STEP);
            if last {
                break;
            }
        }
        through += (life.full > 0.0) as usize;
    }
    (100.0 * through as f64 / lives as f64, worth / lives as f64, had / came)
}
