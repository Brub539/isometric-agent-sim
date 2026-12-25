//! The cheapest way on foot to a tile, from everywhere around it. Hills never move, so the ways to a
//! tile are worked out once, when someone first wants to go there, and kept.

use std::cell::RefCell;

use super::terrain::Land;
use crate::constants::*;

/// Tiles around the goal that are looked at: a little more than one can see.
const REACH: i32 = 10;
const SPAN: usize = 2 * REACH as usize + 1;
const CELLS: usize = SPAN * SPAN;
/// Costs are kept as whole numbers, so many to a tile of level grass.
const FINE: f64 = 16.0;
const NO_WAY: u16 = u16::MAX;
/// More than any step costs, and a power of two.
const DEAREST: usize = 256;

/// For each tile around a goal, what the way there costs and which step to take.
struct Ways {
    cost: [u16; CELLS],
    step: [u8; CELLS],
}

pub struct Paths {
    /// What each of the eight steps from each tile costs.
    steps: Vec<[u16; AROUND]>,
    to: RefCell<Vec<Option<Box<Ways>>>>,
}

/// What a step costs in time and effort, next to one tile of level grass.
pub fn effort(land: &Land, from: usize, to: usize, diagonal: bool) -> f64 {
    let kind = land.kind[from] as usize;
    let hill = match land.level[to] - land.level[from] {
        1 => UPHILL,
        -1 => DOWNHILL,
        _ => 1.0,
    };
    let time = SPEED[GRASS as usize] / SPEED[kind];
    let far = if diagonal { std::f64::consts::SQRT_2 } else { 1.0 };
    0.5 * far * (time + EFFORT[kind] / EFFORT[GRASS as usize] * hill)
}

impl Paths {
    pub fn new(land: &Land) -> Self {
        let step = |t: usize, a: usize| {
            let (x, y) = land.grid.place(t);
            let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
            if a == 0 || !land.passable(x, y, nx, ny) {
                return NO_WAY;
            }
            let to = land.grid.tile(nx, ny).unwrap();
            (FINE * effort(land, t, to, a % 2 == 0)).round().max(1.0) as u16
        };
        let all = |t: usize| std::array::from_fn(|a| step(t, a));
        let tiles = land.kind.len();
        let to = RefCell::new((0..tiles).map(|_| None).collect());
        Paths { steps: (0..tiles).map(all).collect(), to }
    }

    /// Dial's algorithm: like Dijkstra's, but whole numbers let it use plain lists as its queue.
    fn spread(&self, land: &Land, goal: usize) -> Ways {
        let (gx, gy) = land.grid.place(goal);
        let mut ways = Ways { cost: [NO_WAY; CELLS], step: [REST; CELLS] };
        let mut lists: Vec<Vec<(u16, u16)>> = vec![vec![]; DEAREST];
        ways.cost[CELLS / 2] = 0;
        lists[0].push((0, (CELLS / 2) as u16));
        let (mut waiting, mut now) = (1, 0);
        while waiting > 0 {
            while let Some((cost, cell)) = lists[now % DEAREST].pop() {
                waiting -= 1;
                if cost > ways.cost[cell as usize] {
                    continue;
                }
                let (cx, cy) = ((cell as usize % SPAN) as i32, (cell as usize / SPAN) as i32);
                for a in 1..AROUND {
                    // Backwards: from where does step a lead here?
                    let (fx, fy) = (cx - STEP_X[a], cy - STEP_Y[a]);
                    if !(0..SPAN as i32).contains(&fx) || !(0..SPAN as i32).contains(&fy) {
                        continue;
                    }
                    let from = land.grid.tile(gx + fx - REACH, gy + fy - REACH);
                    let Some(step) = from.map(|t| self.steps[t][a]).filter(|&s| s != NO_WAY) else {
                        continue;
                    };
                    let (k, sum) = (fy as usize * SPAN + fx as usize, cost + step);
                    if sum < ways.cost[k] {
                        (ways.cost[k], ways.step[k]) = (sum, a as u8);
                        lists[sum as usize % DEAREST].push((sum, k as u16));
                        waiting += 1;
                    }
                }
            }
            now += 1;
        }
        ways
    }

    /// What the way from here to there costs, in tiles of level grass, and the first step of it.
    /// None when there is no way, or when it is too far to tell.
    pub fn way(&self, land: &Land, here: usize, there: usize) -> Option<(f64, u8)> {
        let ((x, y), (gx, gy)) = (land.grid.place(here), land.grid.place(there));
        if (x - gx).abs() > REACH || (y - gy).abs() > REACH {
            return None;
        }
        let mut kept = self.to.borrow_mut();
        let ways = kept[there].get_or_insert_with(|| Box::new(self.spread(land, there)));
        let k = (y - gy + REACH) as usize * SPAN + (x - gx + REACH) as usize;
        (ways.cost[k] != NO_WAY).then(|| (ways.cost[k] as f64 / FINE, ways.step[k]))
    }
}
