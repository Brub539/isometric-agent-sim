//! Scoring. Every agent is judged on its first life only.
//!
//! The dead are replaced by newborns so that crowding stays the same for every policy, but the
//! replacements are not scored: counting them would give short-lived policies more entries.

use rayon::prelude::*;

use crate::heuristics::{self, LEARNED};
use crate::net::*;
use crate::ppo::sample;
use crate::rng::Rng;
use crate::world::*;

pub const METRICS: usize = 5; // lifespan, cause of death, energy eaten, meals, ticks spent blocked

/// Runs one world per seed until every first life has ended. `minds` gives each agent's policy.
pub fn evaluate(params: Option<(&[f32], Shape)>, minds: &[u8], set: Settings, seeds: &[u64], greedy_actions: bool) -> Vec<f64> {
    let n = set.agents;
    seeds
        .par_iter()
        .map_init(
            || (Scratch::default(), vec![0.0f32; n * DENSE], vec![Bits::default(); n]),
            |(scratch, obs, bits), &seed| {
                let mut world = World::new(set, seed);
                let mut dice = Rng::from_seed(seed ^ 0xD1CE);
                let mut out = vec![0.0; n * METRICS];
                let mut living = vec![true; n];
                let mut actions = vec![0u8; n];
                for t in 0..MAX_AGE {
                    choose(&mut world, params, minds, greedy_actions, &mut dice, scratch, obs, bits, &mut actions);
                    world.step(&actions);
                    for i in 0..n {
                        if !living[i] {
                            continue;
                        }
                        let m = &mut out[i * METRICS..(i + 1) * METRICS];
                        m[2] += world.gained[i];
                        m[3] += (world.gained[i] > 0.0) as u8 as f64;
                        m[4] += world.blocked[i] as u8 as f64;
                        if world.died[i] != ALIVE {
                            living[i] = false;
                            m[0] = (t + 1) as f64;
                            m[1] = world.died[i] as f64;
                        }
                    }
                    if !living.contains(&true) {
                        break;
                    }
                }
                out
            },
        )
        .flatten()
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn choose(world: &mut World, params: Option<(&[f32], Shape)>, minds: &[u8], greedy: bool, dice: &mut Rng, s: &mut Scratch, obs: &mut [f32], bits: &mut [Bits], actions: &mut [u8]) {
    let mut found = vec![];
    let ids: Vec<usize> = (0..minds.len()).filter(|&i| minds[i] == LEARNED).collect();
    if let (Some((p, shape)), false) = (params, ids.is_empty()) {
        for (k, &i) in ids.iter().enumerate() {
            world.observe(i, &mut obs[k * DENSE..(k + 1) * DENSE], &mut bits[k], &mut found);
        }
        forward(shape, p, &obs[..ids.len() * DENSE], &bits[..ids.len()], s);
        for (k, &i) in ids.iter().enumerate() {
            let row = &mut s.logits[k * N_ACTIONS..(k + 1) * N_ACTIONS];
            actions[i] = if greedy {
                (0..N_ACTIONS).fold(0, |b, a| if row[a] > row[b] { a } else { b }) as u8
            } else {
                log_softmax(row);
                sample(row, dice) as u8
            };
        }
    }
    for i in 0..minds.len() {
        if minds[i] != LEARNED {
            actions[i] = heuristics::act(world, i, minds[i]);
        }
    }
}
