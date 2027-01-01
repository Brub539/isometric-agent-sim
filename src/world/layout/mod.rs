//! How large maps are laid out: one great island or several, and the great things that nature puts on them.
//!
//! A `Draft` begins as sea and land. Then each wonder of the list `WONDERS` may change its heights, in the
//! order of the list. To add one: a file with a function that takes the draft, a bit in constants/wonders.rs,
//! and a line in `WONDERS`. Rivers, rain, soil, woods and mines come after all of them and follow what they
//! find. Small maps are made by relief.rs, as ever.

mod deltas;
mod deserts;
mod falls;
mod lands;
mod ranges;
mod swamps;
mod volcano;
mod waters;

use super::climate::rainfall;
use super::rivers::{enough_for_a_river, erode};
use super::terrain::Grid;
use crate::constants::*;
use crate::rng::Rng;

/// The heights of a map while it is being made, in units of which `TOP` is about the highest hill. The sea
/// stands at 0.
pub struct Draft {
    pub grid: Grid,
    pub f: Vec<f64>,
    /// Tiles from each tile of land to the sea, and 0 at sea.
    pub inland: Vec<f64>,
    /// Which way the wind blows in most years.
    pub wind: usize,
    /// Which great lake each tile belongs to, from 1 on, or 0.
    pub basin: Vec<u8>,
    /// What was put on the map: which wonder, where, and how many tiles it reaches.
    pub made: Vec<Made>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Made {
    pub wonder: u32,
    pub at: (f64, f64),
    pub reach: f64,
}

/// One thing that nature may put on a large map: its bit, how often a map has it, and what makes it.
struct Wonder {
    bit: u32,
    often: f64,
    make: fn(&mut Draft, &mut Rng),
}

/// In the order in which they come.
const WONDERS: [Wonder; 2] = [
    Wonder { bit: MOUNTAINS, often: 0.65, make: ranges::mountain_range },
    Wonder { bit: GREAT_LAKES, often: 0.9, make: waters::great_lakes },
];

impl Draft {
    /// Shares of the way between two numbers, softly.
    pub fn ease(from: f64, to: f64, v: f64) -> f64 {
        let k = ((v - from) / (to - from)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The tiles of the island that tile t is on.
    pub fn isle_of(&self, t: usize) -> Vec<bool> {
        let mut on = vec![false; self.f.len()];
        let mut left = vec![t];
        on[t] = true;
        while let Some(t) = left.pop() {
            self.grid.sides(t, |n| {
                if self.f[n] > 0.0 && !on[n] {
                    on[n] = true;
                    left.push(n);
                }
            });
        }
        on
    }

    /// Calls `f` for each tile whose middle is less than r from a point: the tile and how far off it is.
    pub fn around(grid: Grid, (cx, cy): (f64, f64), r: f64, mut f: impl FnMut(usize, f64)) {
        let span = |c: f64, n: usize| {
            ((c - r).max(0.0) as usize)..(((c + r).max(0.0) as usize + 1).min(n))
        };
        for y in span(cy, grid.h) {
            for x in span(cx, grid.w) {
                let (ex, ey) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let far = (ex * ex + ey * ey).sqrt();
                if far < r {
                    f(y * grid.w + x, far);
                }
            }
        }
    }
}

/// The heights of a large map, with the sea at 0.
pub fn lay_out(grid: Grid, wonders: u32, wind: usize, rng: &mut Rng) -> Draft {
    let mut draft = lands::lands(grid, wind, rng);
    for _ in 0..2 {
        let rain = rainfall(grid, &draft.f, 0.0, wind);
        draft.f = erode(grid, &draft.f, 0.0, &rain);
    }
    for wonder in &WONDERS {
        // The dice are thrown either way, so that a map without one wonder is the same map otherwise.
        let mut dice = Rng::from_seed((rng.unit() * 1e9) as u64);
        let comes = dice.unit() < wonder.often;
        if wonders & wonder.bit != 0 && comes {
            (wonder.make)(&mut draft, &mut dice);
        }
    }
    // Dice of its own, so that all else on a map is as it was before there were volcanoes.
    let mut dice = Rng::from_seed(rng.clone().below(1 << 30) as u64 + 7);
    if wonders & VOLCANO != 0 && dice.unit() < 0.65 {
        volcano::volcano(&mut draft, &mut dice);
    }
    draft
}

/// What comes of the rivers of a draft.
pub struct Along {
    pub rain: Vec<f64>,
    /// The tiles of broad beds and arms, each with the one of the river that fills it.
    pub beds: Vec<(u32, u32)>,
    /// The tiles of a delta, and those of bare rock beside falls.
    pub mud: Vec<u32>,
    pub bare: Vec<u32>,
    /// The middle of each spring that never fails, and of those with hot water.
    pub springs: Vec<u32>,
    pub hot: Vec<u32>,
    /// The ground of a swamp, in order.
    pub bog: Vec<u32>,
}

/// Lays out what follows the rivers once they run: table lands with falls and canyons, broad beds, a delta, a desert, a swamp.
pub fn along_the_rivers(draft: &mut Draft, wonders: u32, rng: &mut Rng) -> Along {
    let (grid, wind) = (draft.grid, draft.wind);
    let enough = enough_for_a_river(draft.f.len());
    let mut dice = [0; 2].map(|_| Rng::from_seed((rng.unit() * 1e9) as u64));
    let mut rain = rainfall(grid, &draft.f, 0.0, wind);
    let (mut walls, mut gorges) = (vec![false; draft.f.len()], vec![]);
    if wonders & WATERFALLS != 0 {
        (walls, gorges) = falls::table_lands(draft, enough, &mut dice[0]);
        rain = rainfall(grid, &draft.f, 0.0, wind);
    }
    let mut beds = vec![];
    if wonders & BROAD_RIVERS != 0 {
        beds = waters::broad_beds(grid, &mut draft.f, &rain, enough, &walls);
    }
    let bare = falls::fill(draft, &gorges, &mut beds);
    let mut mud = vec![];
    if wonders & DELTAS != 0 {
        mud = deltas::delta(draft, &rain, enough, &mut beds, &mut dice[1]);
    }
    let mut rain = rainfall(grid, &draft.f, 0.0, wind);
    let mut springs = vec![];
    let mut dice = Rng::from_seed((rng.unit() * 1e9) as u64);
    if wonders & DESERTS != 0 {
        springs = deserts::desert(draft, &mut rain, enough, &mud, &mut dice);
    }
    let (mut bog, mut dice) = (vec![], Rng::from_seed((rng.unit() * 1e9) as u64));
    if wonders & SWAMPS != 0 {
        bog = swamps::swamp(draft, &mut rain, &beds, &mud, &mut dice);
    }
    let mut hot = vec![];
    if wonders & HOT_SPRINGS != 0 {
        let mut taken: Vec<bool> = walls;
        for &t in mud.iter().chain(beds.iter().map(|b| &b.0)).chain(&bog).chain(&springs) {
            taken[t as usize] = true;
        }
        for m in draft.made.iter().filter(|m| m.wonder & (WATERFALLS | CANYONS | MOUNTAINS) != 0) {
            Draft::around(grid, m.at, m.reach + 3.0, |t, _| taken[t] = true);
        }
        hot = volcano::hot_springs(draft, &rain, &taken, &mut Rng::from_seed(rng.clone().below(1 << 30) as u64 + 11));
    }
    Along { rain, beds, mud, bare, springs, hot, bog }
}
