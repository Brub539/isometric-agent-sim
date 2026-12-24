//! Port of isosim/agent/vision.py. What differs is only how the answers are found: rays come from a
//! table, and each forager remembers which plants it had a clear line to until it or they move.

use std::sync::OnceLock;

use super::body::capacity;
use crate::settings::*;
use crate::simulation::World;
use crate::world::sunlight::brightness;

const SPAN: i32 = 2 * SIGHT + 1;

/// For every offset in sight: the tiles strictly between here and there, and how many.
struct Rays(Vec<([(i8, i8); SIGHT as usize], u8)>);

fn ray_table() -> &'static Rays {
    static RAYS: OnceLock<Rays> = OnceLock::new();
    RAYS.get_or_init(|| {
        let ray = |c: i32| {
            let (dx, dy) = (c % SPAN - SIGHT, c / SPAN - SIGHT);
            let n = dx.abs().max(dy.abs());
            let mut tiles = [(0, 0); SIGHT as usize];
            for k in 1..n {
                let at = |d: i32| (2 * d * k + n).div_euclid(2 * n) as i8;
                tiles[k as usize - 1] = (at(dx), at(dy));
            }
            (tiles, (n - 1).max(0) as u8)
        };
        Rays((0..SPAN * SPAN).map(ray).collect())
    })
}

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

/// Lines of sight already worked out from one tile, one bit per plant slot. Terrain never moves,
/// so an answer holds until the forager or the plant does.
#[derive(Clone)]
pub struct Remembered {
    tile: usize,
    pub known: Vec<u64>,
    clear: Vec<u64>,
}

impl Remembered {
    pub fn new(food: usize) -> Self {
        let words = food.div_ceil(64);
        Remembered { tile: usize::MAX, known: vec![0; words], clear: vec![0; words] }
    }
}

#[inline]
fn set(bits: &mut Bits, i: usize) {
    bits[i / 64] |= 1 << (i % 64);
}

impl World {
    pub fn sight(&self) -> f64 {
        if !self.set.sun {
            return SIGHT as f64;
        }
        let b = 3.0 * brightness(self.tick);
        SIGHT as f64 * (0.5 + 0.5 * if b < 1.0 { b } else { 1.0 })
    }

    /// Fills `seen[i]` with (slot, squared distance) of every plant each living forager can see, in
    /// slot order, and `spotted[i]` with the nearest.
    pub fn look_around(&mut self) {
        let reach = self.sight();
        for i in 0..self.px.len() {
            let mut found = std::mem::take(&mut self.seen[i]);
            found.clear();
            self.spotted[i] = -1;
            if self.energy[i] > 0.0 {
                self.look(i, reach * reach, &mut found);
                let mut best = 1e9;
                for &(f, d2) in &found {
                    if d2 < best {
                        best = d2;
                        self.spotted[i] = f as i32;
                    }
                }
            }
            self.seen[i] = found;
        }
    }

    fn look(&mut self, i: usize, reach2: f64, found: &mut Vec<(u32, f64)>) {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor was just asked. Rust never fuses or reorders floating-point
            // operations, so the wide version gives the same bits.
            return unsafe { self.look_avx2(i, reach2, found) };
        }
        self.look_any(i, reach2, found)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn look_avx2(&mut self, i: usize, reach2: f64, found: &mut Vec<(u32, f64)>) {
        self.look_any(i, reach2, found)
    }

    #[inline(always)]
    fn look_any(&mut self, i: usize, reach2: f64, found: &mut Vec<(u32, f64)>) {
        let (px, py, x0, y0, here) = (self.px[i], self.py[i], self.tx[i], self.ty[i], self.tile(i));
        let s = &mut self.rays[i];
        if s.tile != here {
            s.tile = here;
            s.known.fill(0);
        }
        let (rays, level, w) = (ray_table(), &self.map.level, self.set.w as i32);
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
            for (j, d) in d2.iter().enumerate() {
                near |= ((*d <= reach2) as u32) << j;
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

    /// Writes DENSE numbers to `out` and the four close-ups of zeros and ones to `bits`.
    pub fn observe(&self, i: usize, out: &mut [f32], bits: &mut Bits) {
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
            out[SEEN_SLOW + r * SIDE..SEEN_SLOW + (r + 1) * SIDE].copy_from_slice(&self.pad_slow[p..p + SIDE]);
        }
        out[SEEN_NEAREST..].fill(0.0);

        let reach = SIGHT as f64;
        let cell = |x: i32, y: i32| {
            let (wx, wy) = (x - x0 as i32 + WINDOW as i32, y - y0 as i32 + WINDOW as i32);
            ((wx as u32) < SIDE as u32 && (wy as u32) < SIDE as u32).then(|| wy as usize * SIDE + wx as usize)
        };
        let mut best = [(1e9f64, usize::MAX); NEAREST];
        for &(f, d2) in &self.seen[i] {
            let f = f as usize;
            if let Some(c) = cell(self.foodx[f], self.foody[f]) {
                let t = self.foody[f] as usize * w + self.foodx[f] as usize;
                set(bits, if self.map.ttype[t] == GRASS { c } else { CELLS + c });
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
        for (j, &(_, f)) in best.iter().enumerate() {
            if f != usize::MAX {
                let t = self.foody[f] as usize * w + self.foodx[f] as usize;
                let o = &mut out[SEEN_NEAREST + 4 * j..SEEN_NEAREST + 4 * j + 4];
                o[0] = ((self.midx[f] - px) / reach) as f32;
                o[1] = ((self.midy[f] - py) / reach) as f32;
                o[2] = (self.map.level[t] as f32 - mine) * 0.25;
                o[3] = self.worth(i, t) as f32;
            }
        }
        for j in 0..self.px.len() {
            if j != i && self.energy[j] > 0.0 {
                if let Some(c) = cell(self.tx[j], self.ty[j]) {
                    set(bits, if self.team[j] == self.team[i] { 2 * CELLS + c } else { 3 * CELLS + c });
                }
            }
        }

        if self.told[i] >= 0 {
            let f = self.told[i] as usize;
            out[SEEN_TOLD] = ((self.midx[f] - px) / reach) as f32;
            out[SEEN_TOLD + 1] = ((self.midy[f] - py) / reach) as f32;
            out[SEEN_TOLD + 2] = 1.0;
        }
        out[SEEN_GROUP] = (self.groupx[i] / reach) as f32;
        out[SEEN_GROUP + 1] = (self.groupy[i] / reach) as f32;
        out[SEEN_GROUP + 2] = if self.groupw[i] < 3.0 { self.groupw[i] / 3.0 } else { 1.0 } as f32;
        out[SEEN_GROUP + 3] = self.warmth[i] as f32;
        if self.mate[i] >= 0 {
            let j = self.mate[i] as usize;
            out[SEEN_MATE] = ((self.px[j] - px) / reach) as f32;
            out[SEEN_MATE + 1] = ((self.py[j] - py) / reach) as f32;
            out[SEEN_MATE + 2] = 1.0;
        }
        out[SEEN_MATE + 3] = self.ready[i] as u8 as f32;
        if self.set.sun {
            out[SEEN_SKY] = brightness(self.tick) as f32;
            out[SEEN_SKY + 1] = ((self.tick % DAY) as f64 / DAY as f64) as f32;
            out[SEEN_SKY + 2] = (self.sight() / reach) as f32;
        }
        for g in 0..N_GENES {
            out[SEEN_GENES + g] = self.genes[i][g] as f32;
        }

        let b = &mut out[SEEN_BODY..];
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
