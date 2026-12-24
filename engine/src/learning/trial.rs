//! Whole populations of hand-written minds, many islands at once, and what became of them.

use rayon::prelude::*;

use crate::settings::*;
use crate::simulation::World;

/// Which mind a team has: the kind of controller and the hidden facts it is told.
pub type Mind = (u8, u32);

/// One life that ended: island, team, ticks lived under observation, cause of death.
pub type Life = (u32, u8, i32, u8);

pub struct Outcome {
    pub lives: Vec<Life>,
    /// Living foragers by [island][report][team].
    pub alive: Vec<Vec<Vec<u32>>>,
    /// Ticks lived in all, by [island][team], including those still alive at the end.
    pub lived: Vec<Vec<u64>>,
    pub children: Vec<u32>,
    pub generation: Vec<i32>,
}

pub fn run(set: Settings, seeds: &[u64], minds: &[Mind], founders: &[u8], ticks: usize, every: usize) -> Outcome {
    let islands: Vec<_> = seeds
        .par_iter()
        .enumerate()
        .map(|(k, &seed)| {
            let mut w = World::new(set, seed, founders);
            let n = set.slots;
            let (mut lives, mut alive, mut lived) = (vec![], vec![], vec![0u64; minds.len()]);
            let mut actions = vec![0u8; n];
            let mut since = vec![0i32; n];
            let (mut children, mut generation) = (0, 0);
            for t in 0..ticks {
                for i in 0..n {
                    if w.agents.energy[i] > 0.0 {
                        let (kind, told) = minds[w.agents.team[i] as usize];
                        actions[i] = w.decide(i, kind, told);
                        since[i] += 1;
                        lived[w.agents.team[i] as usize] += 1;
                    }
                }
                w.step(&actions);
                for i in 0..n {
                    if w.agents.died[i] != LIVING {
                        lives.push((k as u32, w.agents.team[i], since[i], w.agents.died[i]));
                        since[i] = 0;
                    }
                    if w.agents.born[i] != 0 {
                        since[i] = 0;
                        children += 1;
                        generation = generation.max(w.agents.generation[i]);
                    }
                }
                if (t + 1) % every == 0 {
                    let mut count = vec![0u32; minds.len()];
                    (0..n).filter(|&i| w.agents.energy[i] > 0.0).for_each(|i| count[w.agents.team[i] as usize] += 1);
                    alive.push(count);
                }
            }
            (lives, alive, lived, children, generation)
        })
        .collect();
    let mut out = Outcome { lives: vec![], alive: vec![], lived: vec![], children: vec![], generation: vec![] };
    for (lives, alive, lived, children, generation) in islands {
        out.lives.extend(lives);
        out.alive.push(alive);
        out.lived.push(lived);
        out.children.push(children);
        out.generation.push(generation);
    }
    out
}
