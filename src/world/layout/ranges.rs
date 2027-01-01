//! A mountain range from shore to shore, with cliffs on both sides and a few passes. Whoever wants to get to the
//! other side goes through one of them, or by sea.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::relief::noise;

/// Tiles from the middle of the largest island to its shore, from which on it has room for one.
const ROOM: f64 = 34.0;
/// How far it winds to both sides, in tiles, and how wide its bends are.
const WINDS: (f64, f64) = (34.0, 46.0);
/// Tiles from its ridge to its cliffs, and over which those fall.
const HALF: f64 = 4.0;
const CLIFF: f64 = 1.5;
/// How far the ground rises to its foot.
const FOOT: f64 = 0.13;
/// Tiles along the range from one pass to the next, and half of what a pass is wide.
const PASS_EACH: f64 = 62.0;
const PASS: f64 = 2.3;
/// Tiles to both sides of the ridge over which one climbs to a pass.
const CLIMB: f64 = 15.0;

pub(super) fn mountain_range(draft: &mut Draft, rng: &mut Rng) {
    let grid = draft.grid;
    let most = (0..draft.f.len()).max_by(|&a, &b| draft.inland[a].total_cmp(&draft.inland[b]));
    let Some(middle) = most.filter(|&t| draft.inland[t] >= ROOM) else { return };
    let (mx, my) = grid.centre(middle);
    // It runs across the island in one of four ways, not quite through its middle.
    let way = 1 + rng.below(4);
    let aside = (rng.unit() - 0.5) * 0.7 * draft.inland[middle];
    let mut bends = vec![0.0; draft.f.len()];
    noise(grid, &mut bends, rng, WINDS.1, 1.0);
    let mut peaks = vec![0.0; draft.f.len()];
    noise(grid, &mut peaks, rng, 7.0, 1.0);
    // For each tile how far along the range it lies, and how far beside its ridge.
    let lies = |t: usize| {
        let (x, y) = grid.centre(t);
        let (dx, dy) = (x - mx, y - my);
        let along = dx * DX[way] + dy * DY[way];
        let beside = dy * DX[way] - dx * DY[way] - aside + WINDS.0 * (bends[t] - 0.5);
        // Where it bends the lines of the same distance lie closer or further apart.
        let next = |ex: i32, ey: i32| {
            grid.tile(x as i32 + ex, y as i32 + ey).map_or(0.0, |n| WINDS.0 * (bends[n] - bends[t]))
        };
        let (gx, gy) = (next(1, 0) - DY[way], next(0, 1) + DX[way]);
        (along, beside / (gx * gx + gy * gy).sqrt().max(0.3))
    };
    let isle = draft.isle_of(middle);
    let ridge: Vec<f64> = (0..draft.f.len())
        .filter(|&t| isle[t] && lies(t).1.abs() < 1.0)
        .map(|t| lies(t).0)
        .collect();
    let ends = ridge.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    let long = ends.1 - ends.0;
    if ridge.is_empty() || long < 40.0 {
        return;
    }
    let count = ((long / PASS_EACH).round() as usize).clamp(2, 4);
    let each = long / count as f64;
    let passes: Vec<f64> =
        (0..count).map(|k| ends.0 + each * (k as f64 + 0.25 + 0.5 * rng.unit())).collect();
    let before = draft.f.clone();
    for t in (0..draft.f.len()).filter(|&t| isle[t]) {
        let (along, beside) = lies(t);
        let off = beside.abs();
        let rough = off + 3.0 * (peaks[t] - 0.5);
        let high = 1.0 - Draft::ease(HALF, HALF + CLIFF, rough);
        let foot = FOOT * (1.0 - Draft::ease(HALF, HALF + 11.0, rough));
        let pass = passes.iter().map(|p| (along - p).abs()).fold(f64::MAX, f64::min);
        let open = 1.0 - Draft::ease(PASS, PASS + 1.4, pass);
        let top = 0.72 + 0.35 * peaks[t] + 0.35 * (1.0 - off / HALF).max(0.0) * peaks[t];
        let ground = before[t] + foot;
        let wall = ground + (top - ground) * high;
        let near = 1.0 - Draft::ease(CLIMB, CLIMB + 6.0, off);
        // The way up is even: neither the hills beside it nor their cliffs reach into it.
        let saddle = 0.16 + 0.17 * (1.0 - Draft::ease(0.0, CLIMB, off));
        let valley = before[t] + (saddle - before[t]) * near;
        draft.f[t] = wall + (valley - wall) * open;
    }
    // Nothing else is laid out on it.
    for t in (0..draft.f.len()).filter(|&t| isle[t]) {
        draft.inland[t] = draft.inland[t].min((lies(t).1.abs() - HALF).max(0.0));
    }
    for p in passes {
        let off = |t: &usize| {
            let (along, beside) = lies(*t);
            (along - p).abs() + beside.abs()
        };
        let all = (0..draft.f.len()).filter(|&t| isle[t]);
        if let Some(t) = all.min_by(|a, b| off(a).total_cmp(&off(b))) {
            draft.made.push(Made { wonder: MOUNTAINS, at: grid.centre(t), reach: PASS });
        }
    }
}
