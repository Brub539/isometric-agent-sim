//! The gradient of the clipped objective, through a stretch of life and the memory that ran through
//! it.

use super::gradient::{self, through, Asked};
use super::island::{Moment, Scene};
use super::ppo::Recipe;
use crate::brain::genome::*;
use crate::brain::math::Turned;
use crate::brain::network::{odds, store, think, Thought};
use crate::brain::{lean, Choice};
use crate::constants::CHOICES;

/// What memory held before each decision of a stretch, and what was thought. Kept from one stretch
/// to the next to save making room again.
#[derive(Default)]
pub struct Path {
    ticks: Vec<([f32; MEMORY], Thought)>,
    asked: Asked,
}

/// The facts of a stretch turned around, as `relive` wants them.
pub fn turn(stretch: &[Moment]) -> Turned {
    gradient::turn(|| stretch.iter().rev().map(|m| &m.scene.told))
}

/// Lives a stretch again with the network as it is now, and adds the gradient of the loss, back
/// through its memory. Returns by how much the choices made have become less likely.
pub fn relive(
    g: &Genome,
    (stretch, turned): (&[Moment], &Turned),
    r: &Recipe,
    (mean, spread, share): (f32, f32, f32),
    path: &mut Path,
    grad: &mut [f32],
) -> f32 {
    let Path { ticks: path, asked } = path;
    path.resize_with(path.len().max(stretch.len()), Default::default);
    let mut memory = stretch[0].scene.choice.memory;
    for (m, (before, thought)) in stretch.iter().zip(path.iter_mut()) {
        think(g, &m.scene.told, &memory, thought);
        let after = store(g, &memory, &thought.hidden[0]);
        *before = memory;
        memory = if m.last { [0.0; MEMORY] } else { after };
    }
    let (mut d_after, mut drift) = ([0.0; MEMORY], 0.0);
    for (m, (memory, thought)) in stretch.iter().zip(path.iter()).rev() {
        if m.last {
            d_after = [0.0; MEMORY];
        }
        let Scene { told, choice, .. } = &*m.scene;
        let mut liked = thought.logits;
        lean(&mut liked, &choice.bent, told.at);
        let p = odds(&liked, &choice.can);
        drift += (choice.chance / p[choice.act as usize].max(1e-9)).ln();
        let d_logits = loss(choice, &p, (m.advantage - mean) / spread, r, share * m.weight);
        d_after = through(g, (told, memory, thought), &d_logits, &d_after, grad, asked);
    }
    asked.share(turned, grad);
    drift
}

/// How the clipped objective and the bonus for keeping options open change with the preferences.
fn loss(
    choice: &Choice,
    p: &[f32; CHOICES],
    advantage: f32,
    r: &Recipe,
    share: f32,
) -> [f32; CHOICES] {
    let act = choice.act as usize;
    let ratio = p[act] / choice.chance.max(1e-6);
    let clipped =
        (advantage > 0.0 && ratio > 1.0 + r.clip) || (advantage < 0.0 && ratio < 1.0 - r.clip);
    let pull = if clipped { 0.0 } else { -advantage * ratio };
    let entropy: f32 = -p.iter().filter(|&&p| p > 0.0).map(|p| p * p.ln()).sum::<f32>();
    let each = 1.0 / choice.can.iter().filter(|c| **c).count() as f32;
    std::array::from_fn(|a| {
        if !choice.can[a] {
            return 0.0;
        }
        let towards = pull * ((a == act) as u8 as f32 - p[a]);
        let open = if p[a] > 0.0 { p[a] * (p[a].ln() + entropy) } else { 0.0 };
        share * (towards + r.entropy * open + r.never * (p[a] - each))
    })
}
