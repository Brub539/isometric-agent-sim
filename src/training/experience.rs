//! What living brings to learn from: every moment of every life, and what the critic made of it.

use super::critic;
use super::ppo::Recipe;
use crate::agent::senses::Senses;
use crate::brain::{Brain, Choice};
use crate::evolution::population::Population;
use crate::settings::*;

/// One decision, and what came of it until the next.
#[derive(Clone)]
pub struct Moment {
    pub senses: Senses,
    pub choice: Choice,
    pub value: f32,
    pub reward: f32,
    /// Ticks until the next decision.
    pub ticks: i32,
    /// The life ended with it.
    pub last: bool,
    pub advantage: f32,
    pub aim: f32,
}

impl Moment {
    pub fn new(brain: &Brain, value: f32) -> Self {
        let (senses, choice) = (brain.senses.clone(), brain.choice.clone());
        Moment {
            senses,
            choice,
            value,
            reward: 0.0,
            ticks: 0,
            last: false,
            advantage: 0.0,
            aim: 0.0,
        }
    }
}

/// What one island went through: a row of moments for each place in the population, what the critic
/// expects after each, and how many died.
pub struct Roll {
    pub rows: Vec<Vec<Moment>>,
    pub after: Vec<f32>,
    pub deaths: [f64; CAUSES],
}

pub fn roll(p: &mut Population, ticks: usize, critic: &[f32], gamma: f32) -> Roll {
    let mut rows: Vec<Vec<Moment>> = vec![];
    let mut deaths = [0.0; CAUSES];
    p.stop();
    for _ in 0..ticks {
        p.think();
        rows.resize_with(p.brains.len(), || Vec::with_capacity(ticks));
        for i in (0..rows.len()).filter(|&i| p.thought[i]) {
            let brain = p.brains[i].as_ref().unwrap();
            let value = critic::value(critic, &critic::view(&brain.senses, &brain.choice.memory));
            rows[i].push(Moment::new(brain, value));
        }
        let there: Vec<bool> = (0..rows.len()).map(|i| p.world.agents.energy[i] > 0.0).collect();
        p.act();
        for i in (0..rows.len()).filter(|&i| there[i]) {
            let Some(m) = rows[i].last_mut().filter(|m| !m.last) else { continue };
            m.last = p.world.agents.died[i] != LIVING;
            let reward = if m.last { -1.0 } else { p.rewards[i] };
            m.reward += gamma.powi(m.ticks) * reward;
            m.ticks += 1;
            deaths[p.world.agents.died[i] as usize] += m.last as u8 as f64;
        }
    }
    let after = (0..rows.len()).map(|i| {
        let brain = p.senses(i);
        brain.map_or(0.0, |b| critic::value(critic, &critic::view(&b.senses, &b.memory)))
    });
    Roll { after: after.collect(), rows, deaths }
}

/// Generalised advantage estimation (Schulman et al. 2016), backwards through one row.
pub fn weigh(row: &mut [Moment], after: f32, r: &Recipe) {
    let (mut next, mut sum) = (after, 0.0);
    for m in row.iter_mut().rev() {
        let goes_on = if m.last { 0.0 } else { 1.0 };
        let gamma = goes_on * r.gamma.powi(m.ticks);
        let surprise = m.reward + gamma * next - m.value;
        sum = surprise + gamma * r.lambda * sum;
        (m.advantage, m.aim, next) = (sum, sum + m.value, m.value);
    }
}
