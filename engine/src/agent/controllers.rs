//! Port of isosim/agent/controllers.py: the hand-written rivals.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::body::capacity;
use crate::settings::*;
use crate::simulation::World;
use crate::world::terrain::passable;

pub const LEARNED: u8 = 0;
const GREEDY: u8 = 1;
const PLANNER: u8 = 2;

const EAT_BELOW: f64 = 0.7;
const SEARCH_BELOW: f64 = 0.3;
const SPAN: i32 = 2 * SIGHT + 1;

fn sign(v: f64) -> i32 {
    (v > 0.0) as i32 - (v < 0.0) as i32
}

fn toward(sx: i32, sy: i32) -> u8 {
    STEP_TO_ACTION[((sx + 1) * 3 + sy + 1) as usize]
}

/// The compass step that heads for the centre of tile (tx, ty).
fn aim(px: f64, py: f64, tx: i32, ty: i32) -> u8 {
    let (ex, ey) = (tx as f64 + 0.5 - px, ty as f64 + 0.5 - py);
    let sx = if -0.25 < ex && ex < 0.25 { 0 } else { sign(ex) };
    let sy = if -0.25 < ey && ey < 0.25 { 0 } else { sign(ey) };
    toward(sx, sy)
}

#[derive(PartialEq)]
struct Node(f64, i32);
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)) // smallest first, as heapq does
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl World {
    pub fn decide(&mut self, i: usize, kind: u8) -> u8 {
        match kind {
            GREEDY => self.greedy(i),
            PLANNER => self.planner(i),
            _ => self.mind.below(9) as u8,
        }
    }

    fn greedy(&mut self, i: usize) -> u8 {
        if self.spotted[i] < 0 {
            return self.mind.below(9) as u8;
        }
        if self.blocked[i] {
            return 1 + self.mind.below(8) as u8;
        }
        let f = self.spotted[i] as usize;
        toward((self.foodx[f] - self.tx[i]).signum(), (self.foody[f] - self.ty[i]).signum())
    }

    fn planner(&mut self, i: usize) -> u8 {
        let full = self.energy[i] / capacity(self.age[i]);
        let (px, py, x0, y0) = (self.px[i], self.py[i], self.tx[i], self.ty[i]);
        if self.mate[i] >= 0 {
            let j = self.mate[i] as usize;
            return aim(px, py, self.tx[j], self.ty[j]);
        }
        if full > EAT_BELOW {
            return 0;
        }
        if !self.seen[i].is_empty() {
            if let Some(c) = self.best_route(i, x0, y0) {
                return aim(px, py, x0 + c % SPAN - SIGHT, y0 + c / SPAN - SIGHT);
            }
        }
        if self.told[i] >= 0 {
            let f = self.told[i] as usize;
            return if self.blocked[i] { 1 + self.mind.below(8) as u8 } else { aim(px, py, self.foodx[f], self.foody[f]) };
        }
        if full > SEARCH_BELOW {
            return 0;
        }
        let mut a = self.heading[i];
        if a == 0 || self.blocked[i] || self.mind.unit() < 0.02 || !self.dry_ahead(x0, y0, a) {
            for _ in 0..8 {
                a = 1 + self.mind.below(8) as u8;
                if self.dry_ahead(x0, y0, a) {
                    break;
                }
            }
            self.heading[i] = a;
        }
        a
    }

    fn dry_ahead(&self, x0: i32, y0: i32, a: u8) -> bool {
        let (x, y) = (x0 + sign(DX[a as usize]), y0 + sign(DY[a as usize]));
        passable(self.set.w, self.set.h, &self.map.level, x0, y0, x, y)
            && self.map.ttype[y as usize * self.set.w + x as usize] != WATER
    }

    fn best_route(&self, i: usize, x0: i32, y0: i32) -> Option<i32> {
        let (w, h, level) = (self.set.w, self.set.h, &self.map.level);
        let cells = (SPAN * SPAN) as usize;
        let mut goal = vec![0.0f64; cells];
        for &(f, _) in &self.seen[i] {
            let (fx, fy) = (self.foodx[f as usize], self.foody[f as usize]);
            goal[((fy - y0 + SIGHT) * SPAN + fx - x0 + SIGHT) as usize] = self.meal(i, fy as usize * w + fx as usize);
        }
        let start = SIGHT * SPAN + SIGHT;
        let mut dist = vec![1e18f64; cells];
        let mut prev = vec![-1i32; cells];
        let mut heap = BinaryHeap::new();
        dist[start as usize] = 0.0;
        heap.push(Node(0.0, start));
        let (mut best, mut target, mut left) = (-1e18, None, self.seen[i].len());
        while left > 0 {
            let Some(Node(d, c)) = heap.pop() else { break };
            if d > dist[c as usize] {
                continue;
            }
            if goal[c as usize] > 0.0 {
                left -= 1;
                if goal[c as usize] - d > best {
                    best = goal[c as usize] - d;
                    target = Some(c);
                }
            }
            let (cx, cy) = (c % SPAN, c / SPAN);
            let (x, y) = (x0 + cx - SIGHT, y0 + cy - SIGHT);
            let here = y as usize * w + x as usize;
            let kind = self.map.ttype[here] as usize;
            let per_tile = (BASAL_COST + MOVE_COST * EFFORT[kind]) / (BASE_SPEED * SPEED[kind] * self.pace(i, kind));
            for a in 1..9 {
                let (sx, sy) = (sign(DX[a]), sign(DY[a]));
                let (nx, ny) = (cx + sx, cy + sy);
                if nx < 0 || ny < 0 || nx >= SPAN || ny >= SPAN || !passable(w, h, level, x, y, x + sx, y + sy) {
                    continue;
                }
                let up = level[(y + sy) as usize * w + (x + sx) as usize] as i32 - level[here] as i32;
                let far = if sx != 0 && sy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let nd = d + per_tile * far + if up > 0 { CLIMB_COST * self.climbing(i) * up as f64 } else { 0.0 };
                let k = ny * SPAN + nx;
                if nd < dist[k as usize] {
                    dist[k as usize] = nd;
                    prev[k as usize] = c;
                    heap.push(Node(nd, k));
                }
            }
        }
        let mut c = target?;
        while prev[c as usize] != start && c != start {
            c = prev[c as usize];
        }
        Some(c)
    }
}
