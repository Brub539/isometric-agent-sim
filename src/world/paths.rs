//! The cheapest way on foot to a tile, from everywhere around it. Hills never move, so the ways to a
//! tile are worked out once, when someone first wants to go there, and kept. Near walls they are kept
//! for each household, because each knows its own doors, and worked out anew when a wall changes.

use std::cell::RefCell;
use std::collections::HashMap;

use super::passage::{Step, Who};
use super::terrain::{Grid, Land};
use crate::constants::*;
use crate::simulation::World;

/// Tiles around the goal that are looked at: a little more than one can see.
const REACH: i32 = 10;
const SPAN: usize = 2 * REACH as usize + 1;
const CELLS: usize = SPAN * SPAN;
/// Costs are kept as whole numbers, so many to a tile of level grass.
const FINE: f64 = 16.0;
const NO_WAY: u16 = u16::MAX;
/// More than any step costs, and a power of two.
const DEAREST: usize = 256;
/// The same where there are walls to climb, and the most that a climb counts, in tiles of grass.
const DEAREST_CLIMB: usize = 2048;
const LONG_CLIMB: f64 = 100.0;
/// Tiles of grass that one walks in a tick.
const PACE: f64 = BASE_SPEED * SPEED[GRASS as usize];
/// Ticks for which ways near walls are kept: homes and doors change hands.
const KEPT: i32 = 60;

/// A goal, and the family and home of whoever goes there.
type Trip = (u32, i32, i32);

/// For each tile around a goal, what the way there costs and which step to take.
struct Ways {
    cost: [u16; CELLS],
    step: [u8; CELLS],
}

pub struct Paths {
    /// What each of the eight steps from each tile costs.
    steps: Vec<[u16; AROUND]>,
    to: RefCell<Vec<Option<Box<Ways>>>>,
    /// Is there a wall on a tile, and how many are there within reach of it?
    raised: Vec<bool>,
    walls: Vec<u16>,
    past_walls: RefCell<HashMap<Trip, (i32, Box<Ways>)>>,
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
        Paths {
            steps: (0..tiles).map(all).collect(),
            to,
            raised: vec![false; tiles],
            walls: vec![0; tiles],
            past_walls: RefCell::default(),
        }
    }

    /// The land has changed, the walls have not.
    pub fn renew(&mut self, land: &Land) {
        let old = std::mem::replace(self, Paths::new(land));
        (self.raised, self.walls) = (old.raised, old.walls);
    }

    /// Tile t has been raised or lowered, or its door has. `there`: something stands on it now.
    pub fn changed(&mut self, grid: Grid, t: usize, there: bool) {
        let (x, y) = grid.place(t);
        let near = |goal: usize| {
            let (gx, gy) = grid.place(goal);
            (gx - x).abs() <= REACH && (gy - y).abs() <= REACH
        };
        self.past_walls.get_mut().retain(|trip, _| !near(trip.0 as usize));
        if self.raised[t] == there {
            return;
        }
        self.raised[t] = there;
        for gy in (y - REACH).max(0)..=(y + REACH).min(grid.h as i32 - 1) {
            for gx in (x - REACH).max(0)..=(x + REACH).min(grid.w as i32 - 1) {
                let n = &mut self.walls[gy as usize * grid.w + gx as usize];
                *n = if there { *n + 1 } else { *n - 1 };
            }
        }
    }

    fn near_wall(&self, grid: Grid, (x, y): (i32, i32), a: usize) -> bool {
        let raised = |x: i32, y: i32| grid.tile(x, y).is_some_and(|t| self.raised[t]);
        let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
        raised(x, y) || raised(nx, ny) || raised(x, ny) || raised(nx, y)
    }

    /// Dial's algorithm: like Dijkstra's, but whole numbers let it use plain lists as its queue.
    /// `cost` is that of step a from a tile, and `dearest` more than any of them.
    fn spread(
        &self,
        land: &Land,
        goal: usize,
        dearest: usize,
        cost: impl Fn(usize, usize) -> u16,
    ) -> Ways {
        let (gx, gy) = land.grid.place(goal);
        let mut ways = Ways { cost: [NO_WAY; CELLS], step: [REST; CELLS] };
        let mut lists: Vec<Vec<(u16, u16)>> = vec![vec![]; dearest];
        ways.cost[CELLS / 2] = 0;
        lists[0].push((0, (CELLS / 2) as u16));
        let (mut waiting, mut now) = (1, 0);
        while waiting > 0 {
            while let Some((so_far, cell)) = lists[now % dearest].pop() {
                waiting -= 1;
                if so_far > ways.cost[cell as usize] {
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
                    let Some(step) = from.map(|t| cost(t, a)).filter(|&s| s != NO_WAY) else {
                        continue;
                    };
                    let (k, sum) = (fy as usize * SPAN + fx as usize, so_far + step);
                    if sum < ways.cost[k] {
                        (ways.cost[k], ways.step[k]) = (sum, a as u8);
                        lists[sum as usize % dearest].push((sum, k as u16));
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
        let ways = kept[there].get_or_insert_with(|| {
            Box::new(self.spread(land, there, DEAREST, |t, a| self.steps[t][a]))
        });
        let k = (y - gy + REACH) as usize * SPAN + (x - gx + REACH) as usize;
        (ways.cost[k] != NO_WAY).then(|| (ways.cost[k] as f64 / FINE, ways.step[k]))
    }
}

impl World {
    /// What the way from here to there costs person i, in tiles of level grass, and the first step of
    /// it. Climbing counts for as long as it takes. None when there is no way, or when it is too far to
    /// tell.
    pub fn way(&self, i: usize, here: usize, there: usize) -> Option<(f64, u8)> {
        let (paths, map) = (&self.paths, &self.map);
        if paths.walls[there] == 0 {
            return paths.way(map, here, there);
        }
        let ((x, y), (gx, gy)) = (map.grid.place(here), map.grid.place(there));
        if (x - gx).abs() > REACH || (y - gy).abs() > REACH {
            return None;
        }
        let (family, home) = (self.agents.line[i], self.agents.home[i]);
        let who = Who::Kin(family, home);
        let cost = |t: usize, a: usize| {
            let place = map.grid.place(t);
            if !paths.near_wall(map.grid, place, a) {
                return paths.steps[t][a];
            }
            let to = map.grid.tile(place.0 + STEP_X[a], place.1 + STEP_Y[a]);
            let climb = match to.map_or(Step::Shut, |to| self.step_into(t, to, who)) {
                Step::Open => 0.0,
                Step::Climb(ticks) => (ticks * PACE).min(LONG_CLIMB),
                Step::Shut => return NO_WAY,
            };
            let walk = effort(map, t, to.unwrap(), a % 2 == 0);
            (FINE * (walk + climb)).round().max(1.0) as u16
        };
        let mut kept = paths.past_walls.borrow_mut();
        let fresh = || (self.tick, Box::new(paths.spread(map, there, DEAREST_CLIMB, cost)));
        let found = kept.entry((there as u32, family, home)).or_insert_with(fresh);
        if self.tick - found.0 > KEPT {
            *found = fresh();
        }
        let k = (y - gy + REACH) as usize * SPAN + (x - gx + REACH) as usize;
        let ways = &found.1;
        (ways.cost[k] != NO_WAY).then(|| (ways.cost[k] as f64 / FINE, ways.step[k]))
    }
}
