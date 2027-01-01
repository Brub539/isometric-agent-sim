//! Where one can sail: which waters hang together, how far each tile of them is from land, where one can go
//! ashore, and the shortest ways over them. A larger map needs nothing else: whatever is open water at one level
//! is found here.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::constants::*;
use crate::simulation::World;

/// Ways to so many waters are kept.
const KEPT: usize = 128;
/// More than any step costs.
const HEAPS: usize = 32;
/// Tiles between two of the shores of a water that somebody with a boat may think of, and the most of them.
const PORTS_APART: i32 = 9;
const PORTS: usize = 64;
/// The cost of a tile straight on and across a corner, and what keeping close to the shore adds.
const STRAIGHT: u16 = 10;
const ACROSS: u16 = 14;
const HUGS: u16 = 5;
pub const NO_WATER: u16 = u16::MAX;
/// Tiles from the shore that are counted.
const FAR_OUT: u8 = 12;
/// Hulls so long need water that is two tiles wide.
pub const BROAD: f64 = 4.0;

/// A dry tile and the water beside it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Landing {
    pub land: u32,
    pub water: u32,
}

#[derive(Default)]
pub struct Shores {
    /// Which water each tile belongs to, or -1 where nobody can sail, and how many tiles each has.
    pub basin: Vec<i32>,
    pub size: Vec<u32>,
    /// A number made of all tiles of each water: another one when any of them changes.
    print: Vec<u64>,
    /// Tiles from the nearest shore, up to FAR_OUT, and 0 on land.
    pub out: Vec<u8>,
    /// Where one can go ashore from each water.
    pub landings: Vec<Vec<Landing>>,
    /// Some of them, well apart: those that people think of when they have a boat.
    pub ports: Vec<Vec<Landing>>,
    /// The nearest landing to each tile, of any water, and how far that is, squared; NO_WATER beyond SEES_BOATS.
    near: Vec<(u16, Landing)>,
    /// Is there room for a long hull?
    broad: Vec<bool>,
    ways: RefCell<HashMap<(u32, bool), std::sync::Arc<[u16]>>>,
    /// Some water has come or gone since.
    pub(crate) stale: bool,
}

/// A copy finds its ways anew when it needs them.
impl Clone for Shores {
    fn clone(&self) -> Self {
        Shores {
            basin: self.basin.clone(),
            size: self.size.clone(),
            print: self.print.clone(),
            out: self.out.clone(),
            landings: self.landings.clone(),
            ports: self.ports.clone(),
            near: self.near.clone(),
            broad: self.broad.clone(),
            ways: RefCell::default(),
            stale: self.stale,
        }
    }
}

impl World {
    /// Does tile t carry a boat?
    pub fn floats(&self, t: usize) -> bool {
        self.swims(t) && !self.is_flooded(t) && self.tiles.work[t] < 0 && self.tiles.home[t] < 0
    }

    /// Looks for all waters and shores anew.
    pub fn find_shores(&mut self) {
        if !self.boating {
            return;
        }
        let (grid, n) = (self.map.grid, self.map.kind.len());
        let level = &self.map.level;
        let open: Vec<bool> = (0..n).map(|t| self.floats(t)).collect();
        let mut s = Shores { basin: vec![-1; n], out: vec![0; n], broad: vec![false; n], ..Shores::default() };
        let mut seen = vec![false; n];
        for first in 0..n {
            if seen[first] || !open[first] {
                continue;
            }
            seen[first] = true;
            let (mut all, mut k) = (vec![first], 0);
            while k < all.len() {
                let t = all[k];
                k += 1;
                grid.sides(t, |m| {
                    if open[m] && !seen[m] && level[m] == level[t] {
                        seen[m] = true;
                        all.push(m);
                    }
                });
            }
            if all.len() < ROOM_TO_SAIL {
                continue;
            }
            let basin = s.size.len() as i32;
            all.iter().for_each(|&t| s.basin[t] = basin);
            s.size.push(all.len() as u32);
            all.sort_unstable();
            let mut landings: Vec<Landing> = vec![];
            for &t in &all {
                grid.sides(t, |m| {
                    let dry = self.map.kind[m] > FRESH && self.tiles.work[m] < 0;
                    if dry && (level[m] - level[t]).abs() <= MAX_STEP as i8 {
                        landings.push(Landing { land: m as u32, water: t as u32 });
                    }
                });
            }
            landings.sort_by_key(|l| (l.land, l.water));
            landings.dedup_by_key(|l| l.land);
            let mut ports: Vec<Landing> = vec![];
            for k in 0..landings.len() {
                // From all over, not along the shore.
                let l = landings[k * 7919 % landings.len()];
                let (x, y) = grid.place(l.land as usize);
                let apart = |p: &Landing| {
                    let (u, v) = grid.place(p.land as usize);
                    (x - u).pow(2) + (y - v).pow(2) >= PORTS_APART * PORTS_APART
                };
                if ports.len() < PORTS && ports.iter().all(apart) {
                    ports.push(l);
                }
            }
            s.ports.push(ports);
            s.landings.push(landings);
        }
        // How far out each tile is. The edge of the map is open water.
        let mut edge: Vec<usize> = (0..n).filter(|&t| s.basin[t] < 0).collect();
        for far in 1..=FAR_OUT {
            let mut next = vec![];
            for t in edge {
                grid.sides(t, |m| {
                    if s.basin[m] >= 0 && s.out[m] == 0 {
                        s.out[m] = far;
                        next.push(m);
                    }
                });
            }
            edge = next;
        }
        for t in 0..n {
            if s.basin[t] >= 0 && s.out[t] == 0 {
                s.out[t] = FAR_OUT;
            }
        }
        for t in (0..n).filter(|&t| s.basin[t] >= 0) {
            let (x, y) = grid.place(t);
            let of_it = |dx: i32, dy: i32| grid.tile(x + dx, y + dy).is_some_and(|m| s.basin[m] == s.basin[t]);
            s.broad[t] = [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|&(u, v)| of_it(u, 0) && of_it(0, v) && of_it(u, v));
        }
        s.near = vec![(NO_WATER, Landing::default()); n];
        let r = SEES_BOATS as i32;
        for &l in s.landings.iter().flatten().filter(|l| self.tiles.home[l.land as usize] < 0) {
            let (x, y) = grid.place(l.land as usize);
            for (dx, dy) in (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))) {
                let far = (dx * dx + dy * dy) as u16;
                if let Some(m) = grid.tile(x + dx, y + dy).filter(|&m| far <= (r * r) as u16 && far < s.near[m].0) {
                    s.near[m] = (far, l);
                }
            }
        }
        // Ways over waters that are as they were stay. They go by the tiles, by how far out each is and by room for long hulls.
        s.print = vec![1; s.size.len()];
        for t in (0..n).filter(|&t| s.basin[t] >= 0) {
            let h = &mut s.print[s.basin[t] as usize];
            *h = (*h ^ (t as u64) << 8 ^ (s.out[t] as u64) << 1 ^ s.broad[t] as u64).wrapping_mul(0x100_0000_01B3).rotate_left(23);
        }
        let was = &self.shores;
        let same = |to: usize| {
            let (old, new) = (was.basin[to], s.basin[to]);
            old >= 0 && new >= 0 && was.print[old as usize] == s.print[new as usize]
        };
        let mut ways = was.ways.take();
        ways.retain(|&(to, _), _| same(to as usize));
        s.ways = RefCell::new(ways);
        self.shores = s;
    }

    /// The nearest landing within sight of tile t, of any water.
    pub fn landing_by(&self, t: usize) -> Option<Landing> {
        self.shores.near.get(t).filter(|k| k.0 != NO_WATER).map(|k| k.1)
    }

    /// Is there water that a boat of this length can go to from tile t, and how many tiles of open water is it
    /// from there to tile `to`?
    pub fn water_way(&self, t: usize, to: usize, long: f64) -> Option<f64> {
        let s = &self.shores;
        if s.basin[t] < 0 || s.basin[t] != s.basin[to] {
            return None;
        }
        let cost = self.ways_to(to, long >= BROAD)[t];
        (cost != NO_WATER).then_some(cost as f64 / STRAIGHT as f64)
    }

    /// The next tile on the way over water from t to `to`.
    pub(crate) fn next_water(&self, t: usize, to: usize, long: f64) -> Option<usize> {
        let ways = self.ways_to(to, long >= BROAD);
        let grid = self.map.grid;
        let (x, y) = grid.place(t);
        let there = |a: usize| {
            let n = grid.tile(x + STEP_X[a], y + STEP_Y[a])?;
            let free = a % 2 == 1 || self.cuts_corner(t, a);
            let step = if a % 2 == 1 { STRAIGHT } else { ACROSS };
            (free && ways[n] != NO_WATER).then_some((ways[n].saturating_add(step), n))
        };
        (1..AROUND).filter_map(there).min().map(|(_, n)| n)
    }

    /// Is there water on both sides of the step across a corner?
    fn cuts_corner(&self, t: usize, a: usize) -> bool {
        let (grid, basin) = (self.map.grid, &self.shores.basin);
        let (x, y) = grid.place(t);
        let of_it = |n: Option<usize>| n.is_some_and(|n| basin[n] == basin[t]);
        of_it(grid.tile(x + STEP_X[a], y)) && of_it(grid.tile(x, y + STEP_Y[a]))
    }

    /// What the way over water to tile `to` costs from everywhere.
    fn ways_to(&self, to: usize, broad: bool) -> std::sync::Arc<[u16]> {
        let mut kept = self.shores.ways.borrow_mut();
        if let Some(ways) = kept.get(&(to as u32, broad)) {
            return ways.clone();
        }
        if kept.len() >= KEPT {
            kept.clear();
        }
        let (grid, s) = (self.map.grid, &self.shores);
        let mut cost = vec![NO_WATER; s.basin.len()];
        cost[to] = 0;
        // Every step costs less than there are heaps, so whoever waits lies in one of them by what it cost so far.
        let mut wait: [Vec<u32>; HEAPS] = std::array::from_fn(|_| vec![]);
        wait[0].push(to as u32);
        let (mut now, mut waiting) = (0u16, 1usize);
        while waiting > 0 && now < NO_WATER - HEAPS as u16 {
            while let Some(t) = wait[now as usize % HEAPS].pop() {
                waiting -= 1;
                let t = t as usize;
                if now > cost[t] {
                    continue;
                }
                let (x, y) = grid.place(t);
                for a in 1..AROUND {
                    let Some(n) = grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
                    if s.basin[n] != s.basin[to] || broad && !s.broad[n] || a % 2 == 0 && !self.cuts_corner(t, a) {
                        continue;
                    }
                    let step = if a % 2 == 1 { STRAIGHT } else { ACROSS };
                    let sum = now + step + if s.out[n] <= 1 { HUGS } else { 0 };
                    if sum < cost[n] {
                        cost[n] = sum;
                        wait[sum as usize % HEAPS].push(n as u32);
                        waiting += 1;
                    }
                }
            }
            now += 1;
        }
        let ways: std::sync::Arc<[u16]> = cost.into();
        kept.insert((to as u32, broad), ways.clone());
        ways
    }

    /// The landing of this water that lies nearest to tile `there`, as a bird flies, and how far that is.
    pub fn landing_near(&self, basin: i32, there: usize) -> Option<(Landing, f64)> {
        let (x, y) = self.map.grid.place(there);
        let far = |l: &Landing| {
            let (u, v) = self.map.grid.place(l.land as usize);
            (u - x).pow(2) + (v - y).pow(2)
        };
        let all = self.shores.landings.get(usize::try_from(basin).ok()?)?;
        let best = all.iter().min_by_key(|l| (far(l), l.land))?;
        Some((*best, (far(best) as f64).sqrt()))
    }

    /// The landing on this dry tile, if it is one.
    pub fn landing_on(&self, land: usize) -> Option<Landing> {
        self.shores.landings.iter().find_map(|all| all.binary_search_by_key(&(land as u32), |l| l.land).ok().map(|k| all[k]))
    }
}
