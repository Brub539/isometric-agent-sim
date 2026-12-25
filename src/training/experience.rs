//! What living brings to learn from: every moment of every life, and what the critic made of it.

use super::critic;
use super::ppo::Recipe;
use crate::agent::senses::Senses;
use crate::brain::{Brain, Choice};
use crate::evolution::population::Population;
use crate::settings::*;

/// One tick of one life, as it was lived.
#[derive(Clone)]
pub struct Moment {
    pub senses: Senses,
    pub choice: Choice,
    pub value: f32,
    pub reward: f32,
    /// The life ended with this tick.
    pub last: bool,
    pub advantage: f32,
    pub aim: f32,
}

impl Moment {
    pub fn new(brain: &Brain, value: f32) -> Self {
        let (senses, choice) = (brain.senses.clone(), brain.choice.clone());
        Moment { senses, choice, value, reward: 0.0, last: false, advantage: 0.0, aim: 0.0 }
    }
}

/// What one island went through: a row of moments for each place in the population, what the critic
/// expects after each, and how many died.
pub struct Roll {
    pub rows: Vec<Vec<Moment>>,
    pub after: Vec<f32>,
    pub deaths: [f64; CAUSES],
}

pub fn roll(p: &mut Population, ticks: usize, critic: &[f32]) -> Roll {
    let mut rows: Vec<Vec<Moment>> = vec![];
    let mut deaths = [0.0; CAUSES];
    for _ in 0..ticks {
        p.think();
        rows.resize_with(p.brains.len(), || Vec::with_capacity(ticks));
        let lives = |i: usize| p.brains[i].as_ref().filter(|_| p.world.agents.energy[i] > 0.0);
        let there: Vec<usize> = (0..rows.len()).filter(|&i| lives(i).is_some()).collect();
        for &i in &there {
            let brain = lives(i).unwrap();
            let value = critic::value(critic, &critic::view(&brain.senses, &brain.choice.memory));
            rows[i].push(Moment::new(brain, value));
        }
        p.act();
        for i in there {
            let m = rows[i].last_mut().unwrap();
            m.last = p.world.agents.died[i] != LIVING;
            m.reward = if m.last { -1.0 } else { p.rewards[i] };
            deaths[p.world.agents.died[i] as usize] += m.last as u8 as f64;
        }
    }
    let expected = |i: usize| match &p.brains[i] {
        Some(b) => critic::value(critic, &critic::view(&p.senses(i, b), &b.memory)),
        None => 0.0,
    };
    Roll { after: (0..rows.len()).map(expected).collect(), rows, deaths }
}

/// Generalised advantage estimation (Schulman et al. 2016), backwards through one row.
pub fn weigh(row: &mut [Moment], after: f32, r: &Recipe) {
    let (mut next, mut sum) = (after, 0.0);
    for m in row.iter_mut().rev() {
        let goes_on = if m.last { 0.0 } else { 1.0 };
        let surprise = m.reward + r.gamma * goes_on * next - m.value;
        sum = surprise + r.gamma * r.lambda * goes_on * sum;
        (m.advantage, m.aim, next) = (sum, sum + m.value, m.value);
    }
}
