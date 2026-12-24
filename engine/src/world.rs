//! The simulation. A port of isosim/rules.py: tests/test_parity.py holds the two to the same bits.
//!
//! Each world owns its random streams, so stepping worlds on many threads gives the same result as
//! stepping them one after another.

use std::sync::OnceLock;

use crate::rng::Rng;
use crate::worldgen::{generate, Land};

pub const WATER: u8 = 0;
pub const SPEED: [f64; 5] = [0.40, 0.80, 1.20, 0.70, 0.50];
pub const EFFORT: [f64; 5] = [1.60, 0.60, 0.30, 0.80, 1.00];
const GROWTH: [f64; 5] = [0.0, 0.20, 1.0, 0.10, 0.02];
const MAX_STEP: i32 = 1;
pub const BASE_SPEED: f64 = 0.25;
pub const BASAL_COST: f64 = 0.22;
pub const MOVE_COST: f64 = 0.15;
pub const CLIMB_COST: f64 = 0.80;
const CURRENT: f64 = 0.10;
pub const FOOD_ENERGY: f64 = 30.0;
pub const MAX_AGE: i32 = 1500;
pub const SIGHT: i32 = 10;
const SIGHT2: f64 = (SIGHT * SIGHT) as f64;
const WINDOW: usize = 4;
const SIDE: usize = 2 * WINDOW + 1;
const CELLS: usize = SIDE * SIDE;
const NEAREST: usize = 4;
pub const N_ACTIONS: usize = 9;
/// An observation is DENSE numbers followed by SPARSE ones that are only ever 0 or 1 (visible food
/// and other agents, by tile). The latter travel as bits.
pub const DENSE: usize = 2 * CELLS + 4 * NEAREST + 10 + N_ACTIONS;
pub const SPARSE: usize = 2 * CELLS;
pub const OBS: usize = DENSE + SPARSE;
pub type Bits = [u64; SPARSE.div_ceil(64)];

#[inline]
fn set(bits: &mut Bits, i: usize) {
    bits[i / 64] |= 1 << (i % 64);
}
const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub const DX: [f64; 9] = [0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D];
pub const DY: [f64; 9] = [0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D];

pub const ALIVE: u8 = 0;
pub const STARVED: u8 = 1;
pub const OLD_AGE: u8 = 2;

#[inline]
pub fn capacity(age: i32) -> f64 {
    let x = age as f64 / MAX_AGE as f64;
    let q = 1.0 - x;
    45.0 + 55.0 * (x * q * q * q * q / 0.08192)
}

#[inline]
pub fn passable(w: usize, h: usize, level: &[i8], x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    if x1 < 0 || y1 < 0 || x1 >= w as i32 || y1 >= h as i32 {
        return false;
    }
    let d = level[y1 as usize * w + x1 as usize] as i32 - level[y0 as usize * w + x0 as usize] as i32;
    (-MAX_STEP..=MAX_STEP).contains(&d)
}

const SPAN: i32 = 2 * SIGHT + 1;

/// For every offset in sight: the tiles strictly between here and there, and how many.
struct Rays(Vec<([(i8, i8); SIGHT as usize], u8)>);

fn rays() -> &'static Rays {
    static RAYS: OnceLock<Rays> = OnceLock::new();
    RAYS.get_or_init(|| {
        let ray = |c: i32| {
            let (dx, dy) = (c % SPAN - SIGHT, c / SPAN - SIGHT);
            let n = dx.abs().max(dy.abs());
            let mut tiles = [(0, 0); SIGHT as usize];
            for s in 1..n {
                let at = |d: i32| (2 * d * s + n).div_euclid(2 * n) as i8;
                tiles[s as usize - 1] = (at(dx), at(dy));
            }
            (tiles, (n - 1).max(0) as u8)
        };
        Rays((0..SPAN * SPAN).map(ray).collect())
    })
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub w: usize,
    pub h: usize,
    pub agents: usize,
    pub food: usize,
    pub regrow: f64,
    pub respawn: bool,
}

pub struct World {
    pub set: Settings,
    pub map: Land,
    /// Level and slowness with a border WINDOW wide, so close-ups are plain row copies. The border is
    /// infinitely high, which the clamp in `observe` turns into a wall.
    pad_level: Vec<f32>,
    pad_slow: Vec<f32>,
    pub food_at: Vec<i16>,
    pub foodx: Vec<i32>,
    pub foody: Vec<i32>,
    /// Centres of the food tiles; an empty slot sits at infinity, out of everyone's range.
    midx: Vec<f64>,
    midy: Vec<f64>,
    pub px: Vec<f64>,
    pub py: Vec<f64>,
    /// The tile under each agent: the floor of (px, py).
    tx: Vec<i32>,
    ty: Vec<i32>,
    pub energy: Vec<f64>,
    pub age: Vec<i32>,
    pub last_action: Vec<u8>,
    pub blocked: Vec<bool>,
    pub gained: Vec<f64>,
    pub died: Vec<u8>,
    pub rng: Rng,
    /// Randomness for whoever controls the agents, kept apart so that it never shifts the world's.
    pub mind: Rng,
    pub heading: Vec<u8>,
    pub tick: i64,
    sight: Vec<Sight>,
}

/// Lines of sight an agent has already worked out from the tile it stands on, one bit per food
/// slot. Terrain never moves, so an answer holds until the agent or the food does.
#[derive(Clone)]
struct Sight {
    tile: usize,
    known: Vec<u64>,
    clear: Vec<u64>,
}

impl World {
    pub fn new(set: Settings, seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed);
        let map = generate(set.w, set.h, &mut rng);
        let pw = set.w + 2 * WINDOW;
        let ph = set.h + 2 * WINDOW;
        let mut pad_level = vec![f32::INFINITY; pw * ph];
        let mut pad_slow = vec![1.0f32; pw * ph];
        for y in 0..set.h {
            for x in 0..set.w {
                let p = (y + WINDOW) * pw + x + WINDOW;
                pad_level[p] = map.level[y * set.w + x] as f32;
                pad_slow[p] = (1.0 - SPEED[map.ttype[y * set.w + x] as usize] / 1.2) as f32;
            }
        }
        let n = set.agents;
        let mut world = World {
            set,
            food_at: vec![-1; set.w * set.h],
            foodx: vec![-1; set.food],
            foody: vec![0; set.food],
            midx: vec![f64::INFINITY; set.food],
            midy: vec![f64::INFINITY; set.food],
            px: vec![0.0; n],
            py: vec![0.0; n],
            tx: vec![0; n],
            ty: vec![0; n],
            energy: vec![0.0; n],
            age: vec![0; n],
            last_action: vec![0; n],
            blocked: vec![false; n],
            gained: vec![0.0; n],
            died: vec![ALIVE; n],
            rng,
            mind: Rng::from_seed(seed ^ 0x5EED_0F_A117),
            heading: vec![0; n],
            tick: 0,
            sight: vec![Sight { tile: usize::MAX, known: vec![0; set.food.div_ceil(64)], clear: vec![0; set.food.div_ceil(64)] }; n],
            map,
            pad_level,
            pad_slow,
        };
        for i in 0..n {
            world.spawn(i);
        }
        world.grow(set.food as f64 * 0.7);
        world
    }

    fn spawn(&mut self, i: usize) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.px[i] = (t % self.set.w) as f64 + 0.5;
        self.py[i] = (t / self.set.w) as f64 + 0.5;
        self.tx[i] = (t % self.set.w) as i32;
        self.ty[i] = (t / self.set.w) as i32;
        self.age[i] = 0;
        self.energy[i] = capacity(0);
        self.last_action[i] = 0;
        self.blocked[i] = false;
    }

    fn grow(&mut self, amount: f64) {
        let mut n = amount as i64;
        if self.rng.unit() < amount - n as f64 {
            n += 1;
        }
        let mut slot = 0;
        for _ in 0..n {
            while slot < self.foodx.len() && self.foodx[slot] >= 0 {
                slot += 1;
            }
            if slot == self.foodx.len() {
                return;
            }
            for _ in 0..6 {
                let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
                let u = self.rng.unit();
                if self.food_at[t] < 0 && u < GROWTH[self.map.ttype[t] as usize] {
                    self.food_at[t] = slot as i16;
                    self.foodx[slot] = (t % self.set.w) as i32;
                    self.foody[slot] = (t / self.set.w) as i32;
                    self.midx[slot] = self.foodx[slot] as f64 + 0.5;
                    self.midy[slot] = self.foody[slot] as f64 + 0.5;
                    self.sight.iter_mut().for_each(|s| s.known[slot / 64] &= !(1 << (slot % 64)));
                    break;
                }
            }
        }
    }

    #[inline]
    fn try_move(&mut self, i: usize, nx: f64, ny: f64) -> i32 {
        let (w, h) = (self.set.w, self.set.h);
        if nx < 0.0 || ny < 0.0 || nx >= w as f64 || ny >= h as f64 {
            return -1;
        }
        let (x0, y0) = (self.tx[i], self.ty[i]);
        let (x1, y1) = (nx as i32, ny as i32);
        if !passable(w, h, &self.map.level, x0, y0, x1, y1) {
            return -1;
        }
        self.px[i] = nx;
        self.py[i] = ny;
        self.tx[i] = x1;
        self.ty[i] = y1;
        let d = self.map.level[y1 as usize * w + x1 as usize] as i32
            - self.map.level[y0 as usize * w + x0 as usize] as i32;
        d.max(0)
    }

    #[inline]
    pub fn tile(&self, i: usize) -> usize {
        self.ty[i] as usize * self.set.w + self.tx[i] as usize
    }

    pub fn step(&mut self, actions: &[u8]) {
        let n = self.px.len();
        let offset = (self.tick % n.max(1) as i64) as usize;
        for k in 0..n {
            let i = (k + offset) % n;
            self.gained[i] = 0.0;
            self.died[i] = ALIVE;
            if self.energy[i] <= 0.0 {
                continue;
            }
            let a = actions[i] as usize;
            let kind = self.map.ttype[self.tile(i)] as usize;
            let mut cost = BASAL_COST;
            self.blocked[i] = false;
            if a > 0 {
                let v = BASE_SPEED * SPEED[kind];
                let nx = self.px[i] + DX[a] * v;
                let ny = self.py[i] + DY[a] * v;
                let mut up = self.try_move(i, nx, ny);
                if up < 0 && DX[a] != 0.0 && DY[a] != 0.0 {
                    up = self.try_move(i, nx, self.py[i]);
                    if up < 0 {
                        up = self.try_move(i, self.px[i], ny);
                    }
                }
                if up < 0 {
                    self.blocked[i] = true;
                } else {
                    cost += MOVE_COST * EFFORT[kind] + CLIMB_COST * up as f64;
                }
            }
            let mut here = self.tile(i);
            let (fx, fy) = (self.map.flowx[here], self.map.flowy[here]);
            if self.map.ttype[here] == WATER && (fx != 0.0 || fy != 0.0) {
                self.try_move(i, self.px[i] + fx * CURRENT, self.py[i] + fy * CURRENT);
                here = self.tile(i);
            }
            self.last_action[i] = a as u8;
            self.age[i] += 1;
            let mut e = self.energy[i] - cost;
            let cap = capacity(self.age[i]);
            if e > cap {
                e = cap;
            }
            if e > 0.0 && self.food_at[here] >= 0 {
                let f = self.food_at[here] as usize;
                self.food_at[here] = -1;
                self.foodx[f] = -1;
                self.midx[f] = f64::INFINITY;
                let mut youth = 1.0 - self.age[i] as f64 / MAX_AGE as f64;
                if youth < 0.5 {
                    youth = 0.5;
                }
                let mut fed = e + FOOD_ENERGY * youth;
                if fed > cap {
                    fed = cap;
                }
                self.gained[i] = fed - e;
                e = fed;
            }
            if e <= 0.0 {
                e = 0.0;
                self.died[i] = STARVED;
            } else if self.age[i] >= MAX_AGE {
                e = 0.0;
                self.died[i] = OLD_AGE;
            }
            self.energy[i] = e;
            if self.died[i] != ALIVE && self.set.respawn {
                self.spawn(i);
            }
        }
        self.grow(self.set.regrow);
        self.tick += 1;
    }

    /// Fills `found` with (slot, distance squared) of every food agent i can see, in slot order.
    #[inline(always)]
    fn look(&mut self, i: usize, found: &mut Vec<(u32, f64)>) {
        let (px, py, x0, y0, here) = (self.px[i], self.py[i], self.tx[i], self.ty[i], self.tile(i));
        let s = &mut self.sight[i];
        if s.tile != here {
            s.tile = here;
            s.known.fill(0);
        }
        found.clear();
        let (rays, level, w) = (rays(), &self.map.level, self.set.w as i32);
        // Distances in blocks of eight without branches, then only the few in range one by one.
        for (block, (mx, my)) in self.midx.chunks(8).zip(self.midy.chunks(8)).enumerate() {
            let mut d2 = [f64::INFINITY; 8];
            if let (Ok(mx), Ok(my)) = (<&[f64; 8]>::try_from(mx), <&[f64; 8]>::try_from(my)) {
                for j in 0..8 {
                    d2[j] = (mx[j] - px) * (mx[j] - px) + (my[j] - py) * (my[j] - py);
                }
            } else {
                for j in 0..mx.len() {
                    d2[j] = (mx[j] - px) * (mx[j] - px) + (my[j] - py) * (my[j] - py);
                }
            }
            let mut near = 0u32;
            for j in 0..8 {
                near |= ((d2[j] <= SIGHT2) as u32) << j;
            }
            while near != 0 {
                let j = near.trailing_zeros() as usize;
                near &= near - 1;
                let f = block * 8 + j;
                let (word, bit) = (f / 64, 1u64 << (f % 64));
                if s.known[word] & bit == 0 {
                    s.known[word] |= bit;
                    if can_see(rays, level, w, here, self.foodx[f] - x0, self.foody[f] - y0) {
                        s.clear[word] |= bit;
                    } else {
                        s.clear[word] &= !bit;
                    }
                }
                if s.clear[word] & bit != 0 {
                    found.push((f as u32, d2[j]));
                }
            }
        }
    }

    pub fn visible_food(&mut self, i: usize) -> Vec<(u32, f64)> {
        let mut found = vec![];
        self.look(i, &mut found);
        found
    }

    /// Port of `observe`. The wide version is the same code compiled for AVX2: Rust never fuses or
    /// reorders floating-point operations, so both give the same bits.
    pub fn observe(&mut self, i: usize, out: &mut [f32], bits: &mut Bits, found: &mut Vec<(u32, f64)>) {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor was just asked.
            return unsafe { self.observe_avx2(i, out, bits, found) };
        }
        self.observe_any(i, out, bits, found)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn observe_avx2(&mut self, i: usize, out: &mut [f32], bits: &mut Bits, found: &mut Vec<(u32, f64)>) {
        self.observe_any(i, out, bits, found)
    }

    #[inline(always)]
    fn observe_any(&mut self, i: usize, out: &mut [f32], bits: &mut Bits, found: &mut Vec<(u32, f64)>) {
        let out = &mut out[..DENSE];
        *bits = Bits::default();
        let w = self.set.w;
        let (px, py) = (self.px[i], self.py[i]);
        let (x0, y0) = (self.tx[i] as usize, self.ty[i] as usize);
        let here = y0 * w + x0;
        let mine = self.map.level[here] as f32;
        let pw = w + 2 * WINDOW;
        for r in 0..SIDE {
            let p = (y0 + r) * pw + x0;
            let src: &[f32; SIDE] = self.pad_level[p..p + SIDE].try_into().unwrap();
            let dst: &mut [f32; SIDE] = (&mut out[r * SIDE..(r + 1) * SIDE]).try_into().unwrap();
            for c in 0..SIDE {
                dst[c] = ((src[c] - mine) * 0.25).clamp(-1.0, 1.0);
            }
            out[CELLS + r * SIDE..CELLS + (r + 1) * SIDE].copy_from_slice(&self.pad_slow[p..p + SIDE]);
        }
        out[2 * CELLS..].fill(0.0);

        let window = WINDOW as i32;
        let side = SIDE as i32;
        let mut best = [(1e9f64, usize::MAX); NEAREST];
        self.look(i, found);
        for &(f, d2) in found.iter() {
            let f = f as usize;
            let wx = self.foodx[f] - x0 as i32 + window;
            let wy = self.foody[f] - y0 as i32 + window;
            if (wx as u32) < SIDE as u32 && (wy as u32) < SIDE as u32 {
                set(bits, (wy * side + wx) as usize);
            }
            if d2 < best[NEAREST - 1].0 {
                let mut j = NEAREST - 1;
                while j > 0 && d2 < best[j - 1].0 {
                    best[j] = best[j - 1];
                    j -= 1;
                }
                best[j] = (d2, f);
            }
        }
        let base = 2 * CELLS;
        for (j, &(_, f)) in best.iter().enumerate() {
            if f != usize::MAX {
                let (fx, fy) = (self.foodx[f], self.foody[f]);
                let o = &mut out[base + 4 * j..base + 4 * j + 4];
                o[0] = ((fx as f64 + 0.5 - px) / SIGHT as f64) as f32;
                o[1] = ((fy as f64 + 0.5 - py) / SIGHT as f64) as f32;
                o[2] = (self.map.level[fy as usize * w + fx as usize] as f32 - mine) * 0.25;
                o[3] = 1.0;
            }
        }
        for j in 0..self.px.len() {
            if j != i && self.energy[j] > 0.0 {
                let wx = self.tx[j] - x0 as i32 + window;
                let wy = self.ty[j] - y0 as i32 + window;
                if (wx as u32) < SIDE as u32 && (wy as u32) < SIDE as u32 {
                    set(bits, CELLS + (wy * side + wx) as usize);
                }
            }
        }
        let b = &mut out[base + 4 * NEAREST..];
        let cap = capacity(self.age[i]);
        b[0] = (self.energy[i] / 100.0) as f32;
        b[1] = (cap / 100.0) as f32;
        b[2] = (self.energy[i] / cap) as f32;
        b[3] = (self.age[i] as f64 / MAX_AGE as f64) as f32;
        b[4] = (px - x0 as f64 - 0.5) as f32;
        b[5] = (py - y0 as f64 - 0.5) as f32;
        b[6] = (self.map.ttype[here] == WATER) as u8 as f32;
        b[7] = self.map.flowx[here] as f32;
        b[8] = self.map.flowy[here] as f32;
        b[9] = self.blocked[i] as u8 as f32;
        b[10 + self.last_action[i] as usize] = 1.0;
    }
}

/// Same test as `can_see` in rules.py, with the crossed tiles read from a table.
#[inline]
fn can_see(rays: &Rays, level: &[i8], w: i32, here: usize, dx: i32, dy: i32) -> bool {
    let mine = level[here] as i32;
    let there = (here as i32 + dy * w + dx) as usize;
    let drop = 2 * (level[there] as i32 - mine) - 1;
    let n = dx.abs().max(dy.abs());
    let ray = &rays.0[((dy + SIGHT) * SPAN + dx + SIGHT) as usize];
    let mut line = 0;
    for &(ox, oy) in &ray.0[..ray.1 as usize] {
        line += drop;
        let t = (here as i32 + oy as i32 * w + ox as i32) as usize;
        if 2 * n * (level[t] as i32 - mine - 1) > line {
            return false;
        }
    }
    true
}
