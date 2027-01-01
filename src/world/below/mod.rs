//! The ground as a stack of blocks: rock, ore and hollows, from the top of the hills down to below the sea.
//! It is made once, from what the surface looks like and with a chance of its own, so the surface is the same with
//! it and without. Copies of a world share it until somebody digs.

use std::sync::Arc;

use super::terrain::{Grid, Land, SIDES};
use crate::constants::*;
use crate::simulation::World;

pub mod digging;
pub mod goods;
pub mod kettles;
pub mod make;
pub mod ways;

/// Nothing that people breathe gets there: no way out.
pub const SHUT_IN: u8 = u8::MAX;

/// Where one gets from outdoors into a hollow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    /// The first block inside, and the tile that one steps out onto: the one before it, or, where the hole is in the
    /// ground, the one it is in.
    pub cell: u32,
    pub tile: u32,
}

#[derive(Clone, Default)]
pub struct Below {
    pub on: bool,
    pub grid: Grid,
    /// What each block is, how many loads of ore are left in it, and whether water stands there. A block is
    /// `(z - DEEPEST) * tiles + t`.
    pub rock: Arc<Vec<u8>>,
    pub left: Arc<Vec<u8>>,
    pub water: Arc<Vec<u8>>,
    /// Blocks from each hollow to the nearest way out, or SHUT_IN. A natural cave breathes better, see `air`.
    pub out: Arc<Vec<u8>>,
    /// What colours the grass on each tile: the ore that lies close below, or 0.
    pub stains: Arc<Vec<u8>>,
    /// What people did to each block, and how often ore was carried through it.
    pub done: Arc<Vec<u8>>,
    pub trod: Arc<Vec<u8>>,
    /// Blocks that somebody has begun to break, and how far.
    pub begun: Vec<(u32, f64)>,
    pub mouths: Vec<Mouth>,
    /// Tiles where ore stains the grass and a way in could be dug, all ways in with what is known behind them, and the
    /// ore that lies about.
    pub prospects: Arc<Vec<u32>>,
    pub doors: Vec<ways::Door>,
    /// The same as numbers for whoever draws it: the tile, then the loads of each kind.
    pub(crate) heaps: Vec<f32>,
    /// How many people are below, blocks that were dug, that fell in, and loads of each ore that were won.
    pub inside: usize,
    pub dug: usize,
    pub fallen: usize,
    pub won: [u32; LODES.len()],
    /// How many hollows there were before anybody dug.
    pub natural: usize,
    /// All hollows, those that people made after the natural ones.
    pub hollows: Vec<u32>,
    /// Goes up with each change, for whoever draws it.
    pub news: u32,
}

impl Below {
    #[inline(always)]
    pub fn tiles(&self) -> usize {
        self.grid.w * self.grid.h
    }

    #[inline(always)]
    pub fn cell(&self, t: usize, z: i32) -> Option<usize> {
        (DEEPEST..LEVELS).contains(&z).then(|| (z - DEEPEST) as usize * self.tiles() + t)
    }

    /// The tile that a block lies under, and how high it is.
    #[inline(always)]
    pub fn place(&self, c: usize) -> (usize, i32) {
        (c % self.tiles(), (c / self.tiles()) as i32 + DEEPEST)
    }

    #[inline(always)]
    pub fn hollow(&self, land: &Land, c: usize) -> bool {
        let (t, z) = self.place(c);
        self.rock[c] == HOLLOW && z < land.level[t] as i32
    }

    /// What is over this block: nothing where the sky is, nor where people have heaped up earth on the highest peaks.
    pub fn roof(&self, land: &Land, c: usize) -> Option<u8> {
        let (t, z) = self.place(c);
        (z + 1 < land.level[t] as i32).then(|| self.rock.get(c + self.tiles()).copied()).flatten()
    }

    /// Calls `f` with every block that somebody in block c could step into if it were hollow: beside it, on the same height,
    /// one up or one down, and right above and below.
    #[inline]
    pub fn around(&self, c: usize, mut f: impl FnMut(usize, i32)) {
        let ((t, z), (x, y)) = (self.place(c), self.grid.place(c % self.tiles()));
        for (sx, sy) in SIDES {
            let Some(n) = self.grid.tile(x + sx, y + sy) else { continue };
            for rise in [0, -1, 1] {
                if let Some(d) = self.cell(n, z + rise) {
                    f(d, rise);
                }
            }
        }
        for rise in [-1, 1] {
            if let Some(d) = self.cell(t, z + rise) {
                f(d, 2 * rise);
            }
        }
    }

    /// The tile that one steps out onto from this block, if it opens to the outdoors: a dry one beside it that
    /// is as high as its floor, or its own where nothing is left above it.
    pub fn opens_to(&self, land: &Land, c: usize) -> Option<usize> {
        let (t, z) = self.place(c);
        if z >= land.level[t] as i32 {
            return None;
        }
        let mut out = None;
        self.grid.sides(t, |n| {
            if out.is_none() && land.level[n] as i32 == z && land.kind[n] > FRESH {
                out = Some(n);
            }
        });
        out.or((z == land.level[t] as i32 - 1).then_some(t))
    }

    /// Blocks of rock above this one, its own counted.
    pub fn depth(&self, land: &Land, c: usize) -> i32 {
        let (t, z) = self.place(c);
        land.level[t] as i32 - z
    }

    /// Finds all ways out, and how far every hollow is from the nearest.
    pub fn find_ways_out(&mut self, land: &Land) {
        let mut out = std::mem::take(Arc::make_mut(&mut self.out));
        out.clear();
        out.resize(self.rock.len(), SHUT_IN);
        self.mouths.clear();
        let mut edge = vec![];
        for &c in &self.hollows {
            let c = c as usize;
            if !self.hollow(land, c) || self.water[c] > 0 {
                continue;
            }
            if let Some(tile) = self.opens_to(land, c) {
                self.mouths.push(Mouth { cell: c as u32, tile: tile as u32 });
                out[c] = 0;
                edge.push(c);
            }
        }
        for far in 1..SHUT_IN {
            let mut next = vec![];
            for &c in &edge {
                self.around(c, |d, _| {
                    if out[d] == SHUT_IN && self.hollow(land, d) && self.water[d] == 0 {
                        out[d] = far;
                        next.push(d);
                    }
                });
            }
            if next.is_empty() {
                break;
            }
            edge = next;
        }
        *Arc::make_mut(&mut self.out) = out;
        self.news += 1;
    }
}

impl World {
    /// The blocks and what is in them, for a page that wants to draw them.
    pub fn stack(&self, name: &str) -> Option<crate::columns::Column<'_>> {
        use crate::columns::AsColumn;
        let b = &self.below;
        Some(match name {
            "rock" => b.rock[..].column(),
            "left" => b.left[..].column(),
            "water" => b.water[..].column(),
            "stains" => b.stains[..].column(),
            "done" => b.done[..].column(),
            "trod" => b.trod[..].column(),
            "heaps" => b.heaps[..].column(),
            "hollows" => b.hollows[..].column(),
            "news" => std::slice::from_ref(&b.news).column(),
            _ => return None,
        })
    }
}
