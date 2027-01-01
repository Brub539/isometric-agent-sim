//! The great rivers rise every year in late spring, when the snow of the hills has melted. For some hours low land
//! beside them lies under water. It takes huts, heaps and fires with it and leaves mud, in which everything grows
//! best. A bank of earth or a wall keeps it out, and so does living a little higher up.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Is tile t dry land that lies under water now?
    #[inline]
    pub fn is_flooded(&self, t: usize) -> bool {
        self.tiles.wet[t] && self.map.kind[t] > FRESH
    }

    /// How high the great rivers stand above their banks, from 0 to 1. The first flood is a small one.
    fn stands_high(&self) -> f64 {
        let part = ((self.tick % YEAR) as f64 - RISES.0) / (RISES.1 - RISES.0);
        if part <= 0.0 || part >= 1.0 {
            return 0.0;
        }
        self.spate * 4.0 * part * (1.0 - part)
    }

    /// The rivers rise and fall. Call it as often as the soil is looked after.
    pub(super) fn rise_and_fall(&mut self) {
        if self.wonders & FLOODS == 0 || self.map.first.beds.is_empty() {
            return;
        }
        // After a hard winter there is more snow to melt, and in wet years more water anyway.
        if self.tick % YEAR == 0 && self.tick > 0 {
            let snow = if self.winter > 1.0 { 0.25 } else { 0.0 };
            self.spate = (0.45 + snow + 0.6 * self.climate[1] + 0.35 * self.rng.unit()).clamp(0.2, 1.0);
        }
        let reach = (self.stands_high() * (FLOOD_REACH as f64 + 0.99)) as usize;
        if reach == 0 && self.flooded.is_empty() {
            return;
        }
        let under = self.under_water(reach);
        let before = std::mem::replace(&mut self.flooded, under);
        for t in before.iter().map(|&t| t as usize) {
            if self.flooded.binary_search(&(t as u32)).is_err() {
                self.tiles.wet[t] = false;
                self.tiles.rich[t] = (self.tiles.rich[t] + MUD).min(1.0);
                self.mark(t);
            }
        }
        for k in 0..self.flooded.len() {
            let t = self.flooded[k] as usize;
            if before.binary_search(&(t as u32)).is_err() {
                self.goes_under(t);
            }
        }
    }

    /// All tiles that so high a river reaches, in order. It goes no way up and around whatever was heaped up.
    fn under_water(&self, reach: usize) -> Vec<u32> {
        let mut seen = vec![false; self.map.kind.len()];
        let mut edge: Vec<usize> = vec![];
        for &(b, m) in &self.map.first.beds {
            for t in [b as usize, m as usize] {
                if self.tiles.wet[t] && !seen[t] {
                    seen[t] = true;
                    edge.push(t);
                }
            }
        }
        let mut all = vec![];
        for _ in 0..reach {
            let mut next = vec![];
            for t in edge {
                self.map.grid.sides(t, |n| {
                    let low = self.map.level[n] <= self.map.level[t] && self.map.kind[n] > FRESH;
                    let banked = self.map.dug[n] > 0 || self.map.props[n] > 0 || self.rise(n) > 0.0;
                    if !seen[n] && low && !banked {
                        seen[n] = true;
                        next.push(n);
                    }
                });
            }
            all.extend(next.iter().map(|&t| t as u32));
            edge = next;
        }
        all.sort_unstable();
        all
    }

    /// Water comes over tile t.
    fn goes_under(&mut self, t: usize) {
        self.tiles.wet[t] = true;
        if self.tiles.fire[t] > 0 {
            self.tiles.fire[t] = 1;
        }
        self.tiles.blaze[t] = 0.0;
        if self.tiles.pile[t] > 0.0 {
            self.ledger[11] += SWEEPS * self.tiles.pile[t] * self.tiles.pile_dry[t];
            self.shrink_pile(t, SWEEPS * self.tiles.pile[t]);
        }
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            self.plants.biomass[f] *= 1.0 - DROWNS_PLANTS;
        }
        self.mark(t);
    }
}
