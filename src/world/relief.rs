//! The shape of an island: cones, noise and cliffs, sinking to the sea at the edge of the map.

use super::terrain::Grid;
use crate::constants::{CLIFF, CLIFFS_APART, CLIFFS_FROM, CLIFFS_TAPER, DX, DY, LEVELS};
use crate::rng::Rng;

/// Share of the map under water, and ground added everywhere.
pub const SEA_SHARE: f64 = 0.42;
const BASE: f64 = 0.30;

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// The rows or columns that a disc of radius r around c may touch.
fn span(c: f64, r: f64, n: usize) -> std::ops::Range<usize> {
    ((c - r) as i32).max(0) as usize..n.min(((c + r) as i32 + 2).max(0) as usize)
}

/// Calls `f` for every tile whose centre lies less than r from a point: tile, offsets, 1 - (d /
/// r)^2.
fn disc(g: Grid, (cx, cy): (f64, f64), r: f64, mut f: impl FnMut(usize, f64, f64, f64)) {
    for y in span(cy, r, g.h) {
        for x in span(cx, r, g.w) {
            let (ex, ey) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            let q = 1.0 - (ex * ex + ey * ey) / (r * r);
            if q > 0.0 {
                f(y * g.w + x, ex, ey, q);
            }
        }
    }
}

fn cone(g: Grid, f: &mut [f64], at: (f64, f64), r: f64, high: f64) {
    disc(g, at, r, |t, _, _, q| f[t] += high * q * q);
}

/// Value noise: random heights on a coarse grid, smoothly joined.
pub fn noise(g: Grid, f: &mut [f64], rng: &mut Rng, cell: f64, amp: f64) {
    let wide = (g.w as f64 / cell) as usize + 2;
    let deep = (g.h as f64 / cell) as usize + 2;
    let knots: Vec<f64> = (0..wide * deep).map(|_| rng.unit()).collect();
    for (t, v) in f.iter_mut().enumerate() {
        let (gx, gy) = ((t % g.w) as f64 / cell, (t / g.w) as f64 / cell);
        let (ix, iy) = (gx as usize, gy as usize);
        let (fx, fy) = (smooth(gx - ix as f64), smooth(gy - iy as f64));
        let k = iy * wide + ix;
        let top = knots[k] + (knots[k + 1] - knots[k]) * fx;
        let low = knots[k + wide] + (knots[k + wide + 1] - knots[k + wide]) * fx;
        *v += amp * (top + (low - top) * fy);
    }
}

pub fn blur(g: Grid, f: &[f64]) -> Vec<f64> {
    let mean = |t: usize| {
        let (x, y) = (t % g.w, t / g.w);
        let (mut total, mut count) = (0.0, 0);
        for ny in y.saturating_sub(1)..(y + 2).min(g.h) {
            for nx in x.saturating_sub(1)..(x + 2).min(g.w) {
                total += f[ny * g.w + nx];
                count += 1;
            }
        }
        total / count as f64
    };
    (0..f.len()).map(mean).collect()
}

/// Where the hills stand: centre as a share of the map, radius as a share of its shorter side, and
/// height.
fn hills(crowd: usize, rng: &mut Rng) -> Vec<((f64, f64), f64, f64)> {
    let count = 4 + rng.below(4) + crowd / 2;
    let hill = |_| {
        let (a, b, c, d) = (rng.unit(), rng.unit(), rng.unit(), rng.unit());
        ((0.2 + 0.6 * a, 0.2 + 0.6 * b), 0.13 + 0.25 * c, 0.4 + 0.6 * d)
    };
    (0..count).map(hill).collect()
}

/// Slabs that end in a cliff on one side.
pub fn cliffs(g: Grid, f: &mut [f64], crowd: usize, rng: &mut Rng) {
    for _ in 0..1 + rng.below(3) + crowd {
        let at = ((0.15 + 0.7 * rng.unit()) * g.w as f64, (0.15 + 0.7 * rng.unit()) * g.h as f64);
        let (r, high) = (3.0 + 3.0 * rng.unit(), 0.20 + 0.16 * rng.unit());
        let way = 1 + rng.below(8);
        disc(g, at, r, |t, ex, ey, q| {
            let along = ex * DX[way] + ey * DY[way];
            let steep = along > 0.0 && along * along > 0.4 * (ex * ex + ey * ey);
            let edge = if steep { 1.0 } else { 0.12 };
            f[t] += high * if q < edge { q / edge } else { 1.0 };
        });
    }
}

/// Draws the levels of a hill together into tall steps, here and there: whoever comes to one has to climb, or go
/// round to where the ground goes up block by block. Between the steps the land lies flatter than before.
pub fn break_into_cliffs(g: Grid, f: &mut [f64], sea: f64, keep: &[bool], rng: &mut Rng) {
    let top = f.iter().cloned().fold(f64::MIN, f64::max);
    let mut breaks = vec![0.0; f.len()];
    noise(g, &mut breaks, rng, CLIFFS_APART, 0.75);
    noise(g, &mut breaks, rng, CLIFFS_APART / 2.5, 0.25);
    // Levels as `terraces` counts them, and back.
    let level = |v: f64| {
        let t = (v - sea) / (top - sea);
        t * (0.80 + 0.20 * t) * LEVELS as f64
    };
    let back = |y: f64| sea + (top - sea) * ((0.64 + 0.80 * y / LEVELS as f64).sqrt() - 0.80) / 0.40;
    for (t, v) in f.iter_mut().enumerate().filter(|(t, v)| **v > sea && breaks[*t] > CLIFFS_FROM && !keep[*t]) {
        // From the shore up: the first two levels lie as low as the first, the next three as high as the fourth.
        let y = level(*v) + 1.0;
        let step = CLIFF as f64;
        let bench = (y / step).floor();
        let part = (y / step - bench).min(0.98);
        let broken = back((bench * step + part).min(LEVELS as f64 - 0.02));
        // Towards the ends of a cliff its step gets lower, until one can walk round it.
        *v += (broken - *v) * ((breaks[t] - CLIFFS_FROM) / CLIFFS_TAPER).min(1.0);
    }
}

pub fn heights(g: Grid, rng: &mut Rng) -> Vec<f64> {
    let (wide, deep, m) = (g.w as f64, g.h as f64, g.w.min(g.h) as f64);
    let crowd = g.w * g.h / 1024;
    let mut f = vec![0.0; g.w * g.h];
    for ((x, y), r, high) in hills(crowd, rng) {
        cone(g, &mut f, (x * wide, y * deep), r * m, high);
    }
    noise(g, &mut f, rng, m / 3.7, 0.55);
    noise(g, &mut f, rng, if m < 72.0 { m / 9.0 } else { 8.0 }, 0.20);
    for (t, v) in f.iter_mut().enumerate() {
        let u = ((t % g.w) as f64 + 0.5) / wide * 2.0 - 1.0;
        let w = ((t / g.w) as f64 + 0.5) / deep * 2.0 - 1.0;
        let q = u * u + w * w - 0.6 * u * u * w * w;
        *v = (*v + BASE) * if q < 1.0 { 1.0 - q * q } else { 0.0 };
    }
    let mut f = blur(g, &f);
    cliffs(g, &mut f, crowd, rng);
    f
}
