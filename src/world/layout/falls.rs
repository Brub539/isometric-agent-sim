//! Table lands: high country that breaks off at its rim. The river that gathers up there leaves it over a great
//! fall, and below that runs through a canyon, until the slopes beside it have come down to its banks.

use super::{Draft, Made};
use crate::constants::*;
use crate::rng::Rng;
use crate::world::climate::rainfall;
use crate::world::rivers::{drain, gather};
use crate::world::terrain::Grid;

/// How much higher the table land stands than it did: about three levels.
const HIGHER: f64 = 0.33;
/// Tiles of land that it may have.
const TABLE: (usize, usize) = (250, 1500);
/// Tiles from its rim over which the land outside stays as high, and from which on it is as it was.
const RIM: (f64, f64) = (8.0, 27.0);
/// Tiles to each side of the river that stay down.
const GORGE: f64 = 1.7;
/// Tiles of the river below a fall along which rock stands to both sides, and how wide that is.
const WALLED: usize = 13;
const BARE: f64 = 4.2;
/// Tiles from one fall to the next, at least.
const APART: f64 = 70.0;
/// Hills above this are lower than they were, so that the steps of the land below stay as they are.
const CAP: f64 = 1.1;

/// Places that are tried before a map stays without.
const TRIES: usize = 9;
/// Times the rain that makes a river which has to come over a fall.
const STAYS: f64 = 1.5;

/// A river that leaves a table land: its last tile up there, and those that it goes on over.
pub(super) struct Gorge {
    head: usize,
    course: Vec<usize>,
}

/// Makes one or two of them. Returns the tiles whose heights no river may smooth away, and the gorges.
pub(super) fn table_lands(draft: &mut Draft, enough: f64, rng: &mut Rng) -> (Vec<bool>, Vec<Gorge>) {
    let mut walls = vec![false; draft.f.len()];
    let (mut falls, mut gorges) = (vec![], vec![]);
    let mut wanted = 1 + rng.below(2);
    for _ in 0..TRIES {
        if wanted == 0 {
            break;
        }
        let Some((head, course)) = find_head(draft, enough, rng) else { break };
        let before = (draft.f.clone(), walls.clone());
        lift(draft, &mut walls, head, &course);
        // The land has other rain now, and the river has to be there still.
        let rain = rainfall(draft.grid, &draft.f, 0.0, draft.wind);
        let d = drain(draft.grid, &draft.f, 0.0);
        let flow = gather(&rain, &d);
        let runs = |&(head, next): &(usize, usize)| {
            d.down[head] == next && d.filled[head] - draft.f[head] < 1e-9 && flow[head] > STAYS * enough
        };
        falls.push((head, course[0]));
        if falls.iter().all(runs) {
            draft.made.push(Made { wonder: WATERFALLS, at: draft.grid.centre(head), reach: 5.0 });
            let below = course[RIM.0 as usize];
            draft.made.push(Made { wonder: CANYONS, at: draft.grid.centre(below), reach: 8.0 });
            wanted -= 1;
            gorges.push(Gorge { head, course });
        } else {
            (draft.f, walls) = before;
            falls.pop();
        }
    }
    (walls, gorges)
}

/// The river fills its gorge from wall to wall and falls in its whole width into a pool. Returns the bare rock beside it.
pub(super) fn fill(draft: &mut Draft, gorges: &[Gorge], beds: &mut Vec<(u32, u32)>) -> Vec<u32> {
    let grid = draft.grid;
    let mut bare = vec![];
    for Gorge { head, course } in gorges {
        let mut near = vec![(f64::MAX, 0); draft.f.len()];
        let mut line = |t: usize, wide: f64, k: usize| {
            Draft::around(grid, grid.centre(t), wide, |n, far| {
                if far < near[n].0 {
                    near[n] = (far, k);
                }
            });
        };
        let walled = &course[..course.len().min(WALLED)];
        walled.iter().enumerate().for_each(|(k, &t)| line(t, BARE, k));
        line(*head, BARE, usize::MAX);
        let ((hx, hy), (fx, fy)) = (grid.centre(*head), grid.centre(course[0]));
        let (dx, dy) = (fx - hx, fy - hy);
        for t in 0..near.len() {
            if near[t].0 == f64::MAX || draft.f[t] <= 0.0 {
                continue;
            }
            let (far, k) = near[t];
            let (x, y) = grid.centre(t);
            // How far beyond the edge of the fall it lies.
            let below = (x - hx) * dx + (y - hy) * dy;
            let m = if k == usize::MAX { *head } else { walled[k] };
            let up = below < 0.5;
            let wet = match k {
                usize::MAX => up && below > -1.6 && far < 1.5,
                0..=2 => !up && far < 2.1,
                _ => !up && far < 1.2,
            };
            if wet && t != m && draft.f[t] < draft.f[m] + 0.5 {
                draft.f[t] = draft.f[m] + 0.001;
                beds.retain(|&(b, _)| b as usize != t);
                beds.push((t as u32, m as u32));
            } else if t != m && !course.contains(&t) {
                bare.push(t as u32);
            }
        }
    }
    bare
}

/// Where a river leaves land that would do, and the tiles that it goes on over.
fn find_head(draft: &Draft, enough: f64, rng: &mut Rng) -> Option<(usize, Vec<usize>)> {
    let d = drain(draft.grid, &draft.f, 0.0);
    let flow = gather(&rainfall(draft.grid, &draft.f, 0.0, draft.wind), &d);
    let mut size = vec![1usize; draft.f.len()];
    for &t in d.order.iter().rev() {
        size[d.down[t]] += size[t];
    }
    // How many tiles it still has to go to the sea, or to a great lake.
    let mut left = vec![0usize; draft.f.len()];
    for &t in &d.order {
        let down = d.down[t];
        left[t] = if draft.f[down] <= 0.0 || draft.basin[down] > 0 { 0 } else { left[down] + 1 };
    }
    let good = |t: usize| {
        (TABLE.0..TABLE.1).contains(&size[t]) && flow[t] > 1.8 * enough && left[t] >= RIM.0 as usize + 4
            && draft.f[t] > 0.05 && draft.basin[t] == 0 && far_from_others(draft, t)
    };
    let all: Vec<usize> = (0..draft.f.len()).filter(|&t| good(t)).collect();
    if all.is_empty() {
        return None;
    }
    // The best of some: with much water, and on land that is high already.
    let worth = |t: usize| (flow[t] / enough).min(8.0) + 10.0 * draft.f[t];
    let some = (0..8).map(|_| all[rng.below(all.len())]);
    let head = some.max_by(|&a, &b| worth(a).total_cmp(&worth(b))).unwrap();
    let mut course = vec![];
    let mut t = d.down[head];
    while draft.f[t] > 0.0 && course.len() < 2 * RIM.1 as usize {
        course.push(t);
        t = d.down[t];
    }
    Some((head, course))
}

/// Raises all land whose water comes by the head, and the slopes around it, but for the bed of the river.
fn lift(draft: &mut Draft, walls: &mut [bool], head: usize, course: &[usize]) {
    let grid = draft.grid;
    let mut inside = vec![false; draft.f.len()];
    inside[head] = true;
    let d = drain(grid, &draft.f, 0.0);
    for &t in &d.order {
        inside[t] |= inside[d.down[t]];
    }
    let off = beyond(grid, &inside, RIM.1);
    let mut gorge = vec![f64::MAX; draft.f.len()];
    for &t in course {
        Draft::around(grid, grid.centre(t), GORGE + 8.0, |n, far| gorge[n] = gorge[n].min(far));
    }
    for t in 0..draft.f.len() {
        if draft.f[t] <= 0.0 || gorge[t] <= GORGE && !inside[t] {
            continue;
        }
        let more = HIGHER * (1.0 - Draft::ease(RIM.0, RIM.1, off[t]));
        // Whatever slides into the sea or a lake goes on doing that.
        let shore = if inside[t] { 1.0 } else { Draft::ease(0.5, 6.0, draft.inland[t]) };
        let v = draft.f[t] + more * shore;
        draft.f[t] = if v > CAP { CAP + 0.35 * (v - CAP) } else { v };
        walls[t] |= gorge[t] < f64::MAX && more * shore > 0.1;
    }
}

/// Is no other fall within so many tiles?
fn far_from_others(draft: &Draft, t: usize) -> bool {
    let (x, y) = draft.grid.centre(t);
    draft.made.iter().filter(|m| m.wonder == WATERFALLS).all(|m| (m.at.0 - x).hypot(m.at.1 - y) > APART)
}

/// Tiles from each tile to the nearest one inside, up to so many.
fn beyond(grid: Grid, inside: &[bool], most: f64) -> Vec<f64> {
    let mut off = vec![most; inside.len()];
    let mut edge: Vec<usize> = (0..inside.len()).filter(|&t| inside[t]).collect();
    edge.iter().for_each(|&t| off[t] = 0.0);
    let mut far = 0.0;
    while far + 1.0 < most && !edge.is_empty() {
        far += 1.0;
        let mut next = vec![];
        for t in edge {
            grid.sides(t, |n| {
                if off[n] >= most {
                    off[n] = far;
                    next.push(n);
                }
            });
        }
        edge = next;
    }
    off
}
