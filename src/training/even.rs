//! Every fact on an even footing. Some facts are nearly always there and hardly change, others are
//! rare or move little, and a brain would be slow to notice the latter. So learning goes on as if
//! each fact were told as how far it is from its usual, counted in its usual spread. Only the steps
//! of learning change: the network itself is told the facts as they are. (From the deeper brain.)

use super::island::Moment;
use crate::brain::genome::*;
use crate::constants::*;

const FACTS: usize = PLACE + SELF;

#[derive(Clone)]
pub struct Even {
    rounds: f32,
    mean: Vec<f32>,
    square: Vec<f32>,
    /// Spread below which a fact doesn't count for more any longer.
    pub least: f32,
}

impl Even {
    pub fn new(least: f32) -> Self {
        Even { rounds: 0.0, mean: vec![0.0; FACTS], square: vec![0.0; FACTS], least }
    }

    /// Notes how usual each fact is, over so many moments.
    pub fn note<'a>(&mut self, all: impl Iterator<Item = &'a Moment>) {
        let mut sums = vec![[0.0f64; 2]; FACTS];
        let mut n = [0.0f64; 2];
        for m in all {
            let told = &m.scene.told;
            let mut more = |k: usize, x: f32| {
                sums[k][0] += x as f64;
                sums[k][1] += (x * x) as f64;
            };
            told.me().iter().for_each(|&(f, x)| more(PLACE + f as usize, x));
            n[1] += 1.0;
            for q in (0..PLACES).filter(|&q| told.offers(q)) {
                told.place(q).iter().for_each(|&(f, x)| more(f as usize, x));
                n[0] += 1.0;
            }
        }
        self.rounds += 1.0;
        let share = (1.0 / self.rounds).max(0.02);
        for (k, s) in sums.iter().enumerate() {
            let [mean, square] = s.map(|v| (v / n[(k >= PLACE) as usize].max(1.0)) as f32);
            self.mean[k] += share * (mean - self.mean[k]);
            self.square[k] += share * (square - self.square[k]);
        }
    }

    fn weight(&self, k: usize) -> f32 {
        1.0 / (self.square[k] - self.mean[k].powi(2)).max(self.least.powi(2)).sqrt()
    }

    /// The slope for facts told evenly, from the slope for facts told as they are.
    pub fn slope(&self, grad: &mut [f32]) {
        let one = SENSE + (PLACE + S_ONE) * HIDDEN;
        let bias: [f32; HIDDEN] = grad[one..one + HIDDEN].try_into().unwrap();
        for k in (0..FACTS).filter(|&k| k != PLACE + S_ONE) {
            let (s, m) = (self.weight(k), self.mean[k]);
            let row = &mut grad[SENSE + k * HIDDEN..SENSE + (k + 1) * HIDDEN];
            row.iter_mut().zip(&bias).for_each(|(g, b)| *g = s * (*g - m * b));
        }
    }

    /// The step for facts told as they are, from the step for facts told evenly.
    pub fn step(&self, step: &mut [f32]) {
        let mut bias = [0.0; HIDDEN];
        for k in (0..FACTS).filter(|&k| k != PLACE + S_ONE) {
            let (s, m) = (self.weight(k), self.mean[k]);
            let row = &mut step[SENSE + k * HIDDEN..SENSE + (k + 1) * HIDDEN];
            row.iter_mut().for_each(|x| *x *= s);
            bias.iter_mut().zip(&*row).for_each(|(b, x)| *b -= m * x);
        }
        let one = SENSE + (PLACE + S_ONE) * HIDDEN;
        step[one..one + HIDDEN].iter_mut().zip(bias).for_each(|(b, x)| *b += x);
    }
}
