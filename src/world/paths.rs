//! The cheapest way on foot to a tile, from everywhere around it. Hills never move, so the ways to a
//! tile are worked out once, when someone first wants to go there, and kept. Near walls they are kept
//! for each set of doors that one can open, and worked out anew when a wall changes.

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
pub const NO_WAY: u16 = u16::MAX;
/// More than any step costs, and a power of two.
const DEAREST_STEP: usize = 256;
/// The same where there are walls to climb, and the most that a climb counts, in tiles of grass.
const DEAREST_CLIMB: usize = 1024;
const LONG_CLIMB: f64 = 40.0;
/// Tiles of grass that one walks in a tick.
const PACE: f64 = BASE_SPEED * SPEED[GRASS as usize];
/// Most ways near walls that are kept.
const KEPT: usize = 20_000;

/// A goal, and which of the doors around it open to whoever goes there.
type Trip = (u32, u64);

/// For each tile around a goal, what the way there costs and which step to take.
struct Ways {
    /// Up to this cost they are worked out. What costs more is not to be trusted.
    done: u16,
    cost: [u16; CELLS],
    step: [u8; CELLS],
}

thread_local! {
    /// The queue of `spread`, kept so that its lists are not made anew each time.
    static LISTS: RefCell<Vec<Vec<(u16, u16)>>> = RefCell::default();
}

pub struct Paths {
    /// What each of the eight steps from each tile costs.
    steps: Vec<[u16; AROUND]>,
    /// The least that a step costs anywhere, straight on and across a corner.
    least: [u16; 2],
    /// The same past walls and shut doors, for whoever can open none. Empty without walls.
    past: Vec<[u16; AROUND]>,
    to: RefCell<Vec<Option<Box<Ways>>>>,
    /// Is there a wall on a tile, and how many are there within reach of it?
    raised: Vec<bool>,
    walls: Vec<u16>,
    past_walls: RefCell<HashMap<Trip, Box<Known>>>,
    /// What the steps cost before anyone changed anything. Ways to goals far off go by that, so that they
    /// are the same whenever somebody first asks.
    bare: std::sync::Arc<[[u16; AROUND]]>,
    /// Ways from anywhere to a tile further off than `REACH`, for each such goal: cost and step.
    far: RefCell<HashMap<u32, FarWays>>,
}

/// What the way to a goal costs from every tile, and the first step of it.
type FarWays = Box<[(u16, u8)]>;
/// Most such goals that are kept.
const FAR_KEPT: usize = 600;

/// Ways past walls, and where the doors stand that open to whoever they are for.
struct Known {
    ways: Ways,
    doors: Vec<(i32, i32)>,
}

/// A copy finds its ways anew when it needs them: those already found hold no facts, and there are
/// many.
impl Clone for Paths {
    fn clone(&self) -> Self {
        Paths {
            steps: self.steps.clone(),
            least: self.least,
            past: self.past.clone(),
            to: RefCell::new(self.steps.iter().map(|_| None).collect()),
            raised: self.raised.clone(),
            walls: self.walls.clone(),
            past_walls: RefCell::default(),
            bare: self.bare.clone(),
            far: RefCell::default(),
        }
    }
}

/// Is a tile beside one of these doors, or in it?
fn beside(doors: &[(i32, i32)], (x, y): (i32, i32)) -> bool {
    doors.iter().any(|&(dx, dy)| (dx - x).abs() <= 1 && (dy - y).abs() <= 1)
}

impl Ways {
    /// Is it known what the way from this cell costs, or that there is none?
    fn tell(&self, cell: usize) -> bool {
        self.done == NO_WAY || self.cost[cell] <= self.done
    }

    /// What the way from a cell costs, and the first step of it.
    fn from(&self, cell: usize) -> Option<(u16, u8)> {
        (self.cost[cell] != NO_WAY).then(|| (self.cost[cell], self.step[cell]))
    }
}

/// The cell of a tile, given as tiles from the goal.
fn cell(dx: i32, dy: i32) -> usize {
    (dy + REACH) as usize * SPAN + (dx + REACH) as usize
}

/// The cost of a way in tiles of level grass, and the first step of it.
fn in_tiles((cost, step): (u16, u8)) -> (f64, u8) {
    (cost as f64 / FINE, step)
}

impl Known {
    /// The ways of this trip, looked up or worked out, so that they tell of the cell `here`.
    fn among<'a>(
        kept: &'a mut HashMap<Trip, Box<Known>>,
        trip: Trip,
        here: usize,
        doors: &[(i32, i32)],
        spread: impl Fn(Option<usize>) -> Ways,
    ) -> &'a Ways {
        let known = kept
            .entry(trip)
            .or_insert_with(|| Box::new(Known { ways: spread(Some(here)), doors: doors.to_vec() }));
        if !known.ways.tell(here) {
            known.ways = spread(None);
        }
        &known.ways
    }

    /// Do these ways still hold after the steps from tile n came to cost `new` and not `old`? They do
    /// when none of them uses a step that got dearer, and no step that got cheaper is a better one.
    fn hold(
        &self,
        grid: Grid,
        goal: usize,
        n: usize,
        old: &[u16; AROUND],
        new: &[u16; AROUND],
    ) -> bool {
        let ((x, y), (gx, gy)) = (grid.place(n), grid.place(goal));
        let cell = |x: i32, y: i32| {
            let (cx, cy) = (x - gx + REACH, y - gy + REACH);
            let inside = (0..SPAN as i32).contains(&cx) && (0..SPAN as i32).contains(&cy);
            inside.then_some(cy as usize * SPAN + cx as usize)
        };
        let Some(here) = cell(x, y) else { return true };
        if old == new {
            return true;
        }
        if beside(&self.doors, (x, y)) {
            return false;
        }
        (1..AROUND).filter(|&a| old[a] != new[a]).all(|a| {
            if new[a] > old[a] {
                return self.ways.step[here] != a as u8 || self.ways.cost[here] == NO_WAY;
            }
            let Some(there) = cell(x + STEP_X[a], y + STEP_Y[a]) else { return true };
            let way = self.ways.cost[there].saturating_add(new[a]);
            (self.ways.cost[here], self.ways.step[here]) < (way, a as u8)
                || self.ways.cost[there] == NO_WAY
        })
    }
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
    fn step(land: &Land, t: usize, a: usize) -> u16 {
        let (x, y) = land.grid.place(t);
        let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
        if a == 0 || !land.passable(x, y, nx, ny) {
            return NO_WAY;
        }
        let to = land.grid.tile(nx, ny).unwrap();
        (FINE * effort(land, t, to, a % 2 == 0)).round().max(1.0) as u16
    }

    pub fn new(land: &Land) -> Self {
        let all = |t: usize| std::array::from_fn(|a| Paths::step(land, t, a));
        let tiles = land.kind.len();
        let to = RefCell::new((0..tiles).map(|_| None).collect());
        let steps: Vec<[u16; AROUND]> = (0..tiles).map(all).collect();
        let least = Paths::least([NO_WAY; 2], &steps);
        Paths {
            bare: steps.as_slice().into(),
            steps,
            least,
            past: vec![],
            to,
            raised: vec![false; tiles],
            walls: vec![0; tiles],
            past_walls: RefCell::default(),
            far: RefCell::default(),
        }
    }

    /// The least of these costs and of those steps, straight on and across a corner.
    fn least(so_far: [u16; 2], steps: &[[u16; AROUND]]) -> [u16; 2] {
        steps.iter().fold(so_far, |[on, across], s| {
            [
                on.min(s[1]).min(s[3]).min(s[5]).min(s[7]),
                across.min(s[2]).min(s[4]).min(s[6]).min(s[8]),
            ]
        })
    }

    /// Less than this no way costs that goes past a door, or through it, over so many tiles.
    fn at_least(&self, dx: i32, dy: i32) -> u32 {
        let (dx, dy) = ((dx.abs() - 1).max(0) as u32, (dy.abs() - 1).max(0) as u32);
        let [on, across] = self.least.map(|v| v as u32);
        across.min(2 * on) * dx.min(dy) + on.min(across) * dx.abs_diff(dy)
    }

    /// Tile t has been raised or lowered, or its door has. `there`: something stands on it now.
    /// `old`: what the steps from the tiles around it cost before. Ways that this does not touch are
    /// kept.
    fn changed(&mut self, grid: Grid, t: usize, there: bool, old: &[(usize, [u16; AROUND])]) {
        let (x, y) = grid.place(t);
        let past = &self.past;
        self.past_walls.get_mut().retain(|trip, known| {
            let goal = trip.0 as usize;
            old.iter().all(|(n, old)| known.hold(grid, goal, *n, old, &past[*n]))
        });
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

    /// Trees came up on tile t, or were cut, so walking there is not what it was.
    fn soften(&mut self, land: &Land, t: usize) {
        let (x, y) = land.grid.place(t);
        for a in 0..AROUND {
            let Some(n) = land.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            self.steps[n] = std::array::from_fn(|a| Paths::step(land, n, a));
            self.least = Paths::least(self.least, &self.steps[n..=n]);
        }
        let kept = self.to.get_mut();
        for gy in (y - REACH).max(0)..=(y + REACH).min(land.grid.h as i32 - 1) {
            for gx in (x - REACH).max(0)..=(x + REACH).min(land.grid.w as i32 - 1) {
                kept[gy as usize * land.grid.w + gx as usize] = None;
            }
        }
    }

    /// Dial's algorithm: like Dijkstra's, but whole numbers let it use plain lists as its queue.
    /// `cost` is that of step a from a tile, which it is told by number and by place. No step may cost
    /// as much as `DEAREST`, a power of two. Most ways are short, so the first time it goes little
    /// further than the cell of who asks, `asks`. The next time it goes all around.
    fn spread<const DEAREST: usize>(
        &self,
        land: &Land,
        goal: usize,
        asks: Option<usize>,
        cost: impl Fn(usize, (i32, i32), usize) -> u16,
    ) -> Ways {
        let (gx, gy) = land.grid.place(goal);
        let mut ways = Ways { done: NO_WAY, cost: [NO_WAY; CELLS], step: [REST; CELLS] };
        // The part of the square around the goal that is on the map.
        let within =
            |g: i32, end: usize| (REACH - g).max(0)..(end as i32 - g + REACH).min(SPAN as i32);
        let (across, down) = (within(gx, land.grid.w), within(gy, land.grid.h));
        let corner = (gy - REACH) as isize * land.grid.w as isize + (gx - REACH) as isize;
        let mut lists = LISTS.take();
        lists.resize(lists.len().max(DEAREST), vec![]);
        ways.cost[CELLS / 2] = 0;
        lists[0].push((0, (CELLS / 2) as u16));
        let (mut waiting, mut now) = (1, 0);
        while waiting > 0 && now <= ways.done as usize {
            while let Some((so_far, cell)) = lists[now % DEAREST].pop() {
                waiting -= 1;
                if so_far > ways.cost[cell as usize] {
                    continue;
                }
                if asks == Some(cell as usize) {
                    ways.done = so_far.saturating_add(so_far / 2);
                }
                let (cx, cy) = ((cell as usize % SPAN) as i32, (cell as usize / SPAN) as i32);
                for a in 1..AROUND {
                    // Backwards: from where does step a lead here?
                    let (fx, fy) = (cx - STEP_X[a], cy - STEP_Y[a]);
                    if !across.contains(&fx) || !down.contains(&fy) {
                        continue;
                    }
                    let from = corner + fy as isize * land.grid.w as isize + fx as isize;
                    let step = cost(from as usize, (gx - REACH + fx, gy - REACH + fy), a);
                    if step == NO_WAY {
                        continue;
                    }
                    let (k, sum) = (fy as usize * SPAN + fx as usize, so_far + step);
                    if sum == ways.cost[k] && DEAREST == DEAREST_CLIMB {
                        // One of two ways alike, whichever was found first.
                        ways.step[k] = ways.step[k].min(a as u8);
                    }
                    if sum < ways.cost[k] {
                        (ways.cost[k], ways.step[k]) = (sum, a as u8);
                        lists[sum as usize % DEAREST].push((sum, k as u16));
                        waiting += 1;
                    }
                }
            }
            now += 1;
        }
        if waiting > 0 {
            lists.iter_mut().for_each(Vec::clear);
        }
        LISTS.set(lists);
        ways
    }

    /// The way to a tile far off, as the land lies. Walls count only when one comes near.
    fn far_way(&self, land: &Land, here: usize, there: usize) -> Option<(f64, u8)> {
        let mut kept = self.far.borrow_mut();
        if kept.len() > FAR_KEPT {
            kept.clear();
        }
        let ways = kept.entry(there as u32).or_insert_with(|| self.spread_far(land, there));
        Some(ways[here]).filter(|w| w.0 != NO_WAY).map(in_tiles)
    }

    fn spread_far(&self, land: &Land, goal: usize) -> FarWays {
        let mut ways = vec![(NO_WAY, 0); land.kind.len()].into_boxed_slice();
        let mut next = std::collections::BinaryHeap::from([std::cmp::Reverse((0u16, goal as u32))]);
        ways[goal].0 = 0;
        while let Some(std::cmp::Reverse((cost, t))) = next.pop() {
            if cost > ways[t as usize].0 {
                continue;
            }
            let (x, y) = land.grid.place(t as usize);
            for a in 1..AROUND {
                // From the tile that step a leads out of.
                let Some(from) = land.grid.tile(x - STEP_X[a], y - STEP_Y[a]) else { continue };
                let step = self.bare[from][a];
                if step == NO_WAY || cost as u32 + step as u32 >= NO_WAY as u32 {
                    continue;
                }
                let all = cost + step;
                if (all, a as u8) < ways[from] {
                    let better = all < ways[from].0;
                    ways[from] = (all, a as u8);
                    if better {
                        next.push(std::cmp::Reverse((all, from as u32)));
                    }
                }
            }
        }
        ways
    }

    /// What the way from here to there costs, in tiles of level grass, and the first step of it.
    /// None when there is no way.
    pub fn way(&self, land: &Land, here: usize, there: usize) -> Option<(f64, u8)> {
        let ((x, y), (gx, gy)) = (land.grid.place(here), land.grid.place(there));
        if (x - gx).abs() > REACH || (y - gy).abs() > REACH {
            return self.far_way(land, here, there);
        }
        let mut kept = self.to.borrow_mut();
        let here = cell(x - gx, y - gy);
        let spread = |asks| {
            Box::new(self.spread::<DEAREST_STEP>(land, there, asks, |t, _, a| self.steps[t][a]))
        };
        let ways = kept[there].get_or_insert_with(|| spread(Some(here)));
        if !ways.tell(here) {
            *ways = spread(None);
        }
        ways.from(here).map(in_tiles)
    }
}

impl World {
    /// What step a from tile t costs `who`, climbing included.
    pub fn step_cost(&self, t: usize, a: usize, who: Who) -> u16 {
        let (x, y) = self.map.grid.place(t);
        let Some(to) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { return NO_WAY };
        let climb = match self.step_into(t, to, who) {
            Step::Open => 0.0,
            Step::Climb(ticks) => (ticks * PACE).min(LONG_CLIMB),
            Step::Shut => return NO_WAY,
        };
        (FINE * (effort(&self.map, t, to, a % 2 == 0) + climb)).round().max(1.0) as u16
    }

    /// The ways around tile t have to be worked out anew, because something was raised or lowered
    /// there, or a door gave way.
    pub(super) fn find_ways_past(&mut self, t: usize) {
        if self.paths.past.is_empty() {
            self.paths.past = self.paths.steps.clone();
        }
        let (x, y) = self.map.grid.place(t);
        let mut old = vec![];
        for a in 0..AROUND {
            let Some(n) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            old.push((n, self.paths.past[n]));
            let nobody = Who::Kin(-2, -2);
            let new = |a: usize| if a == 0 { NO_WAY } else { self.step_cost(n, a, nobody) };
            let costs = std::array::from_fn(new);
            self.paths.past[n] = costs;
        }
        self.paths.changed(self.map.grid, t, self.tiles.work[t] >= 0, &old);
    }

    /// Finds all ways anew, because the ground has changed.
    pub(super) fn soften_ways(&mut self, t: usize) {
        self.paths.soften(&self.map, t);
        if !self.paths.past.is_empty() {
            self.find_ways_past(t);
        }
    }

    pub(super) fn renew_ways(&mut self) {
        self.paths = Paths::new(&self.map);
        for t in 0..self.tiles.work.len() {
            if self.tiles.work[t] >= 0 {
                self.find_ways_past(t);
            }
        }
    }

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
            return paths.far_way(map, here, there);
        }
        let mut kept = paths.past_walls.borrow_mut();
        if kept.len() > KEPT {
            kept.clear();
        }
        // The way that a stranger would take, which holds for all.
        let here = cell(x - gx, y - gy);
        let open = |t: usize, _: (i32, i32), a: usize| paths.past[t][a];
        let known = Known::among(&mut kept, (there as u32, 0), here, &[], |asks| {
            paths.spread::<DEAREST_CLIMB>(map, there, asks, open)
        });
        let open = known.from(here);
        let who = Who::Kin(self.agents.line[i], self.agents.home[i]);
        let (mut keys, mut mine, mut shorter) = (0, vec![], false);
        for k in (0..self.works.len()).filter(|&k| self.works.gate[k]) {
            if self.works.door[k] <= 0.0 || !self.knows_latch(who, k) {
                continue;
            }
            let (dx, dy) = map.grid.place(self.works.tile[k] as usize);
            if (dx - gx).abs() <= REACH && (dy - gy).abs() <= REACH {
                keys ^= (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(k as u32);
                mine.push((dx, dy));
                let through = paths.at_least(dx - x, dy - y) + paths.at_least(dx - gx, dy - gy);
                shorter |= open.is_none_or(|(cost, _)| through <= cost as u32);
            }
        }
        if !shorter {
            return open.map(in_tiles);
        }
        // Only a step into, out of or past a door of one's own is other than for a stranger.
        let cost = |t: usize, at: (i32, i32), a: usize| {
            if beside(&mine, at) {
                self.step_cost(t, a, who)
            } else {
                paths.past[t][a]
            }
        };
        let known = Known::among(&mut kept, (there as u32, keys), here, &mine, |asks| {
            paths.spread::<DEAREST_CLIMB>(map, there, asks, cost)
        });
        known.from(here).map(in_tiles)
    }
}
