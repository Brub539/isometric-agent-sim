//! The tide. Twice a day the sea falls. It bares flats along some shores, with mussels on them, and bars of sand that
//! lead over to small isles. Twice a day it comes back, and whoever is still out there has to swim.

use std::collections::VecDeque;

use crate::agent::hands::Food;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;
use crate::world::relief::noise;
use crate::world::terrain::Land;

impl Land {
    /// Lays bars from isles to the next land, where that is near enough. Notes each tile with how low the sea has to
    /// fall for it to be bare, from 0 to 1, and the middle of each bar.
    pub(super) fn lay_bars(&mut self, rng: &mut Rng) {
        let (grid, n) = (self.grid, self.kind.len());
        let isles = self.isle.iter().max().map_or(0, |&k| k as usize + 1);
        let mut joined = vec![];
        // From the smallest isle on. The last one is the largest and has all others to look for it.
        for k in (1..isles).rev() {
            if joined.len() >= MOST_BARS {
                break;
            }
            let mut from = vec![usize::MAX; n];
            let mut far = vec![0u8; n];
            let mut line: VecDeque<usize> = (0..n).filter(|&t| self.isle[t] == k as i8).collect();
            line.iter().for_each(|&t| from[t] = t);
            let mut end = None;
            while let Some(t) = line.pop_front() {
                if self.kind[t] != SEA && self.isle[t] != k as i8 {
                    end = Some(t);
                    break;
                }
                if far[t] > LONGEST_BAR {
                    break;
                }
                let (x, y) = grid.place(t);
                // By turns along x and y, so that the way runs slantwise and not around a corner.
                let mut sides = [(1, 0), (0, 1), (-1, 0), (0, -1)];
                sides.rotate_left(((x + y) & 1) as usize);
                for n in sides.iter().filter_map(|&(dx, dy)| grid.tile(x + dx, y + dy)) {
                    let open = self.kind[n] == SEA || self.isle[n] >= 0 && self.isle[n] != k as i8;
                    if from[n] == usize::MAX && open && self.level[n] <= 1 {
                        (from[n], far[n]) = (t, far[t] + 1);
                        line.push_back(n);
                    }
                }
            }
            let Some(end) = end else { continue };
            let mut way = vec![];
            let mut t = from[end];
            while self.kind[t] == SEA {
                way.push(t);
                t = from[t];
            }
            if way.len() < 3 {
                continue;
            }
            joined.push(way);
        }
        let mut bars = std::collections::BTreeMap::new();
        for way in &joined {
            for (j, &t) in way.iter().enumerate() {
                let along = (j as f64 + 0.5) / way.len() as f64;
                // The middle lies lowest.
                let low = 0.25 + (BAR_MIDDLE - 0.25) * 4.0 * along * (1.0 - along);
                let mut lay = |n: usize, low: f64| {
                    if self.kind[n] == SEA {
                        let old = bars.entry(n as u32).or_insert(low);
                        *old = old.min(low);
                    }
                };
                lay(t, low);
                grid.sides(t, |n| lay(n, low + 0.12));
            }
            let (x, y) = grid.place(way[way.len() / 2]);
            self.sights.push([TIDES as i32, x, y, way.len() as i32 + 6]);
        }
        // Flats, wherever the sea floor lies high, and lower with every tile from the shore.
        let mut lies = vec![0.0; n];
        noise(grid, &mut lies, rng, 17.0, 1.0);
        for t in (0..n).filter(|&t| self.kind[t] == SEA && self.deep[t] <= FLATS_WIDE && lies[t] > FLATS_FROM) {
            let low = FLATS_FALL * self.deep[t] as f64;
            let old = bars.entry(t as u32).or_insert(low);
            *old = old.min(low);
        }
        self.bars = bars.into_iter().collect();
        self.flats = self.bars.iter().map(|b| b.0).collect();
    }
}

impl World {
    pub fn begin_tides(&mut self) {
        if !self.map.bars.is_empty() && self.map.firm.is_empty() {
            self.map.firm = vec![false; self.map.kind.len()];
        }
        self.turn_of_the_tide(false);
    }

    /// How far the sea has fallen below its mean, from -1 at high water to 1 at low water.
    pub fn ebb(&self) -> f64 {
        super::climate::swing((self.tick % TIDE) as f64 / TIDE as f64)
    }

    /// Is tile t of the sea bare now?
    #[inline]
    pub fn is_bare(&self, t: usize) -> bool {
        self.map.kind[t] == SEA && self.map.is_firm(t)
    }

    /// The sea falls and rises over the bars. `lives`: it leaves mussels, and takes along what lies there.
    pub(crate) fn turn_of_the_tide(&mut self, lives: bool) {
        let ebb = self.ebb();
        for k in 0..self.map.bars.len() {
            let (t, low) = (self.map.bars[k].0 as usize, self.map.bars[k].1);
            let bare = ebb > low && !self.map.floored(t);
            if bare == self.map.firm[t] {
                continue;
            }
            self.map.firm[t] = bare;
            self.move_ways(t);
            self.mark(t);
            if !lives {
                continue;
            }
            if !bare && self.tiles.pile[t] > 0.0 {
                let all = self.tiles.pile[t];
                self.shrink_pile(t, all);
            } else if bare && self.tiles.pile_look[t] < 0 && self.rng.unit() < MUSSELS_ON {
                self.lay(t, Food { look: MUSSELS, amount: MUSSELS_LIE, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 });
            }
        }
    }
}
