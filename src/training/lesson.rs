//! The gradient of the clipped objective, through a stretch of life and the memory that ran through
//! it.

use super::experience::Moment;
use super::gradient::backward;
use super::ppo::Recipe;
use crate::brain::genome::*;
use crate::brain::network::{odds, store, think, Thought};
use crate::constants::N_ACTIONS;

/// Lives a stretch again with the network as it is now, and adds the gradient of the loss, back
/// through its memory.
pub fn relive(
    g: &Genome,
    stretch: &[Moment],
    r: &Recipe,
    (mean, spread, share): (f32, f32, f32),
    grad: &mut [f32],
) {
    let mut memory = stretch[0].choice.memory;
    let mut path: Vec<([f32; MEMORY], Thought)> = Vec::with_capacity(stretch.len());
    for m in stretch {
        let mut thought = Thought::default();
        think(g, &m.senses, &memory, &mut thought);
        let after = store(g, &memory, &thought.hidden[0]);
        path.push((memory, thought));
        memory = if m.last { [0.0; MEMORY] } else { after };
    }
    let mut d_after = [0.0; MEMORY];
    for (m, (memory, thought)) in stretch.iter().zip(&path).rev() {
        if m.last {
            d_after = [0.0; MEMORY];
        }
        let logits = std::array::from_fn(|a| thought.logits[a] + m.choice.learned[a]);
        let p = odds(&logits, &m.choice.can);
        let d_logits = loss(m, &p, (m.advantage - mean) / spread, r, share);
        d_after = backward(g, (&m.senses, memory, thought), &d_logits, &d_after, grad);
    }
}

/// How the clipped objective and the bonus for keeping options open change with the preferences.
pub fn loss(
    m: &Moment,
    p: &[f32; N_ACTIONS],
    advantage: f32,
    r: &Recipe,
    share: f32,
) -> [f32; N_ACTIONS] {
    let act = m.choice.act as usize;
    let ratio = p[act] / m.choice.chance.max(1e-6);
    let clipped =
        (advantage > 0.0 && ratio > 1.0 + r.clip) || (advantage < 0.0 && ratio < 1.0 - r.clip);
    let pull = if clipped { 0.0 } else { -advantage * ratio };
    let entropy: f32 = -p.iter().filter(|&&p| p > 0.0).map(|p| p * p.ln()).sum::<f32>();
    std::array::from_fn(|a| {
        if !m.choice.can[a] {
            return 0.0;
        }
        let towards = pull * ((a == act) as u8 as f32 - p[a]);
        let open = if p[a] > 0.0 { p[a] * (p[a].ln() + entropy) } else { 0.0 };
        share * (towards + r.entropy * open)
    })
}
