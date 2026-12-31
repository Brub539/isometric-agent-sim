//! The gradients written by hand must match what happens when a weight is nudged, back through
//! ticks of memory.

use isosim_engine::agent::senses::{Near, Senses};
use isosim_engine::brain::genome::*;
use isosim_engine::brain::network::{store, think, Thought};
use isosim_engine::brain::packed::Packed;
use isosim_engine::constants::*;
use isosim_engine::rng::Rng;
use isosim_engine::training::{critic, gradient::backward, truth::TRUTH};

const TICKS: usize = 8;

fn some_senses(dice: &mut Rng) -> Senses {
    let mut s = Senses::default();
    let at = dice.below(GOALS) as u8;
    let mut any = || if dice.unit() < 0.5 { 0.0 } else { dice.normal() as f32 };
    s.places.iter_mut().flatten().for_each(|v| *v = any());
    s.me.iter_mut().for_each(|v| *v = any());
    s.goals = [0; PLACES];
    s.at = at;
    for tile in 0..7 {
        s.near.push(Near { tile, place: std::array::from_fn(|_| any()), can: [true; ON_GROUND.len()] });
    }
    s
}

fn live(g: &Genome, all: &[Senses]) -> Vec<([f32; MEMORY], Thought)> {
    let mut memory = [0.0; MEMORY];
    let tick = |s| {
        let (before, mut thought) = (memory, Thought::default());
        think(g, &Packed::new(s), &memory, &mut thought);
        memory = store(g, &memory, &thought.hidden[0]);
        (before, thought)
    };
    all.iter().map(tick).collect()
}

/// Only the last tick counts, so everything earlier can matter through memory alone.
fn loss(g: &Genome, all: &[Senses], weights: &[f32; CHOICES]) -> f64 {
    let path = live(g, all);
    let last = &path[TICKS - 1].1.logits;
    last.iter().zip(weights).map(|(a, b)| *a as f64 * *b as f64).sum()
}

/// Mismatch between a gradient and the slopes found by nudging, over some weights, as a share of
/// the slopes.
fn mismatch(w: &mut [f32], grad: &[f32], some: &[usize], loss: impl Fn(&[f32]) -> f64) -> f64 {
    let (mut wrong, mut size) = (0.0, 0.0);
    for &k in some {
        let was = w[k];
        w[k] = was + 0.01;
        let up = loss(w);
        w[k] = was - 0.01;
        let slope = (up - loss(w)) / 0.02;
        w[k] = was;
        wrong += (slope - grad[k] as f64).powi(2);
        size += slope.powi(2);
    }
    (wrong / size).sqrt()
}

#[test]
fn gradient_through_time_matches_nudges() {
    let mut dice = Rng::from_seed(5);
    let mut g = random(&mut dice);
    let all: Vec<Senses> = (0..TICKS).map(|_| some_senses(&mut dice)).collect();
    let weights = std::array::from_fn(|_| dice.normal() as f32);
    let mut grad = vec![0.0; GENES];
    let mut after = [0.0; MEMORY];
    for (t, (memory, thought)) in live(&g, &all).iter().enumerate().rev() {
        let d = if t == TICKS - 1 { weights } else { [0.0; CHOICES] };
        after = backward(&g, (&Packed::new(&all[t]), memory, thought), &d, &after, &mut grad);
    }
    let run = |w: &[f32]| loss(&of(w), &all, &weights);
    let tables = [
        ("sense", SENSE, STORE),
        ("store", STORE, KEEP),
        ("keep", KEEP, WANT),
        ("want", WANT, GENES),
    ];
    for (name, from, to) in tables {
        let some: Vec<usize> = (0..60).map(|_| from + dice.below(to - from)).collect();
        let off = mismatch(&mut std::sync::Arc::make_mut(&mut g)[..], &grad, &some, run);
        assert!(off < 0.02, "{name}: off by {off}");
    }
}

#[test]
fn critic_gradient_matches_nudges() {
    let mut dice = Rng::from_seed(6);
    let mut w = critic::begin(&mut dice);
    let x = critic::view(&some_senses(&mut dice), &[0.3; MEMORY], &[0.4; TRUTH]);
    w.iter_mut().for_each(|w| *w += 0.05);
    let mut grad = vec![0.0; critic::SIZE];
    critic::learn(&w, (&[&x], &critic::turn(&[&x])), &[[2.0, 1.0]], (1.0, true), &mut grad);
    let some: Vec<usize> = (0..400).map(|_| dice.below(critic::SIZE)).collect();
    let loss = |w: &[f32]| {
        let [near, far] = critic::value(w, &x).map(|v| v as f64);
        0.5 * ((near - 2.0).powi(2) + (far - 1.0).powi(2))
    };
    let off = mismatch(&mut w, &grad, &some, loss);
    assert!(off < 0.02, "off by {off}");
}
