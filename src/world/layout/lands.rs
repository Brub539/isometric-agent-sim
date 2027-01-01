//! Where there is land at all: one great island, two with a strait between them, or many.

use super::Draft;
use crate::rng::Rng;
use crate::world::relief::{cliffs, noise};
use crate::world::terrain::Grid;

/// Tiles of open sea along the edge of the map.
const RIM: f64 = 7.0;
/// Tiles of sea between two islands, the least and the most: a strait that one can look across, and a day's
/// sailing.
const APART: [f64; 2] = [14.0, 36.0];
/// Tiles from the middle of a strait to its shores, where bays would else have closed it.
const STRAIT: f64 = 9.0;
/// How much the bays bend the edge of what can be land, in tiles.
const EDGE_BENDS: f64 = 22.0;
/// How far bays and headlands go in and out, as a share of an island's reach, and how wide they are, in tiles.
const BAYS: [(f64, f64); 3] = [(0.95, 46.0), (0.62, 21.0), (0.24, 9.0)];
/// Unevenness of the ground, which keeps rivers from running straight: how much, and tiles across.
const ROUGH: [(f64, f64); 2] = [(0.075, 9.0), (0.035, 4.0)];

/// An island before it has a coast: its middle and its reach along x and y, in tiles.
#[derive(Clone, Copy, Debug)]
struct Isle {
    at: (f64, f64),
    reach: (f64, f64),
}

impl Isle {
    /// From 1 in the middle through 0 at the coast to less than that at sea.
    fn lies(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = ((x - self.at.0) / self.reach.0, (y - self.at.1) / self.reach.1);
        1.0 - (dx * dx + dy * dy).sqrt()
    }

    fn size(&self) -> f64 {
        0.5 * (self.reach.0 + self.reach.1)
    }
}

/// Tiles of sea between two islands as they are drawn, before bays.
fn between(a: &Isle, b: &Isle) -> f64 {
    let (dx, dy) = (a.at.0 - b.at.0, a.at.1 - b.at.1);
    (dx * dx + dy * dy).sqrt() - a.size() - b.size()
}

/// One of the isles that lie about: somewhere on the map, not too near to any other and not too far.
fn outlier(isles: &[Isle], size: (f64, f64), reach: f64, rng: &mut Rng) -> Option<Isle> {
    let mut reach = reach;
    for round in 1..=600 {
        if round % 50 == 0 {
            reach *= 0.9;
        }
        let edge = RIM + 0.9 * reach;
        let along = |n: f64, u: f64| edge + (n - 2.0 * edge) * u;
        let long = 0.8 + 0.4 * rng.unit();
        let at = (along(size.0, rng.unit()), along(size.1, rng.unit()));
        let isle = Isle { at, reach: (reach * long, reach / long) };
        let gap = isles.iter().map(|other| between(&isle, other)).fold(f64::MAX, f64::min);
        if (APART[0]..APART[1]).contains(&gap) {
            return Some(isle);
        }
    }
    None
}

fn plan(grid: Grid, rng: &mut Rng) -> Vec<Isle> {
    let size = (grid.w as f64, grid.h as f64);
    let side = size.0.min(size.1);
    let mut isles = vec![];
    let what = rng.unit();
    let small = |rng: &mut Rng| side * (0.045 + 0.045 * rng.unit());
    if what < 0.4 {
        // One great island, a little to one side, and some small ones around it.
        let long = 0.88 + 0.24 * rng.unit();
        let off = |n: f64, u: f64| n * (0.46 + 0.08 * u);
        let at = (off(size.0, rng.unit()), off(size.1, rng.unit()));
        isles.push(Isle { at, reach: (0.4 * side * long, 0.4 * side / long) });
        for _ in 0..2 + rng.below(3) {
            let reach = small(rng);
            isles.extend(outlier(&isles, size, reach, rng));
        }
        return isles;
    }
    // The first of several lies in a quarter of the map, and the others find their places around it.
    let (count, reach) = if what < 0.7 { (2, 0.25) } else { (4 + rng.below(3), 0.165) };
    for k in 0..count {
        let r = side * reach * (0.8 + 0.4 * rng.unit());
        if k > 0 {
            isles.extend(outlier(&isles, size, r, rng));
            continue;
        }
        let corner = |n: f64, high: bool| if high { n - RIM - 1.05 * r } else { RIM + 1.05 * r };
        let at = (corner(size.0, rng.unit() < 0.5), corner(size.1, rng.unit() < 0.5));
        isles.push(Isle { at, reach: (r, r) });
    }
    for _ in 0..1 + rng.below(3) {
        let reach = small(rng);
        isles.extend(outlier(&isles, size, reach, rng));
    }
    isles
}

/// Tiles from each tile to the nearest that is not land, straight or across corners.
pub(super) fn inland(grid: Grid, f: &[f64]) -> Vec<f64> {
    let far = (grid.w + grid.h) as f64;
    let mut out: Vec<f64> = f.iter().map(|&v| if v > 0.0 { far } else { 0.0 }).collect();
    let across = std::f64::consts::SQRT_2;
    let steps = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, across), (1, -1, across)];
    let mut pass = |t: usize, way: i32| {
        let (x, y) = grid.place(t);
        for (dx, dy, long) in steps {
            if let Some(n) = grid.tile(x + way * dx, y + way * dy) {
                out[t] = out[t].min(out[n] + long);
            }
        }
    };
    (0..f.len()).for_each(|t| pass(t, 1));
    (0..f.len()).rev().for_each(|t| pass(t, -1));
    out
}

/// Sea and land, plains and hills.
pub(super) fn lands(grid: Grid, wind: usize, rng: &mut Rng) -> Draft {
    let isles = plan(grid, rng);
    let n = grid.w * grid.h;
    let mut bends = vec![0.0; n];
    for (much, wide) in BAYS {
        noise(grid, &mut bends, rng, wide, much);
    }
    let mean: f64 = BAYS.iter().map(|b| 0.5 * b.0).sum();
    let coast = |t: usize| {
        let (x, y) = grid.centre(t);
        let bend = bends[t] - mean;
        let (mut first, mut second) = ((f64::MIN, 0.0), f64::MIN);
        for isle in &isles {
            // Small isles have small bays.
            let rough = (45.0 / isle.size()).min(1.0) * (isle.size() / 30.0).min(1.0);
            let lies = isle.lies(x, y) + rough * bend;
            if lies > first.0 {
                (second, first) = (first.0, (lies, isle.size()));
            } else {
                second = second.max(lies);
            }
        }
        // Where two would meet there is a strait.
        let strait = 1.0 - Draft::ease(0.7, 1.3, (first.0 - second) * first.1 / STRAIT);
        let edge = x.min(y).min(grid.w as f64 - x).min(grid.h as f64 - y) + EDGE_BENDS * bend;
        first.0 - 1.2 * strait - 1.2 * (1.0 - Draft::ease(0.3 * RIM, 4.0 * RIM, edge))
    };
    let coast: Vec<f64> = (0..n).map(coast).collect();
    let inland = inland(grid, &coast);
    // Broad hills far from the sea, small ones everywhere, and slabs that end in a cliff.
    let (mut broad, mut small, mut rough) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    noise(grid, &mut broad, rng, 36.0, 0.72);
    noise(grid, &mut broad, rng, 15.0, 0.28);
    noise(grid, &mut small, rng, 11.0, 1.0);
    for (much, wide) in ROUGH {
        noise(grid, &mut rough, rng, wide, much);
    }
    let height = |t: usize| {
        let from = inland[t];
        if from <= 0.0 {
            return coast[t].min(-1e-6);
        }
        let hill = ((broad[t] - 0.38) / 0.55).clamp(0.0, 1.0);
        let hill = hill * hill * (1.6 - 0.6 * hill);
        let shore = 0.03 + 0.07 * Draft::ease(0.0, 7.0, from);
        shore + 0.05 * Draft::ease(5.0, 40.0, from)
            + 0.75 * hill * Draft::ease(3.0, 30.0, from)
            + rough[t] * Draft::ease(1.5, 9.0, from)
            + 0.13 * small[t] * Draft::ease(1.0, 12.0, from)
    };
    let mut f: Vec<f64> = (0..n).map(height).collect();
    let dry: Vec<bool> = f.iter().map(|&v| v > 0.0).collect();
    cliffs(grid, &mut f, n / 4096, rng);
    for t in 0..n {
        // No slab rises out of the sea.
        if !dry[t] {
            f[t] = f[t].min(-1e-6);
        }
    }
    let (basin, made) = (vec![0; n], vec![]);
    Draft { grid, f, inland, wind, basin, made }
}
