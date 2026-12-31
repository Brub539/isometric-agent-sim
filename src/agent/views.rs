//! What can be seen from where. Hills never move, so it is worked out once for every tile, as one
//! row of bits for each row of tiles around it. Tiles with anything on them are marked in a bitmap,
//! so that a glance is a few ANDs.

use crate::constants::*;
use crate::world::terrain::Grid;

const REACH: usize = SIGHT as usize;
/// Tiles across what one can see.
pub const SPAN: usize = 2 * REACH + 1;

/// Which of the tiles from `first` on in row y see the one that lies `far` off, because no hill is in the
/// way? Eyes are one level above the ground. All of a row are asked at once, since for all of them the
/// same tiles lie between.
fn see_past_hills(g: Grid, level: &[i8], (first, y): (usize, i32), far: (i32, i32), see: &mut [i16]) {
    let row = |(dx, dy): (i32, i32)| {
        let at = (y + dy) as usize * g.w + (first as i32 + dx) as usize;
        &level[at..at + see.len()]
    };
    let (mine, there) = (row((0, 0)), row(far));
    let n = far.0.abs().max(far.1.abs());
    let ways = (1..n).map(|k| (k as i16, row(between((0, 0), far, n, k)))).collect::<Vec<_>>();
    see.fill(-1);
    for (k, on) in ways {
        let twice = 2 * n as i16;
        for (((see, &on), &mine), &there) in see.iter_mut().zip(on).zip(mine).zip(there) {
            let (on, mine, there) = (on as i16, mine as i16, there as i16);
            let free = twice * (on - mine - 1) <= (2 * (there - mine) - 1) * k;
            *see &= -(free as i16);
        }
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
        let mut rows = vec![[0u32; SPAN]; g.w * g.h];
        let (mut see, mut bits) = (vec![0i16; g.w], vec![0u32; g.w]);
        for (y, rows) in rows.chunks_exact_mut(g.w).enumerate() {
            for dy in (-SIGHT..=SIGHT).filter(|dy| (0..g.h as i32).contains(&(y as i32 + dy))) {
                bits.fill(0);
                for dx in (-SIGHT..=SIGHT).filter(|&dx| in_sight((dx, dy))) {
                    // From those columns the tile is still on the map.
                    let first = ((-dx).max(0) as usize).min(g.w);
                    let end = (g.w - (dx.max(0) as usize).min(g.w)).max(first);
                    let see = &mut see[first..end];
                    see_past_hills(g, level, (first, y as i32), (dx, dy), see);
                    for (bits, &see) in bits[first..end].iter_mut().zip(&*see) {
                        *bits |= (see & 1) as u32 * (1 << (dx + SIGHT));
                    }
                }
                rows.iter_mut().zip(&bits).for_each(|(row, &b)| row[(dy + SIGHT) as usize] = b);
            }
        }
        Views { rows }
    }

    /// Works out anew whatever is seen past tile t, or from it, after it was raised or lowered. `ground`: the
    /// ground itself was, so that it is also seen otherwise.
    pub fn changed(
        &mut self,
        g: Grid,
        level: &[i8],
        (t, ground): (usize, bool),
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
            let from = (x - near.0, y - near.1);
            behind()[cell(near)].iter().for_each(|&far| look(from, far));
            if ground && in_sight(near) {
                look(from, near);
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn many_at_once_see_what_each_would_see() {
        let mut dice = Rng::from_seed(5);
        for g in [Grid { w: 40, h: 26 }, Grid { w: 9, h: 14 }] {
            let level: Vec<i8> = (0..g.w * g.h).map(|_| (dice.unit() * dice.unit() * 6.0) as i8).collect();
            let views = Views::new(g, &level);
            for here in 0..g.w * g.h {
                let (x, y) = g.place(here);
                for (dx, dy) in all_around() {
                    let there = g.tile(x + dx, y + dy).filter(|_| in_sight((dx, dy)));
                    let to = (x + dx, y + dy);
                    let sees = there.is_some() && can_see_over(g, &level, (x, y), to, &|_| 0, &|_| 0);
                    assert_eq!(views.clear(here, dx, dy), sees, "{x} {y} {dx} {dy}");
                }
            }
        }
    }
}
