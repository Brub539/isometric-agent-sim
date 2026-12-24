//! Small tasks with a known best answer, for a learner on its own: no island, no evolution, no training before.
//! If a brain cannot solve these, nothing it fails to do on an island says anything about the island.

use rayon::prelude::*;

use super::genome::Genome;
use super::mind::{Mind, FORECAST};
use crate::agent::senses::Senses;
use crate::rng::Rng;
use crate::settings::*;

/// What a task shows, allows and pays.
#[derive(Clone, Copy, PartialEq)]
pub enum Task {
    /// One of four plants pays when eaten, the others cost as much; it can always be left alone.
    Plants,
    /// A plant is shown, then nothing for so many ticks, then a choice between two acts. The plant said which one pays.
    Cue(usize),
}

/// One life with one task. Returns what it earned in each stretch, as a share of the most it could have earned.
fn attempt(genome: &Genome, task: Task, parts: u32, stretches: usize, each: usize, seed: u64) -> Vec<f32> {
    let mut dice = Rng::from_seed(seed);
    let mut mind = Mind::grow(genome, parts);
    let good = dice.below(4);
    let (mut reward, mut shown, mut trial) = (0.0f32, 0, 0);
    let mut out = vec![];
    for _ in 0..stretches {
        let (mut won, mut most) = (0.0, 0.0);
        for _ in 0..each {
            let mut s = Senses::default();
            s.places[0][P_OPEN] = 1.0;
            (s.me[S_ENERGY], s.me[S_WATER], s.me[SELF - 1]) = (0.5, 0.8, 1.0);
            let mut possible = [false; N_ACTIONS];
            possible[0] = true;
            let paid = |right: bool| if right { 1.0 } else { -1.0 };
            let earns: Box<dyn Fn(u8) -> f32> = match task {
                Task::Plants => {
                    shown = dice.below(4);
                    s.places[0][P_PLANT + shown] = 1.0;
                    possible[EAT as usize] = true;
                    most += (shown == good) as u8 as f32;
                    Box::new(move |a| if a == EAT { paid(shown == good) } else { 0.0 })
                }
                Task::Cue(wait) => {
                    let at = trial % (wait + 2);
                    trial += 1;
                    if at == 0 {
                        shown = dice.below(2);
                        s.places[0][P_PLANT + shown] = 1.0;
                    }
                    if at == wait + 1 {
                        s.me[S_LIGHT] = 1.0;
                        (possible[0], possible[EAT as usize], possible[DRINK_UP as usize]) = (false, true, true);
                        most += 1.0;
                        Box::new(move |a| paid((a == EAT) == (shown == good % 2)))
                    } else {
                        Box::new(|_| 0.0)
                    }
                }
            };
            let act = mind.respond(s, reward, &[0.0; FORECAST], &possible, parts, &mut dice);
            reward = earns(act);
            won += reward;
        }
        out.push(won / most);
    }
    out
}

/// The average over many brains of what `attempt` returns.
pub fn run(brains: &[Genome], task: Task, parts: u32, stretches: usize, each: usize, seed: u64) -> Vec<f32> {
    let all: Vec<Vec<f32>> = brains.par_iter().enumerate().map(|(k, g)| attempt(g, task, parts, stretches, each, seed + 7919 * k as u64)).collect();
    (0..stretches).map(|j| all.iter().map(|v| v[j]).sum::<f32>() / all.len() as f32).collect()
}
