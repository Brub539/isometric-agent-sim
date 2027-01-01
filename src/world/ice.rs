//! Great lakes in winter. The ice begins at the shore and grows out over the deep water, and the longer the cold
//! lasts the more it holds. Then the lake that kept two shores apart is the shortest way between them, until spring.

use super::terrain::Land;
use crate::constants::*;
use crate::simulation::World;

impl Land {
    /// Which great lake pool k is, or None for a river or a pond.
    pub fn lake_of(&self, k: usize) -> Option<usize> {
        let first = self.pools[k].tiles[0] as usize;
        self.first.basin.get(first).map(|&lake| lake as usize).filter(|&lake| lake > 0)
    }

    /// Is there ice on tile t that people trust?
    #[inline]
    pub fn is_firm(&self, t: usize) -> bool {
        self.firm.get(t) == Some(&true)
    }
}

impl World {
    pub fn begin_ice(&mut self) {
        let lakes = self.map.first.basin.iter().max().copied().unwrap_or(0) as usize;
        if self.wonders & FROZEN_LAKES != 0 && lakes > 0 && self.set.has(TEMPERATURE) {
            self.frost = vec![0.0; lakes + 1];
            self.map.firm = vec![false; self.map.kind.len()];
        }
    }

    /// How many grown people with free hands the ice on tile t of a lake holds: 0 where there is none.
    pub fn ice_holds(&self, lake: usize, t: usize) -> f64 {
        let frost = self.frost.get(lake).copied().unwrap_or(0.0);
        ((frost - ICE_SPREADS * self.map.deep[t] as f64) / ICE_THICKENS).max(0.0)
    }

    /// The cold of some ticks goes into the lakes, or comes out of them.
    pub(super) fn freeze_lakes(&mut self, ticks: f64) {
        if self.frost.is_empty() {
            return;
        }
        let warmer = SEASON_SWING * self.warm_days() - LAKE_FREEZES;
        let mut turned = vec![];
        for k in 0..self.map.pools.len() {
            let Some(lake) = self.map.lake_of(k) else { continue };
            let pool = &self.map.pools[k];
            let warm = self.map.warmth[pool.tiles[0] as usize] + warmer;
            self.frost[lake] = (self.frost[lake] - warm * ticks).clamp(0.0, THICKEST_ICE);
            let full = self.waters[k].ceil() as usize;
            for (j, t) in pool.tiles.iter().map(|&t| t as usize).enumerate() {
                let firm = j < full && self.ice_holds(lake, t) >= ICE_TRUSTED;
                if firm != self.map.firm[t] {
                    turned.push((t, firm));
                }
            }
        }
        for &(t, firm) in &turned {
            self.map.firm[t] = firm;
        }
        turned.iter().for_each(|&(t, _)| self.move_ways(t));
    }

    /// Ice too thin for i and all it carries gives way under it. The hole is open until the frost next closes it.
    pub(crate) fn tread_on_ice(&mut self, i: usize, t: usize) {
        if self.frost.is_empty() || !self.tiles.ice[t] || self.map.floored(t) {
            return;
        }
        let Some(lake) = self.map.lake_of(self.map.pool[t] as usize) else { return };
        let a = &self.agents;
        let weighs = a.mass[i] + a.load[i] + 0.5 * a.pail[i] + 0.2 * a.held[i];
        if weighs > self.ice_holds(lake, t) {
            (self.tiles.wet[t], self.tiles.ice[t]) = (true, false);
            self.mark(t);
        }
    }
}
