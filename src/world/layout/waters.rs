//! Great lakes, and beds for rivers that carry much water.

use super::{lands::inland, Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::climate::rainfall;
use crate::world::rivers::{drain, gather};
use crate::world::terrain::Grid;

/// Tiles from the middle of a great lake to its shore, the least and the most.
const LAKE: [f64; 2] = [10.0, 24.0];
/// Tiles of land for each of them that a map can have.
const LAKE_EACH: usize = 13_000;
/// Tiles of land between a great lake and the sea, and beside another.
const SHORE: f64 = 7.0;
/// How far its floor lies below its shore.
const DEPTH: f64 = 0.16;

/// Bowls where much water comes together, which the rivers then fill.
pub(super) fn great_lakes(draft: &mut Draft, rng: &mut Rng) {
    let grid = draft.grid;
    let land = draft.f.iter().filter(|&&v| v > 0.0).count();
    for k in 0..(land / LAKE_EACH).clamp(1, 4) {
        let rain = rainfall(grid, &draft.f, 0.0, draft.wind);
        let d = drain(grid, &draft.f, 0.0);
        let flow = gather(&rain, &d);
        // Somewhere with room, and where much rain passes: a lake lives on what runs into it.
        let mut best: Option<(f64, usize, f64)> = None;
        for _ in 0..400 {
            let t = rng.below(draft.f.len());
            let room = draft.inland[t] - SHORE;
            let r = LAKE[0] + (LAKE[1] - LAKE[0]) * rng.unit();
            if room < LAKE[0] || room < r {
                continue;
            }
            let at = grid.centre(t);
            let mut comes: f64 = 0.0;
            Draft::around(grid, at, r, |n, _| comes = comes.max(flow[n]));
            // It should get at least three times the rain that falls on it.
            let score = (comes / (3.0 * r * r)).min(1.5) * r - 40.0 * draft.f[t];
            if best.is_none_or(|(most, ..)| score > most) {
                best = Some((score, t, r));
            }
        }
        let Some((_, t, r)) = best else { return };
        dig_lake(draft, grid.centre(t), r, k as u8 + 1, rng);
        draft.made.push(Made { wonder: GREAT_LAKES, at: grid.centre(t), reach: r });
        // Its shore counts like a coast for whatever comes next.
        let dry = |n: usize| if draft.basin[n] > 0 { -1.0 } else { draft.f[n] };
        let ground: Vec<f64> = (0..draft.f.len()).map(dry).collect();
        draft.inland = inland(grid, &ground);
    }
}

/// One bowl with a shore that bends, and gentle ground around it.
fn dig_lake(draft: &mut Draft, at: (f64, f64), r: f64, number: u8, rng: &mut Rng) {
    let grid = draft.grid;
    let long = 0.75 + 0.5 * rng.unit();
    let mut bends = vec![0.0; draft.f.len()];
    crate::world::relief::noise(grid, &mut bends, rng, 13.0, 0.6);
    let mut tiles = vec![];
    Draft::around(grid, at, 2.2 * r, |t, _| {
        let (x, y) = grid.centre(t);
        let (dx, dy) = ((x - at.0) / (r * long), (y - at.1) * long / r);
        tiles.push((t, (dx * dx + dy * dy).sqrt() + bends[t] - 0.3));
    });
    // It stands about as high as the lower part of what was there.
    let mut shore: Vec<f64> =
        tiles.iter().filter(|(_, far)| (0.8..1.2).contains(far)).map(|&(t, _)| draft.f[t]).collect();
    shore.retain(|&v| v > 0.0);
    shore.sort_by(f64::total_cmp);
    let stands = shore.get(shore.len() / 4).copied().unwrap_or(0.1).max(0.07);
    for (t, far) in tiles {
        if draft.f[t] <= 0.0 {
            continue;
        }
        if far < 1.0 {
            let deep = DEPTH.min(stands - 0.03) * Draft::ease(1.0, 0.45, far).max(0.12);
            draft.f[t] = stands - 0.02 - deep;
            draft.basin[t] = number;
        } else {
            // Beaches and low banks all around, and the hills further off.
            let blend = Draft::ease(1.0, 1.7, far);
            let bank = stands + 0.02 + 0.12 * (far - 1.0);
            draft.f[t] = bank + (draft.f[t] - bank) * blend;
        }
    }
}

/// Times the rain that makes a river, from which on it has a bed of three tiles.
const BROAD: f64 = 5.0;
/// Tiles from its middle to its bank at most.
const WIDEST: f64 = 3.4;
/// Tiles of the course from one ford to the next, and how many a ford is long.
const FORDS: usize = 46;
const FORD: usize = 5;
/// Tiles beside the bed over which the banks rise.
const BANKS_RISE: f64 = 5.0;

/// Gives the rivers that carry much water broad beds with gentle banks. `f` changes. Returns each tile
/// of such a bed with the one in the middle of the river that it belongs to. Now and then a river is
/// narrow, and there it can be waded. `walls`: tiles that stay as high as they are.
pub fn broad_beds(grid: Grid, f: &mut [f64], rain: &[f64], enough: f64, walls: &[bool]) -> Vec<(u32, u32)> {
    let d = drain(grid, f, 0.0);
    let flow = gather(rain, &d);
    let full = |t: usize| d.filled[t] > f[t] + super::super::rivers::HOLLOW;
    let mut along = vec![0usize; f.len()];
    let mut middles = vec![];
    for &t in &d.order {
        let down = d.down[t];
        along[t] = if f[down] > 0.0 { along[down] + 1 } else { 1 };
        if flow[t] < BROAD * enough || full(t) || f[t] <= 0.0 {
            continue;
        }
        let ford = along[t] > FORDS / 2 && along[t] % FORDS < FORD;
        let much = (flow[t] / (BROAD * enough)).sqrt();
        let half = if ford { 0.0 } else { (0.5 + 0.8 * much).min(WIDEST) };
        middles.push((t, half));
    }
    let mut nearest: Vec<Option<(f64, u32)>> = vec![None; f.len()];
    let mut bank = f.to_vec();
    for &(m, half) in &middles {
        Draft::around(grid, grid.centre(m), half + BANKS_RISE + 0.5, |t, far| {
            if f[t] <= 0.0 || full(t) || walls[t] {
                return;
            }
            if far <= half + 0.3 && nearest[t].is_none_or(|(best, _)| far < best) {
                nearest[t] = Some((far, m as u32));
            }
            bank[t] = bank[t].min(f[m] + 0.035 * (far - half).max(0.0));
        });
    }
    f.copy_from_slice(&bank);
    for &(m, _) in &middles {
        f[m] = (f[m] - 0.004).max(1e-6);
    }
    let bed = |(t, found): (usize, &Option<(f64, u32)>)| {
        found.filter(|&(_, m)| m as usize != t).map(|(_, m)| (t as u32, m))
    };
    nearest.iter().enumerate().filter_map(bed).collect()
}
