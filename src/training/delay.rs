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
}

impl Life {
    fn new(dice: &mut Rng) -> Self {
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
        let mut reward = NOISE * dice.normal();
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
    let mut life = Life::new(&mut dice);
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
        let (reward, last) = life.act(task, choice, &mut dice);
        match task {
            Task::Fork { .. } if at_fork => {
                (good, of) = (good + (life.chose == 2) as u8 as f64, of + 1.0)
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
            ticks: STEP,
            last,
            ..Moment::default()
        });
        if last {
            life = Life::new(&mut dice);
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
