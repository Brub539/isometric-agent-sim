//! The cheapest way on foot to a tile, from everywhere around it. Hills never move, so the ways to a
//! tile are worked out once, when someone first wants to go there, and kept. Near walls they are kept
//! for each set of doors that one can open, and worked out anew when a wall changes.

use std::cell::RefCell;
use std::collections::HashMap;

use super::passage::{Step, Who};
use super::terrain::{Grid, Land};
use crate::agent::swimming::dares;
use crate::constants::*;
use crate::simulation::World;

/// Tiles around the goal that are looked at: a little more than one can see.
const REACH: i32 = 10;
const SPAN: usize = 2 * REACH as usize + 1;
/// The same with a margin all around, from where nobody comes, so that nothing has to be asked about
/// the edge.
const WIDE: usize = SPAN + 2;
const MIDDLE: usize = WIDE * WIDE / 2;
/// Costs are kept as whole numbers, so many to a tile of level grass.
const FINE: f64 = 16.0;
pub const NO_WAY: u16 = u16::MAX;
/// More than any step costs, climbing included, and a power of two.
const DEAREST: usize = 1024;
/// The most that a climb counts, in tiles of grass.
const LONG_CLIMB: f64 = 40.0;
/// And what a jump that hurts counts: nobody does that who can go another way.
const JUMPS: f64 = 52.0;
/// Tiles of grass that one walks in a tick.
const PACE: f64 = BASE_SPEED * SPEED[GRASS as usize];
/// Most ways near walls that are kept.
const KEPT: usize = 20_000;

/// What each of the eight steps costs: from a tile (`steps`), or onto it (`onto`).
type Costs = [u16; AROUND];

/// For each tile around a goal, what the way there costs and which step to take. Up to the cost `done`
/// they are worked out. What costs more is not to be trusted yet.
struct Ways {
    done: u16,
    cost: [u16; WIDE * WIDE],
    step: [u8; WIDE * WIDE],
}

/// What `Ways` are worked out with, kept so that it is not made anew each time.
struct Desk {
    /// The first of those who wait at each cost, and whether there is one.
    first: [u16; DEAREST],
    some: [u64; DEAREST / 64],
    /// Everyone who waits: the cell, and who waits behind it.
    line: Vec<(u16, u16)>,
    /// What the steps onto each cell cost.
    onto: [Costs; WIDE * WIDE],
}

const NOBODY: u16 = u16::MAX;

impl Desk {
    fn new() -> Self {
        Desk {
            first: [NOBODY; DEAREST],
            some: [0; DEAREST / 64],
            line: vec![],
            onto: [[NO_WAY; AROUND]; WIDE * WIDE],
        }
    }

    fn wait(&mut self, cost: u16, cell: usize) {
        let at = cost as usize % DEAREST;
        self.line.push((cell as u16, self.first[at]));
        self.first[at] = (self.line.len() - 1) as u16;
        self.some[at / 64] |= 1 << (at % 64);
    }

    /// Whoever came last to wait at this cost.
    fn next(&mut self, cost: usize) -> Option<usize> {
        let at = cost % DEAREST;
        let (cell, behind) = *self.line.get(self.first[at] as usize)?;
        self.first[at] = behind;
        if behind == NOBODY {
            self.some[at / 64] &= !(1 << (at % 64));
        }
        Some(cell as usize)
    }

    /// The least cost from this one on at which somebody waits. Nobody waits as much as DEAREST later.
    fn from(&self, cost: usize) -> Option<usize> {
        let (at, words) = (cost % DEAREST, DEAREST / 64);
        let ahead = self.some[at / 64] >> (at % 64);
        if ahead != 0 {
            return Some(cost + ahead.trailing_zeros() as usize);
        }
        (1..=words).find_map(|k| {
            let bits = self.some[(at / 64 + k) % words];
            let on = 64 * k + bits.trailing_zeros() as usize - at % 64;
            (bits != 0).then_some(cost + on)
        })
    }

    fn clear(&mut self) {
        if self.some != [0; DEAREST / 64] {
            self.first.fill(NOBODY);
            self.some.fill(0);
        }
        self.line.clear();
    }

    /// Lays out what the steps onto each tile around the goal cost.
    fn lay_out(&mut self, grid: Grid, goal: usize, onto: &[Costs]) {
        let (gx, gy) = grid.place(goal);
        self.onto.fill([NO_WAY; AROUND]);
        let (from, to) = ((gx - REACH).max(0), (gx + REACH).min(grid.w as i32 - 1));
        let wide = (to - from + 1) as usize;
        for y in (gy - REACH).max(0)..=(gy + REACH).min(grid.h as i32 - 1) {
            let (row, at) = (y as usize * grid.w + from as usize, cell(from - gx, y - gy));
            self.onto[at..at + wide].copy_from_slice(&onto[row..row + wide]);
        }
    }
}

thread_local! {
    /// Who waits at which cost, on the way to a goal far off.
    static LISTS: RefCell<Vec<Vec<u32>>> = const { RefCell::new(vec![]) };
    static DESK: RefCell<Box<Desk>> = RefCell::new(Box::new(Desk::new()));
}

pub struct Paths {
    /// What each of the eight steps from each tile costs, and onto each tile.
    steps: Vec<Costs>,
    onto: Vec<Costs>,
    /// The least that a step costs anywhere, straight on and across a corner.
    least: [u16; 2],
    /// The same past walls and shut doors, for whoever can open none. Empty without walls.
    past: Vec<Costs>,
    past_onto: Vec<Costs>,
    to: RefCell<Vec<Option<Box<Ways>>>>,
    /// Is there a wall on a tile, and how many are there within reach of it?
    raised: Vec<bool>,
    walls: Vec<u16>,
    past_walls: RefCell<Past>,
    /// The doors that somebody can open, and where they are.
    doors: Vec<(u32, i32, i32)>,
    /// What the steps onto each tile cost before anyone changed anything. Ways to goals far off go by
    /// that, so that they are the same whenever somebody first asks.
    bare: std::sync::Arc<[Costs]>,
    /// Ways from anywhere to a tile further off than `REACH`, for each such goal.
    far: RefCell<HashMap<u32, FarWays>>,
}

/// What the way to a goal costs from every tile, and the first step of it: as far as they have been
/// worked out, which is up to the cost `done`.
struct FarWays {
    done: u16,
    ways: Box<[(u16, u8)]>,
}
/// Most tiles of such ways that are kept, over all goals: 600 of them on a map of 128 by 128.
const FAR_KEPT: usize = 600 * 128 * 128;

/// The ways to each tile near walls: for strangers first, then for each set of doors.
#[derive(Default)]
struct Past {
    to: Vec<Vec<(u64, Box<Known>)>>,
    count: usize,
}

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
            onto: self.onto.clone(),
            least: self.least,
            past: self.past.clone(),
            past_onto: self.past_onto.clone(),
            to: RefCell::new(self.steps.iter().map(|_| None).collect()),
            raised: self.raised.clone(),
            walls: self.walls.clone(),
            past_walls: RefCell::default(),
            doors: self.doors.clone(),
            bare: self.bare.clone(),
            far: RefCell::default(),
        }
    }
}

/// Is a tile beside one of these doors, or in it?
fn beside(doors: &[(i32, i32)], (x, y): (i32, i32)) -> bool {
    doors.iter().any(|&(dx, dy)| (dx - x).abs() <= 1 && (dy - y).abs() <= 1)
}

/// How far the cell lies from which each step leads to this one.
const BACK: [usize; AROUND] = {
    let (mut back, mut a) = ([0; AROUND], 0);
    while a < AROUND {
        back[a] = (WIDE as i32 * STEP_Y[a] + STEP_X[a]) as usize;
        a += 1;
    }
    back
};

impl Ways {
    fn new() -> Self {
        let mut ways = Ways { done: 0, cost: [0; WIDE * WIDE], step: [REST; WIDE * WIDE] };
        // Nothing is cheaper than nothing, so nobody ever comes from the margin.
        for row in ways.cost.chunks_exact_mut(WIDE).skip(1).take(SPAN) {
            row[1..=SPAN].fill(NO_WAY);
        }
        ways.cost[MIDDLE] = 0;
        ways
    }

    /// Is it known what the way from this cell costs, or that there is none?
    fn tell(&self, cell: usize) -> bool {
        self.done == NO_WAY || self.cost[cell] <= self.done
    }

    /// What the way from a cell costs, and the first step of it.
    fn from(&self, cell: usize) -> Option<(u16, u8)> {
        (self.cost[cell] != NO_WAY).then(|| (self.cost[cell], self.step[cell]))
    }

    /// Dial's algorithm: like Dijkstra's, but whole numbers let it use plain lists as its queue. It goes on
    /// from what is known already, and little further than the cell of who asks, since most ways are short.
    /// `alike`: of two ways that cost the same the step with the lower number is taken, so that it doesn't
    /// matter how far it went before; else whichever was found first.
    fn spread(&mut self, desk: &mut Desk, asks: usize, alike: bool) {
        let known = self.done;
        let mut now = 0;
        if known == 0 {
            desk.wait(0, MIDDLE);
        } else {
            now = known as usize + 1;
            let inside = |row: usize| row * WIDE + 1..=row * WIDE + SPAN;
            for cell in (1..=SPAN).flat_map(inside) {
                if self.cost[cell] > known {
                    self.cost[cell] = NO_WAY;
                }
            }
            for cell in (1..=SPAN).flat_map(inside) {
                if self.cost[cell] <= known {
                    self.come_to(desk, cell, alike);
                }
            }
        }
        self.done = NO_WAY;
        while let Some(cost) = desk.from(now).filter(|&cost| cost <= self.done as usize) {
            now = cost;
            while let Some(cell) = desk.next(now) {
                if now > self.cost[cell] as usize {
                    continue;
                }
                if asks == cell {
                    let far = now as u16;
                    self.done = far.saturating_add(far / 2).max(1);
                }
                self.come_to(desk, cell, alike);
            }
            now += 1;
        }
        desk.clear();
    }

    /// From where does a step lead to this cell, and is that the best way from there so far?
    #[inline]
    fn come_to(&mut self, desk: &mut Desk, cell: usize, alike: bool) {
        let (now, onto) = (self.cost[cell], desk.onto[cell]);
        for a in 1..AROUND {
            let from = cell.wrapping_sub(BACK[a]);
            let sum = now.saturating_add(onto[a]);
            let cost = self.cost[from];
            if sum > cost || sum == NO_WAY {
                continue;
            }
            if sum < cost {
                (self.cost[from], self.step[from]) = (sum, a as u8);
                desk.wait(sum, from);
            } else if alike {
                self.step[from] = self.step[from].min(a as u8);
            }
        }
    }
}

/// The cell of a tile, given as tiles from the goal.
fn cell(dx: i32, dy: i32) -> usize {
    (dy + REACH + 1) as usize * WIDE + (dx + REACH + 1) as usize
}

/// The cost of a way in tiles of level grass, and the first step of it.
fn in_tiles((cost, step): (u16, u8)) -> (f64, u8) {
    (cost as f64 / FINE, step)
}

impl Known {
    /// Up to which cost these ways still hold after the steps from tile n came to cost `new` and not `old`:
    /// up to the first that uses a step that got dearer, or that a cheaper one makes better.
    fn hold(&self, grid: Grid, goal: usize, n: usize, old: &Costs, new: &Costs) -> u16 {
        let ((x, y), (gx, gy)) = (grid.place(n), grid.place(goal));
        let at = |x: i32, y: i32| {
            let inside = (x - gx).abs() <= REACH && (y - gy).abs() <= REACH;
            inside.then(|| cell(x - gx, y - gy))
        };
        let Some(here) = at(x, y) else { return NO_WAY };
        let own = beside(&self.doors, (x, y));
        let Ways { done, cost, step } = &self.ways;
        if !own && cost[here] > *done && old.iter().zip(new).all(|(old, new)| new >= old) {
            return NO_WAY;
        }
        let changed = (1..AROUND).filter(|&a| own || old[a] != new[a]);
        let limit = changed.map(|a| {
            let there = at(x + STEP_X[a], y + STEP_Y[a]).map_or(NO_WAY, |there| cost[there]);
            if own {
                return there;
            }
            let way = there.saturating_add(new[a]);
            if new[a] > old[a] && step[here] == a as u8 {
                cost[here] - 1
            } else if new[a] < old[a] && (way, a as u8) < (cost[here], step[here]) {
                way - 1
            } else {
                NO_WAY
            }
        });
        limit.min().unwrap_or(NO_WAY)
    }
}

/// What a step of so many half levels makes of the cost of a tile, if a whole one up makes it `uphill`.
#[inline]
pub fn slope(rise: i32, uphill: f64) -> f64 {
    match rise {
        2 => uphill,
        1 => 0.5 + 0.5 * uphill,
        -1 => 0.5 + 0.5 * DOWNHILL,
        -2 => DOWNHILL,
        _ => 1.0,
    }
}

/// What it costs beyond that to climb, or to jump, in tiles of level grass. None where there is no way.
fn over(step: Step) -> Option<f64> {
    match step {
        Step::Open => Some(0.0),
        Step::Climb(ticks) => Some((ticks * PACE).min(LONG_CLIMB)),
        Step::Drop(_) => Some(JUMPS),
        Step::Shut => None,
    }
}

/// What a step costs in time and effort, next to one tile of level grass.
pub fn effort(land: &Land, from: usize, to: usize, diagonal: bool) -> f64 {
    let kind = land.footing_kind(from) as usize;
    let hill = slope(land.lies(to) - land.lies(from), UPHILL);
    let time = SPEED[GRASS as usize] / SPEED[kind];
    let far = if diagonal { std::f64::consts::SQRT_2 } else { 1.0 };
    0.5 * far * (time + EFFORT[kind] / EFFORT[GRASS as usize] * hill)
}

impl Paths {
    fn step(land: &Land, t: usize, a: usize) -> u16 {
        let (x, y) = land.grid.place(t);
        let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
        let Some(to) = land.grid.tile(nx, ny).filter(|_| a > 0) else { return NO_WAY };
        let Some(over) = over(land.step(t, to)) else { return NO_WAY };
        let Some(swim) = dares(land, t, to) else { return NO_WAY };
        (FINE * (effort(land, t, to, a % 2 == 0) + over + swim)).round().max(1.0) as u16
    }

    pub fn new(land: &Land) -> Self {
        let all = |t: usize| std::array::from_fn(|a| Paths::step(land, t, a));
        let tiles = land.kind.len();
        let to = RefCell::new((0..tiles).map(|_| None).collect());
        let steps: Vec<Costs> = (0..tiles).map(all).collect();
        let least = Paths::least([NO_WAY; 2], &steps);
        let onto = Paths::turned(land.grid, &steps);
        Paths {
            bare: onto.as_slice().into(),
            onto,
            steps,
            least,
            past: vec![],
            past_onto: vec![],
            to,
            raised: vec![false; tiles],
            walls: vec![0; tiles],
            past_walls: RefCell::default(),
            doors: vec![],
            far: RefCell::default(),
        }
    }

    /// What the steps onto each tile cost, from what those from each cost.
    fn turned(grid: Grid, steps: &[Costs]) -> Vec<Costs> {
        let mut onto = vec![[NO_WAY; AROUND]; steps.len()];
        (0..steps.len()).for_each(|t| Paths::turn(grid, &mut onto, t, &steps[t]));
        onto
    }

    fn turn(grid: Grid, onto: &mut [Costs], t: usize, steps: &Costs) {
        let (x, y) = grid.place(t);
        for a in 1..AROUND {
            if let Some(n) = grid.tile(x + STEP_X[a], y + STEP_Y[a]) {
                onto[n][a] = steps[a];
            }
        }
    }

    /// The least of these costs and of those steps, straight on and across a corner.
    fn least(so_far: [u16; 2], steps: &[Costs]) -> [u16; 2] {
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
    fn changed(&mut self, grid: Grid, t: usize, there: bool, old: &[(usize, Costs)]) {
        let (x, y) = grid.place(t);
        let (past, kept) = (&self.past, self.past_walls.get_mut());
        let across = (x - REACH - 1).max(0)..=(x + REACH + 1).min(grid.w as i32 - 1);
        for gy in (y - REACH - 1).max(0)..=(y + REACH + 1).min(grid.h as i32 - 1) {
            for goal in across.clone().map(|gx| gy as usize * grid.w + gx as usize) {
                let Some(ways) = kept.to.get_mut(goal).filter(|ways| !ways.is_empty()) else {
                    continue;
                };
                let before = ways.len();
                ways.retain_mut(|(_, known)| {
                    let hold =
                        old.iter().map(|(n, old)| known.hold(grid, goal, *n, old, &past[*n]));
                    known.ways.done = hold.min().unwrap_or(NO_WAY).min(known.ways.done);
                    known.ways.done > 0
                });
                kept.count -= before - ways.len();
            }
        }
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
            Paths::turn(land.grid, &mut self.onto, n, &self.steps[n]);
            self.least = Paths::least(self.least, &self.steps[n..=n]);
        }
        let kept = self.to.get_mut();
        for gy in (y - REACH).max(0)..=(y + REACH).min(land.grid.h as i32 - 1) {
            for gx in (x - REACH).max(0)..=(x + REACH).min(land.grid.w as i32 - 1) {
                kept[gy as usize * land.grid.w + gx as usize] = None;
            }
        }
    }

    /// The way to a tile far off, as the land lies. Walls count only when one comes near.
    fn far_way(&self, land: &Land, here: usize, there: usize) -> Option<(f64, u8)> {
        let mut kept = self.far.borrow_mut();
        if kept.len() * land.kind.len() > FAR_KEPT {
            kept.clear();
        }
        let far = kept.entry(there as u32).or_insert_with(|| {
            let mut ways = vec![(NO_WAY, 0); land.kind.len()].into_boxed_slice();
            ways[there].0 = 0;
            FarWays { done: 0, ways }
        });
        if far.done != NO_WAY && (far.done == 0 || far.ways[here].0 > far.done) {
            self.spread_far(land.grid, far, here);
        }
        Some(far.ways[here]).filter(|w| w.0 != NO_WAY).map(in_tiles)
    }

    /// Goes on from where it was, a little further than to the tile of who asks. Of two ways that cost the
    /// same the step with the lower number is taken, so it doesn't matter who asks first.
    fn spread_far(&self, grid: Grid, far: &mut FarWays, here: usize) {
        let FarWays { done, ways } = far;
        let mut lists = LISTS.take();
        lists.resize(DEAREST, vec![]);
        let from = if *done == 0 { 0 } else { *done + 1 };
        let mut waiting = 0;
        for (t, _) in ways.iter().enumerate().filter(|(_, w)| (from..NO_WAY).contains(&w.0)) {
            lists[ways[t].0 as usize % DEAREST].push(t as u32);
            waiting += 1;
        }
        *done = NO_WAY;
        let mut now = from;
        while waiting > 0 && now <= *done {
            let mut some = std::mem::take(&mut lists[now as usize % DEAREST]);
            waiting -= some.len();
            for t in some.drain(..).map(|t| t as usize) {
                if ways[t].0 != now {
                    continue;
                }
                if t == here {
                    *done = now.saturating_add(now / 2).min(NO_WAY - 1).max(1);
                }
                for (a, &step) in self.bare[t].iter().enumerate() {
                    let sum = now.saturating_add(step);
                    if sum == NO_WAY {
                        continue;
                    }
                    // The tile that step a leads out of.
                    let back = STEP_Y[a] as isize * grid.w as isize + STEP_X[a] as isize;
                    let known = &mut ways[t.wrapping_add_signed(-back)];
                    if sum < known.0 {
                        lists[sum as usize % DEAREST].push(t.wrapping_add_signed(-back) as u32);
                        waiting += 1;
                    }
                    *known = (*known).min((sum, a as u8));
                }
            }
            lists[now as usize % DEAREST] = some;
            now += 1;
        }
        lists.iter_mut().for_each(Vec::clear);
        LISTS.set(lists);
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
        let ways = kept[there].get_or_insert_with(|| Box::new(Ways::new()));
        if ways.done == 0 || !ways.tell(here) {
            DESK.with_borrow_mut(|desk| {
                desk.lay_out(land.grid, there, &self.onto);
                **ways = Ways::new();
                ways.spread(desk, here, false);
            });
        }
        ways.from(here).map(in_tiles)
    }
}

impl World {
    /// What step a from tile t costs `who`, climbing included.
    pub fn step_cost(&self, t: usize, a: usize, who: Who) -> u16 {
        let (x, y) = self.map.grid.place(t);
        let Some(to) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { return NO_WAY };
        let Some(over) = over(self.step_into(t, to, who)) else { return NO_WAY };
        let Some(swim) = dares(&self.map, t, to) else { return NO_WAY };
        (FINE * (effort(&self.map, t, to, a % 2 == 0) + over + swim)).round().max(1.0) as u16
    }

    /// The ways around tile t have to be worked out anew, because something was raised or lowered
    /// there, or a door gave way.
    pub(super) fn find_ways_past(&mut self, t: usize) {
        if self.paths.past.is_empty() {
            self.paths.past = self.paths.steps.clone();
            self.paths.past_onto = self.paths.onto.clone();
        }
        let (x, y) = self.map.grid.place(t);
        let mut old = vec![];
        for a in 0..AROUND {
            let Some(n) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            let before = self.paths.past[n];
            let nobody = Who::Kin(-2, -2, -2);
            let new = |a: usize| if a == 0 { NO_WAY } else { self.step_cost(n, a, nobody) };
            let costs = std::array::from_fn(new);
            if costs == before {
                continue;
            }
            old.push((n, before));
            self.paths.past[n] = costs;
            Paths::turn(self.map.grid, &mut self.paths.past_onto, n, &costs);
        }
        let gates = (0..self.works.len()).filter(|&k| self.works.gate[k]);
        let places = gates.map(|k| (k, self.map.grid.place(self.works.tile[k] as usize)));
        self.paths.doors = places.map(|(k, (x, y))| (k as u32, x, y)).collect();
        let there = self.tiles.work[t] >= 0 || self.closed_site(t);
        self.paths.changed(self.map.grid, t, there, &old);
    }

    /// Tile t is higher or lower now, or it has become water, dry land or a floor. That changes the ways to
    /// goals far off too.
    pub(super) fn move_ways(&mut self, t: usize) {
        self.soften_ways(t);
        let paths = &mut self.paths;
        let bare = std::sync::Arc::make_mut(&mut paths.bare);
        let (x, y) = self.map.grid.place(t);
        for (dx, dy) in (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))) {
            if let Some(n) = self.map.grid.tile(x + dx, y + dy) {
                bare[n] = paths.onto[n];
            }
        }
        paths.far.get_mut().clear();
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
            if self.tiles.work[t] >= 0 || self.closed_site(t) {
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
        if kept.count > KEPT {
            *kept = Past::default();
        }
        kept.to.resize_with(map.kind.len(), Vec::new);
        let Past { to, count } = &mut *kept;
        let kept = &mut to[there];
        // The way that a stranger would take, which holds for all.
        let here = cell(x - gx, y - gy);
        let before = kept.len();
        let open = self.known(kept, (there, 0), here, &[], None).from(here);
        // Without walls around the centers it is as it was before: nobody knew of a gate of the village from afar.
        let of = if self.has_rings { self.agents.village[i] } else { -2 };
        let who = Who::Kin(self.agents.line[i], self.agents.home[i], of);
        let (mut keys, mut mine, mut shorter) = (0, vec![], false);
        for &(k, dx, dy) in &paths.doors {
            if (dx - gx).abs() > REACH || (dy - gy).abs() > REACH {
                continue;
            }
            let k = k as usize;
            if self.works.door[k] <= 0.0 || !self.knows_latch(who, k) {
                continue;
            }
            keys ^= (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(k as u32);
            mine.push((dx, dy));
            let through = paths.at_least(dx - x, dy - y) + paths.at_least(dx - gx, dy - gy);
            shorter |= open.is_none_or(|(cost, _)| through <= cost as u32);
        }
        if !shorter {
            *count += kept.len() - before;
            return open.map(in_tiles);
        }
        let way = self.known(kept, (there, keys), here, &mine, Some(who)).from(here);
        *count += kept.len() - before;
        way.map(in_tiles)
    }

    /// The ways of this trip, looked up or worked out, so that they tell of the cell `here`. `who` can
    /// open these doors.
    fn known<'a>(
        &self,
        kept: &'a mut Vec<(u64, Box<Known>)>,
        (there, keys): (usize, u64),
        here: usize,
        doors: &[(i32, i32)],
        who: Option<Who>,
    ) -> &'a Ways {
        let at = kept.iter().position(|(k, _)| *k == keys).unwrap_or_else(|| {
            kept.push((keys, Box::new(Known { ways: Ways::new(), doors: doors.to_vec() })));
            kept.len() - 1
        });
        let ways = &mut kept[at].1.ways;
        if ways.done == 0 || !ways.tell(here) {
            DESK.with_borrow_mut(|desk| {
                desk.lay_out(self.map.grid, there, &self.paths.past_onto);
                if let Some(who) = who {
                    self.open_doors(desk, there, doors, who);
                }
                ways.spread(desk, here, true);
            });
        }
        ways
    }

    /// Only a step into, out of or past a door of one's own is other than for a stranger.
    fn open_doors(&self, desk: &mut Desk, there: usize, doors: &[(i32, i32)], who: Who) {
        let (grid, (gx, gy)) = (self.map.grid, self.map.grid.place(there));
        for &(dx, dy) in doors {
            for (x, y) in (0..AROUND).map(|a| (dx + STEP_X[a], dy + STEP_Y[a])) {
                let Some(t) = grid.tile(x, y) else { continue };
                for a in 1..AROUND {
                    let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
                    if (nx - gx).abs() <= REACH && (ny - gy).abs() <= REACH {
                        if grid.tile(nx, ny).is_some() {
                            desk.onto[cell(nx - gx, ny - gy)][a] = self.step_cost(t, a, who);
                        }
                    }
                }
            }
        }
    }
}
