//! Currents of the sea. They run along the coasts and in wide rounds between islands, always the same way, and
//! take along whatever floats: the way out for free, and the way back dear.

use super::relief::noise;
use super::terrain::{Grid, Land};
use crate::constants::*;
use crate::rng::Rng;

/// Tiles across of the rounds in which the water turns.
const ROUNDS: f64 = 52.0;
/// Tiles off the coast over which a current comes up.
const COMES_UP: f64 = 10.0;

impl Land {
    /// Lays currents into the sea. Water neither piles up nor runs out anywhere, because all of it follows the
    /// lines of equal height of one smooth surface, and the coasts are such lines.
    pub fn lay_currents(&mut self, rng: &mut Rng) {
        let grid = self.grid;
        let n = self.kind.len();
        let mut rounds = vec![0.0; n];
        noise(grid, &mut rounds, rng, ROUNDS, 2.0);
        noise(grid, &mut rounds, rng, ROUNDS / 2.3, 0.7);
        let off = |t: usize| if self.kind[t] == SEA { self.deep[t] as f64 } else { 0.0 };
        // At the edge of the map the water goes on as it was, out of it and in.
        let edge = |x: i32, y: i32| {
            grid.tile(x.clamp(0, grid.w as i32 - 1), y.clamp(0, grid.h as i32 - 1)).unwrap()
        };
        let surface = |x: i32, y: i32| {
            let t = edge(x, y);
            let k = (off(t) / COMES_UP).min(1.0);
            k * k * (3.0 - 2.0 * k) * (rounds[t] - 1.1)
        };
        // A mean over the tiles around, so that no corner of the coast shows in it.
        let smooth: Vec<f64> = (0..n)
            .map(|t| {
                let (x, y) = grid.place(t);
                let around = (-2..=2).flat_map(|b| (-2..=2).map(move |a| (a, b)));
                around.map(|(a, b)| surface(x + a, y + b)).sum::<f64>() / 25.0
            })
            .collect();
        let at = |x: i32, y: i32| smooth[edge(x, y)];
        let mut flow = vec![(0.0, 0.0); n];
        let mut fastest: f64 = 0.0;
        for t in (0..n).filter(|&t| self.kind[t] == SEA) {
            let (x, y) = grid.place(t);
            let (fx, fy) = (at(x, y + 1) - at(x, y - 1), at(x - 1, y) - at(x + 1, y));
            flow[t] = (fx, fy);
            fastest = fastest.max((fx * fx + fy * fy).sqrt());
        }
        // Few places are as fast as the fastest one, and all that is as fast as half of it goes at full speed.
        let much = |v: f64| if fastest > 0.0 { SEA_CURRENT * 2.0 * v / fastest } else { 0.0 };
        (self.driftx, self.drifty) = flow
            .into_iter()
            .map(|(x, y)| {
                let (x, y) = (much(x), much(y));
                let fast = (x * x + y * y).sqrt();
                let cut = if fast > SEA_CURRENT { SEA_CURRENT / fast } else { 1.0 };
                (x * cut, y * cut)
            })
            .unzip();
    }

    /// Tiles a tick by which water takes along whatever floats on tile t.
    pub fn carries(&self, t: usize) -> (f64, f64) {
        if self.kind[t] == SEA && !self.driftx.is_empty() {
            (self.driftx[t], self.drifty[t])
        } else {
            let push = if self.drowns && self.deep[t] >= DEEP { DEEP_CURRENT } else { CURRENT };
            (self.flowx[t] * push, self.flowy[t] * push)
        }
    }
}

/// The size of the map that currents are laid for.
pub fn has_currents(grid: Grid, wonders: u32) -> bool {
    grid.w.min(grid.h) >= GREAT && wonders & SEA_CURRENTS != 0
}
