//! Fish that come up the rivers from the sea every autumn to spawn, and die there. No fish gets up a waterfall.
//! For some days food stands in every shallow, for whoever is there with a hand free. What nobody takes feeds the
//! banks.

use std::collections::VecDeque;

use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

/// What fish look like as food: the same as those that are caught at sea, see shoals.rs.
pub const FISH: u8 = A_FISH;

impl World {
    /// Finds the waters that fish come up: every river, as far as no fall stops them.
    pub fn begin_fish(&mut self) {
        if self.wonders & FISH_RUNS == 0 || self.map.grid.w.min(self.map.grid.h) < GREAT {
            return;
        }
        let map = &self.map;
        let lake = |t: usize| map.first.basin.get(t).is_some_and(|&b| b > 0);
        let mut up = vec![u16::MAX; map.kind.len()];
        let mut line = VecDeque::new();
        for t in (0..up.len()).filter(|&t| map.kind[t] == FRESH && !lake(t)) {
            let mut mouth = false;
            map.grid.sides(t, |n| mouth |= map.kind[n] == SEA);
            if mouth {
                up[t] = 0;
                line.push_back(t);
            }
        }
        while let Some(t) = line.pop_front() {
            map.grid.sides(t, |n| {
                let leaps = map.level[n] - map.level[t] <= 1;
                if map.kind[n] == FRESH && !lake(n) && up[n] == u16::MAX && leaps && up[t] < FURTHEST_UP {
                    up[n] = up[t] + 1;
                    line.push_back(n);
                }
            });
        }
        let shallow = |&t: &usize| up[t] < u16::MAX && map.deep[t] < DEEP;
        self.runs = (0..up.len()).filter(shallow).map(|t| (t as u32, up[t])).collect();
    }

    /// Is what lies on tile t alive and in the water?
    #[inline]
    pub(super) fn swims_there(&self, t: usize) -> bool {
        !self.runs.is_empty() && self.map.kind[t] == FRESH && self.tiles.wet[t] && self.tiles.pile_look[t] == FISH as i8
    }

    /// Fish come into each shallow some time after they came in from the sea, and more of them for as long as the run
    /// lasts there.
    pub(super) fn fish_run(&mut self) {
        let part = self.tick % YEAR - RUN_BEGINS;
        if self.runs.is_empty() || !(0..=RUN_LASTS + UPSTREAM * FURTHEST_UP as i32 + SOIL_EVERY).contains(&part) {
            return;
        }
        for k in 0..self.runs.len() {
            let (t, up) = (self.runs[k].0 as usize, self.runs[k].1 as i32);
            let here = part - UPSTREAM * up;
            if here < 0 || !self.tiles.wet[t] || self.map.kind[t] != FRESH {
                continue;
            }
            let fish = self.tiles.pile_look[t] == FISH as i8;
            if here <= RUN_LASTS {
                let had = if fish { self.tiles.pile[t] } else { 0.0 };
                if (fish || self.tiles.pile_look[t] < 0) && had < SHOAL {
                    let amount = if fish { FISH_COME } else { SHOAL / 2.0 };
                    self.lay(t, Food { look: FISH, amount: amount.min(SHOAL - had), toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 });
                }
            } else if fish {
                let some = self.tiles.pile[t];
                self.shrink_pile(t, some);
                self.map.grid.clone().sides(t, |n| {
                    if self.map.kind[n] > FRESH {
                        self.feed_soil(n, FISH_FEEDS * some);
                    }
                });
            }
        }
    }
}
