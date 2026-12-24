//! Port of isosim/heuristics.py: the hand-written opponents.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::world::*;

pub const LEARNED: u8 = 0;
pub const GREEDY: u8 = 1;
pub const PLANNER: u8 = 2;

const STEP_TO_ACTION: [u8; 9] = [6, 5, 4, 7, 0, 3, 8, 1, 2];
const EAT_BELOW: f64 = 0.7;
const SEARCH_BELOW: f64 = 0.3;
const SPAN: i32 = 2 * SIGHT + 1;

fn sign(v: f64) -> i32 {
    (v > 0.0) as i32 - (v < 0.0) as i32
}

fn toward(sx: i32, sy: i32) -> u8 {
    STEP_TO_ACTION[((sx + 1) * 3 + sy + 1) as usize]
}

pub fn act(world: &mut World, i: usize, kind: u8) -> u8 {
    match kind {
        GREEDY => greedy(world, i),
        PLANNER => planner(world, i),
        _ => world.mind.below(9) as u8,
    }
}

fn greedy(world: &mut World, i: usize) -> u8 {
    let mut best = (1e9, usize::MAX);
    for (f, d2) in world.visible_food(i) {
        if d2 < best.0 {
            best = (d2, f as usize);
        }
    }
    if best.1 == usize::MAX {
        return world.mind.below(9) as u8;
    }
    if world.blocked[i] {
        return 1 + world.mind.below(8) as u8;
    }
    let f = best.1;
    toward((world.foodx[f] - world.px[i] as i32).signum(), (world.foody[f] - world.py[i] as i32).signum())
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

fn planner(world: &mut World, i: usize) -> u8 {
    let full = world.energy[i] / capacity(world.age[i]);
    if full > EAT_BELOW {
        return 0;
    }
    let (w, h) = (world.set.w, world.set.h);
    let (x0, y0) = (world.px[i] as i32, world.py[i] as i32);
    let cells = (SPAN * SPAN) as usize;
    let mut goal = vec![false; cells];
    let mut any = false;
    for (f, _) in world.visible_food(i) {
        let f = f as usize;
        goal[((world.foody[f] - y0 + SIGHT) * SPAN + world.foodx[f] - x0 + SIGHT) as usize] = true;
        any = true;
    }
    if any {
        let level = &world.map.level;
        let start = SIGHT * SPAN + SIGHT;
        let mut dist = vec![1e18f64; cells];
        let mut prev = vec![-1i32; cells];
        let mut heap = BinaryHeap::new();
        dist[start as usize] = 0.0;
        heap.push(Node(0.0, start));
        while let Some(Node(d, mut c)) = heap.pop() {
            if d > dist[c as usize] {
                continue;
            }
            if goal[c as usize] {
                while prev[c as usize] != start && c != start {
                    c = prev[c as usize];
                }
                return aim(world.px[i], world.py[i], x0 + c % SPAN - SIGHT, y0 + c / SPAN - SIGHT);
            }
            let (cx, cy) = (c % SPAN, c / SPAN);
            let (x, y) = (x0 + cx - SIGHT, y0 + cy - SIGHT);
            let here = y as usize * w + x as usize;
            let kind = world.map.ttype[here] as usize;
            let per_tile = (BASAL_COST + MOVE_COST * EFFORT[kind]) / (BASE_SPEED * SPEED[kind]);
            for a in 1..9 {
                let (sx, sy) = (sign(DX[a]), sign(DY[a]));
                let (nx, ny) = (cx + sx, cy + sy);
                if nx < 0 || ny < 0 || nx >= SPAN || ny >= SPAN {
                    continue;
                }
                if !passable(w, h, level, x, y, x + sx, y + sy) {
                    continue;
                }
                let up = level[(y + sy) as usize * w + (x + sx) as usize] as i32 - level[here] as i32;
                let far = if sx != 0 && sy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let nd = d + per_tile * far + if up > 0 { CLIMB_COST * up as f64 } else { 0.0 };
                let k = ny * SPAN + nx;
                if nd < dist[k as usize] {
                    dist[k as usize] = nd;
                    prev[k as usize] = c;
                    heap.push(Node(nd, k));
                }
            }
        }
    }

    if full > SEARCH_BELOW {
        return 0;
    }
    let mut a = world.heading[i];
    if a == 0 || world.blocked[i] || world.mind.unit() < 0.02 || !dry_ahead(world, x0, y0, a) {
        for _ in 0..8 {
            a = 1 + world.mind.below(8) as u8;
            if dry_ahead(world, x0, y0, a) {
                break;
            }
        }
        world.heading[i] = a;
    }
    a
}

fn dry_ahead(world: &World, x0: i32, y0: i32, a: u8) -> bool {
    let (x, y) = (x0 + sign(DX[a as usize]), y0 + sign(DY[a as usize]));
    passable(world.set.w, world.set.h, &world.map.level, x0, y0, x, y)
        && world.map.ttype[y as usize * world.set.w + x as usize] != WATER
}

fn aim(px: f64, py: f64, tx: i32, ty: i32) -> u8 {
    let (ex, ey) = (tx as f64 + 0.5 - px, ty as f64 + 0.5 - py);
    let sx = if -0.25 < ex && ex < 0.25 { 0 } else { sign(ex) };
    let sy = if -0.25 < ey && ey < 0.25 { 0 } else { sign(ey) };
    toward(sx, sy)
}
