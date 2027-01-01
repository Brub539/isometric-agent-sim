//! Great herds on the move. Each has a summer ground and a winter ground far apart, and walks from one to the other
//! when the season turns, always by the same trail: over the same pass and through the same ford. Whoever knows
//! the trail has meat twice a year, and whoever lives beside it has grazers in the garden.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::constants::*;
use crate::simulation::World;
use crate::world::animals::ROAMING;

/// Tiles of a trail that an animal looks ahead, and how close to one it has to come.
const AHEAD: usize = 5;
const REACHED: f64 = 3.0;
/// Where the animals of a herd walk beside the trail, one after the other.
const BESIDE_IT: [(i32, i32); 5] = [(0, 0), (2, 0), (0, 2), (-2, 0), (0, -2)];
/// What a tile of each kind of ground costs a herd that looks for its trail. Water is waded where it is shallow.
const TRAIL: [f64; 8] = [0.0, 6.0, 1.2, 1.0, 1.8, 2.5, 2.0, 1.6];

/// A tile of a trail, by what the way there costs.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Reached(u64, usize);

impl World {
    /// Puts a herd on the winter ground of every trail that is laid out. The year begins in spring, so they set
    /// out at once.
    pub(super) fn begin_herds(&mut self) {
        if self.wonders & MIGRATIONS == 0 || self.map.grid.w.min(self.map.grid.h) < GREAT {
            return;
        }
        for isle in 0..=self.map.isle.iter().max().copied().unwrap_or(-1) {
            let tiles = self.map.isle.iter().filter(|&&k| k == isle).count();
            for _ in 0..(tiles / LAND_FOR_A_HERD).min(MOST_HERDS) {
                let Some(trail) = self.find_trail(isle) else { continue };
                let (x, y) = self.map.grid.place(trail[0] as usize);
                let drove = self.trails.len() as i8;
                self.trails.push(trail);
                let mut left = GREAT_HERD;
                for _ in 0..20 * GREAT_HERD {
                    let reach = HERD_SPREADS as usize;
                    let (dx, dy) = (self.rng.below(2 * reach + 1), self.rng.below(2 * reach + 1));
                    let there = self.map.grid.tile(x + dx as i32 - HERD_SPREADS, y + dy as i32 - HERD_SPREADS);
                    let good = |&t: &usize| self.map.isle[t] == isle && self.map.kind[t] == GRASS;
                    let Some(t) = there.filter(good) else { continue };
                    let age = GROWN_AT + self.rng.below(GROWN_AT as usize) as i32;
                    let a = self.add_animal(GRAZER, self.map.grid.centre(t), age);
                    self.animals.drove[a] = drove;
                    left -= 1;
                    if left == 0 {
                        break;
                    }
                }
            }
        }
    }

    /// From a winter ground, low and by the shore, to a summer ground, high up or at least far away.
    fn find_trail(&mut self, isle: i8) -> Option<Vec<u32>> {
        let map = &self.map;
        let grid = map.grid;
        let grass = |t: usize| map.isle[t] == isle && map.kind[t] == GRASS;
        let lush = |t: usize| {
            let (x, y) = grid.place(t);
            let around = (-3..=3).flat_map(|b| (-3..=3).map(move |a| (x + 2 * a, y + 2 * b)));
            around.filter_map(|(x, y)| grid.tile(x, y)).filter(|&n| grass(n)).count()
        };
        let all: Vec<usize> = (0..map.kind.len()).filter(|&t| grass(t)).collect();
        if all.is_empty() {
            return None;
        }
        let mut meadows = vec![];
        for _ in 0..400 {
            let t = all[self.rng.below(all.len())];
            let apart = self.trails.iter().flatten().all(|&n| {
                let ((x, y), (u, v)) = (grid.place(t), grid.place(n as usize));
                (x - u).abs().max((y - v).abs()) > 2 * HERD_SPREADS
            });
            if apart && lush(t) >= 28 {
                meadows.push(t);
            }
        }
        let worth = |a: usize, b: usize| {
            let ((x, y), (u, v)) = (grid.place(a), grid.place(b));
            let higher = (map.level[b] - map.level[a]) as f64;
            ((x - u) as f64).hypot((y - v) as f64) + 12.0 * higher
        };
        let far = |a: usize, b: usize| {
            let ((x, y), (u, v)) = (grid.place(a), grid.place(b));
            ((x - u) as f64).hypot((y - v) as f64) >= SHORTEST_TRAIL
        };
        let pairs = meadows.iter().flat_map(|&a| meadows.iter().map(move |&b| (a, b)));
        let (from, to) = pairs.filter(|&(a, b)| far(a, b)).max_by(|&(a, b), &(c, d)| worth(a, b).total_cmp(&worth(c, d)))?;
        self.trail(from, to)
    }

    /// The best way for a herd, tile by tile.
    fn trail(&self, from: usize, to: usize) -> Option<Vec<u32>> {
        let (map, grid) = (&self.map, self.map.grid);
        let mut best = vec![u64::MAX; map.kind.len()];
        let mut next = vec![usize::MAX; map.kind.len()];
        let mut line = BinaryHeap::from([Reverse(Reached(0, to))]);
        best[to] = 0;
        while let Some(Reverse(Reached(cost, t))) = line.pop() {
            if t == from {
                break;
            }
            if cost > best[t] {
                continue;
            }
            grid.sides(t, |n| {
                let climb = (map.level[n] as i32 - map.level[t] as i32).abs();
                if map.kind[n] == SEA || map.deep[n] >= DEEP || climb > MAX_STEP {
                    return;
                }
                let sum = cost + ((TRAIL[map.kind[n] as usize] + 0.7 * climb as f64) * 16.0) as u64;
                if sum < best[n] {
                    (best[n], next[n]) = (sum, t);
                    line.push(Reverse(Reached(sum, n)));
                }
            });
        }
        if best[from] == u64::MAX {
            return None;
        }
        let mut tiles = vec![from as u32];
        while tiles[tiles.len() - 1] as usize != to {
            tiles.push(next[tiles[tiles.len() - 1] as usize] as u32);
        }
        Some(tiles)
    }

    /// Does this animal wade through shallow water rather than turn back?
    #[inline]
    pub(super) fn wades(&self, a: usize, t: usize) -> bool {
        self.animals.drove[a] >= 0 && self.map.kind[t] == FRESH && self.map.deep[t] < DEEP
    }

    /// How much a needs to live, next to other grazers: the great herds live on their fat in winter.
    pub(super) fn thrift(&self, a: usize) -> f64 {
        if self.animals.drove[a] >= 0 && self.season() < 0.0 { WINTER_THRIFT } else { 1.0 }
    }

    /// One step along the trail of its herd, if a is not where it spends this season. Says whether it is on its
    /// way. Where it has arrived it lives like any other grazer.
    pub(super) fn migrates(&mut self, a: usize) -> bool {
        let Some(trail) = usize::try_from(self.animals.drove[a]).ok().and_then(|d| self.trails.get(d)) else {
            return false;
        };
        let (last, mile) = (trail.len() - 1, self.animals.mile[a] as usize);
        let summer = self.season() > 0.0;
        let there = if summer { last } else { 0 };
        if mile == there || self.animals.mode[a] != ROAMING {
            return false;
        }
        let ahead = |far: usize| if summer { (mile + far).min(last) } else { mile.saturating_sub(far) };
        let grid = self.map.grid;
        let here = self.animal_tile(a);
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        // The furthest tile that it is close to, of those before it.
        let close = |far: &usize| {
            let (tx, ty) = grid.centre(trail[ahead(*far)] as usize);
            (tx - x).hypot(ty - y) < REACHED
        };
        let next = (1..=2 * AHEAD).rev().find(close).map_or(mile, ahead);
        let goal = trail[ahead(AHEAD)] as usize;
        // Beside the trail, where that is dry ground too.
        let (bx, by) = BESIDE_IT[self.animals.uid[a] as usize % BESIDE_IT.len()];
        let (tx, ty) = grid.place(goal);
        let beside = grid.tile(tx + bx, ty + by).filter(|&t| self.map.kind[t] > FRESH);
        let goal = beside.filter(|&t| self.map.level[t] == self.map.level[goal]).unwrap_or(goal);
        let way = self.paths.way(&self.map, here, goal);
        self.animals.mile[a] = next as u16;
        if next == there {
            (self.animals.range_x[a], self.animals.range_y[a]) = (x, y);
        }
        let pace = HERD_PACE * self.grown(a).sqrt();
        let goes = way.is_some_and(|(_, step)| {
            step != REST && self.advance(a, DX[step as usize] * pace, DY[step as usize] * pace)
        });
        if !goes {
            // Something is in the way, so it tries its luck around it.
            let d = 1 + self.rng.below(8);
            self.advance(a, DX[d] * pace, DY[d] * pace);
        }
        true
    }
}
