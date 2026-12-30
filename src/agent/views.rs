//! What can be seen from where. Hills never move, so it is worked out once for every tile, as one
//! row of bits for each row of tiles around it. Tiles with anything on them are marked in a bitmap,
//! so that a glance is a few ANDs.

use crate::constants::*;
use crate::world::terrain::Grid;

const REACH: usize = SIGHT as usize;
/// Tiles across what one can see.
pub const SPAN: usize = 2 * REACH + 1;

/// A tile in sight if no hill is in the way: how far off it is, and the tiles on the line to it.
#[derive(Clone)]
struct Line {
    far: (i32, i32),
    between: Vec<(i32, i32)>,
}

impl Line {
    fn to(far: (i32, i32)) -> Self {
        let n = far.0.abs().max(far.1.abs());
        Line { far, between: (1..n).map(|k| between((0, 0), far, n, k)).collect() }
    }

    /// Is it free of hills, seen from (x, y)? Eyes are one level above the ground.
    fn free(&self, g: Grid, level: &[i8], (x, y): (i32, i32)) -> bool {
        let at = |(dx, dy): (i32, i32)| level[(y + dy) as usize * g.w + (x + dx) as usize] as i32;
        let mine = at((0, 0));
        let drop = 2 * (at(self.far) - mine) - 1;
        let n = self.between.len() as i32 + 1;
        (1..).zip(&self.between).all(|(k, &on)| 2 * n * (at(on) - mine - 1) <= drop * k)
    }
}

/// The same where people have raised walls. `rise` says by how many half levels a tile was raised, and
/// `floor` how high above the ground one stands there.
fn can_see_over(
    g: Grid,
    level: &[i8],
    (x0, y0): (i32, i32),
    (x1, y1): (i32, i32),
    rise: &impl Fn(usize) -> i32,
    floor: &impl Fn(usize) -> i32,
) -> bool {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let n = dx.abs().max(dy.abs());
    let ground = |t: usize| 2 * level[t] as i32;
    let (here, there) = (g.tile(x0, y0).unwrap(), g.tile(x1, y1).unwrap());
    let mine = ground(here) + floor(here);
    let drop = ground(there) - mine - 1;
    (1..n).all(|k| {
        let (x, y) = between((x0, y0), (dx, dy), n, k);
        let t = g.tile(x, y).unwrap();
        n * (ground(t) + rise(t) - mine - 2) <= drop * k
    })
}

/// The k-th tile of n on a straight line.
fn between((x, y): (i32, i32), (dx, dy): (i32, i32), n: i32, k: i32) -> (i32, i32) {
    (x + (2 * dx * k + n).div_euclid(2 * n), y + (2 * dy * k + n).div_euclid(2 * n))
}

fn in_sight((dx, dy): (i32, i32)) -> bool {
    dx * dx + dy * dy <= SIGHT * SIGHT + 3 * SIGHT
}

fn all_around() -> impl Iterator<Item = (i32, i32)> {
    (-SIGHT..=SIGHT).flat_map(|dy| (-SIGHT..=SIGHT).map(move |dx| (dx, dy)))
}

fn cell((dx, dy): (i32, i32)) -> usize {
    ((dy + SIGHT) * SPAN as i32 + dx + SIGHT) as usize
}

/// For each tile around someone, the tiles that are seen past it.
fn behind() -> &'static Vec<Vec<(i32, i32)>> {
    static BEHIND: std::sync::OnceLock<Vec<Vec<(i32, i32)>>> = std::sync::OnceLock::new();
    BEHIND.get_or_init(|| {
        let mut lists = vec![vec![]; SPAN * SPAN];
        for far in all_around().filter(|&far| in_sight(far)) {
            let n = far.0.abs().max(far.1.abs());
            (1..n).for_each(|k| lists[cell(between((0, 0), far, n, k))].push(far));
        }
        lists
    })
}

#[derive(Clone)]
pub struct Views {
    pub rows: Vec<[u32; SPAN]>,
}

impl Views {
    pub fn new(g: Grid, level: &[i8]) -> Self {
        let lines: Vec<Line> = all_around().filter(|&far| in_sight(far)).map(Line::to).collect();
        let around = |t: usize| {
            let (x, y) = g.place(t);
            let mut rows = [0u32; SPAN];
            for line in &lines {
                let (dx, dy) = line.far;
                if g.tile(x + dx, y + dy).is_some() && line.free(g, level, (x, y)) {
                    rows[(dy + SIGHT) as usize] |= 1 << (dx + SIGHT);
                }
            }
            rows
        };
        Views { rows: (0..g.w * g.h).map(around).collect() }
    }

    /// Works out anew whatever is seen past tile t, or from it, after it was raised or lowered.
    pub fn changed(
        &mut self,
        g: Grid,
        level: &[i8],
        t: usize,
        rise: impl Fn(usize) -> i32,
        floor: impl Fn(usize) -> i32,
    ) {
        let (x, y) = g.place(t);
        let mut look = |from: (i32, i32), far: (i32, i32)| {
            let to = (from.0 + far.0, from.1 + far.1);
            let (Some(here), Some(_)) = (g.tile(from.0, from.1), g.tile(to.0, to.1)) else {
                return;
            };
            let (row, bit) = ((far.1 + SIGHT) as usize, 1 << (far.0 + SIGHT));
            if can_see_over(g, level, from, to, &rise, &floor) {
                self.rows[here][row] |= bit;
            } else {
                self.rows[here][row] &= !bit;
            }
        };
        all_around().filter(|&far| in_sight(far)).for_each(|far| look((x, y), far));
        for near in all_around() {
            behind()[cell(near)].iter().for_each(|&far| look((x - near.0, y - near.1), far));
        }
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
#[derive(Clone)]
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
