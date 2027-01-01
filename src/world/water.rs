//! Fresh water that is used up. Rain runs down from pool to pool, heat and thirst empty them, frost
//! closes those that stand still.

use crate::constants::*;
use crate::simulation::World;

impl World {
    pub fn begin_water(&mut self) {
        self.waters = self.map.pools.iter().map(|p| p.tiles.len() as f64).collect();
    }

    /// Rain in, what is too much on to the next pool, heat out.
    pub fn renew_water(&mut self) {
        let (wetness, ticks) = (self.wetness(), self.every(SOIL_EVERY) as f64);
        self.springs += (ticks / SPRINGS_MEMORY) * (wetness - self.springs);
        let feeds = SPRINGS * self.springs + (1.0 - SPRINGS) * wetness;
        if self.stirred {
            self.turn_rivers();
        }
        self.freeze_lakes(ticks);
        self.rise_and_fall();
        self.fish_run();
        self.drift_fog();
        let mut arrives = vec![0.0; self.waters.len()];
        for &t in &self.map.springs {
            if let Ok(k) = usize::try_from(self.map.pool[t as usize]) {
                // A hot one steams away faster.
                arrives[k] += ticks * SPRING_GIVES * if self.map.hot.contains(&t) { 2.0 } else { 1.0 };
            }
        }
        for k in 0..self.waters.len() {
            let pool = &self.map.pools[k];
            let (tiles, down) = (pool.tiles.len() as f64, pool.down);
            let heat = self.growing_warmth(pool.tiles[0] as usize);
            let dries = ticks * EVAPORATION * (0.2 + heat) * self.waters[k].min(tiles);
            let level = self.waters[k] + arrives[k] + ticks * RAINFED * pool.rain * feeds - dries;
            let runs = if pool.left { (ticks * RUNS_OFF).min(1.0) * level.max(0.0) } else { 0.0 };
            let level = level - runs;
            self.stirred |= pool.left && level < LAST_DROPS;
            let over = (level - tiles).max(0.0);
            if let Some(n) = down {
                arrives[n] += over + runs;
            }
            self.waters[k] = level.clamp(0.0, tiles);
            if over > 0.0 && wetness > FLOODS_ABOVE {
                self.flood(k);
            }
            self.show_water(k);
        }
    }

    /// A pool shrinks to its lowest tiles, and may freeze over.
    pub(super) fn show_water(&mut self, k: usize) {
        let left = self.waters[k].ceil() as usize;
        let lake = self.map.lake_of(k).filter(|_| !self.frost.is_empty());
        for j in 0..self.map.pools[k].tiles.len() {
            let t = self.map.pools[k].tiles[j] as usize;
            let cold = self.map.warmth[t] + self.climate[0] + SEASON_SWING * self.season();
            let cold = cold + self.map.steams(t, cold);
            let ice = match lake {
                Some(lake) => self.ice_holds(lake, t) > 0.0,
                None => self.map.pools[k].still && cold < FREEZING && self.set.has(TEMPERATURE),
            };
            let state = (j < left && !ice, j < left && ice);
            if state != (self.tiles.wet[t], self.tiles.ice[t]) {
                (self.tiles.wet[t], self.tiles.ice[t]) = state;
                self.shores.stale = true;
                self.mark(t);
            }
        }
    }

    /// High water leaves mud on its banks, which feeds the soil. What it does
    /// to homes: `age_homes`.
    fn flood(&mut self, k: usize) {
        let (grid, mud) = (self.map.grid, self.every(SOIL_EVERY) as f64 * SILT);
        for j in 0..self.map.pools[k].tiles.len() {
            grid.sides(self.map.pools[k].tiles[j] as usize, |n| {
                if self.map.kind[n] > FRESH {
                    self.tiles.rich[n] = (self.tiles.rich[n] + mud).min(1.0);
                }
            });
        }
    }

    /// The tile that i would drink from: here or on one of the four sides. Ice has to be broken
    /// with a tool or melted at a fire.
    pub fn drinks_from(&self, i: usize, t: usize) -> Option<usize> {
        let breaks = || {
            self.agents.tool[i] >= ICE_PICK || self.fire_near(self.agents.x[i], self.agents.y[i])
        };
        let open = |n: usize| self.tiles.wet[n] || self.tiles.ice[n] && (breaks() || self.hole_is_open(n));
        let mut found = open(t).then_some(t);
        self.map.grid.sides(t, |n| found = found.or_else(|| open(n).then_some(n)));
        found
    }

    /// Takes water out of the pool that a tile belongs to.
    pub fn draw(&mut self, t: usize, amount: f64) {
        let Ok(k) = usize::try_from(self.map.pool[t]) else { return };
        self.waters[k] = (self.waters[k] - amount / POOLFUL).max(0.0);
    }
}
