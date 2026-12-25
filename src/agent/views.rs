//! What can be seen from where. Hills never move, so it is worked out once for every tile, as one
//! row of bits for each row of tiles around it. Tiles with anything on them are marked in a bitmap,
//! so that a glance is a few ANDs.

use crate::constants::*;
use crate::world::terrain::Grid;

const REACH: usize = SIGHT as usize;
/// Tiles across what one can see.
pub const SPAN: usize = 2 * REACH + 1;

/// Is the line between two tiles free of hills? Eyes are one level above the ground.
fn can_see(g: Grid, level: &[i8], (x0, y0): (i32, i32), (x1, y1): (i32, i32)) -> bool {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let n = dx.abs().max(dy.abs());
    let at = |x: i32, y: i32| level[y as usize * g.w + x as usize] as i32;
    let mine = at(x0, y0);
    let drop = 2 * (at(x1, y1) - mine) - 1;
    (1..n).all(|k| {
        let x = x0 + (2 * dx * k + n).div_euclid(2 * n);
        let y = y0 + (2 * dy * k + n).div_euclid(2 * n);
        2 * n * (at(x, y) - mine - 1) <= drop * k
    })
}

pub struct Views {
    pub rows: Vec<[u32; SPAN]>,
}

impl Views {
    pub fn new(g: Grid, level: &[i8]) -> Self {
        let around = |t: usize| {
            let (x, y) = g.place(t);
            let mut rows = [0u32; SPAN];
            for c in 0..SPAN * SPAN {
                let (dx, dy) = ((c % SPAN) as i32 - SIGHT, (c / SPAN) as i32 - SIGHT);
                let there = (x + dx, y + dy);
                let near = dx * dx + dy * dy <= SIGHT * SIGHT + 3 * SIGHT;
                let on_map = g.tile(there.0, there.1).is_some();
                if near && on_map && can_see(g, level, (x, y), there) {
                    rows[c / SPAN] |= 1 << (c % SPAN);
                }
            }
            rows
        };
        Views { rows: (0..g.w * g.h).map(around).collect() }
    }

    #[inline(always)]
    pub fn clear(&self, here: usize, dx: i32, dy: i32) -> bool {
        self.rows[here][(dy + SIGHT) as usize] >> (dx + SIGHT) & 1 == 1
    }
}

pub const NOTHING: u8 = u8::MAX;

/// Everything on a tile that can be seen, close together in memory.
#[derive(Clone, Copy)]
pub struct Thing {
    /// What could be eaten of the plant and of the food that lies here, and their looks.
    pub leaves: f32,
    pub heap: f32,
    pub plant: u8,
    pub pile: u8,
    /// Fresh water, from 0 for none to 1.
    pub water: f32,
    pub fire: bool,
    /// Strength of the home here, from 0 to 1.
    pub home: f32,
    pub cave: bool,
}

/// How food looks from afar: there at all, and how much.
pub fn shown(amount: f32) -> f32 {
    0.2 + 0.8 * amount.min(1.0)
}

impl Default for Thing {
    fn default() -> Self {
        Thing {
            leaves: 0.0,
            heap: 0.0,
            plant: NOTHING,
            pile: NOTHING,
            water: 0.0,
            fire: false,
            home: 0.0,
            cave: false,
        }
    }
}

impl Thing {
    pub fn any(&self) -> bool {
        self.water > 0.0
            || self.fire
            || self.home > 0.0
            || self.pile != NOTHING
            || self.plant != NOTHING
    }
}

/// One bit per tile, with a margin on the left so that windows never start before a row.
pub struct Marks {
    stride: usize,
    bits: Vec<u64>,
}

impl Marks {
    pub fn new(w: usize, h: usize) -> Self {
        let stride = (w + 2 * REACH) / 64 + 2;
        Marks { stride, bits: vec![0; stride * h] }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, on: bool) {
        let k = x + REACH;
        let word = &mut self.bits[y * self.stride + k / 64];
        *word = *word & !(1 << (k % 64)) | (on as u64) << (k % 64);
    }

    /// The bits of row y around column x, as many as one can see.
    #[inline(always)]
    pub fn window(&self, x: usize, y: usize) -> u32 {
        let (k, b) = (y * self.stride + x / 64, x % 64);
        let both = self.bits[k] as u128 | (self.bits[k + 1] as u128) << 64;
        (both >> b) as u32 & ((1 << SPAN) - 1)
    }
}
