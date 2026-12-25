//! Fresh water that is used up. Rain runs down from pool to pool, heat and thirst empty them, frost
//! closes those that stand still.

use crate::constants::*;
use crate::simulation::World;

pub fn knob(n: &str, v: f64) -> f64 {
    std::env::var(n).map_or(v, |x| x.parse().unwrap())
}
impl World {
    pub fn begin_water(&mut self) {
        self.waters = self.map.pools.iter().map(|p| p.tiles.len() as f64).collect();
    }

    /// Once every SOIL_EVERY ticks: rain in, what is too much on to the next pool, heat out.
    pub fn renew_water(&mut self) {
        let wetness = self.wetness();
        let mut arrives = vec![0.0; self.waters.len()];
        for k in 0..self.waters.len() {
            let pool = &self.map.pools[k];
            let (tiles, down) = (pool.tiles.len() as f64, pool.down);
            let heat = self.growing_warmth(pool.tiles[0] as usize);
            let dries = knob("EV", EVAPORATION) * (0.2 + heat) * self.waters[k].min(tiles);
            let level =
                self.waters[k] + arrives[k] + knob("RF", RAINFED) * pool.rain * wetness - dries;
            let over = (level - tiles).max(0.0);
            if let Some(n) = down {
                arrives[n] += over;
            }
            self.waters[k] = level.clamp(0.0, tiles);
            if over > 0.0 && wetness > FLOODS_ABOVE {
                self.flood(k);
            }
            self.show_water(k);
        }
    }

    /// A pool shrinks to its lowest tiles, and may freeze over.
    fn show_water(&mut self, k: usize) {
        let fz = knob("FZ", FREEZING);
        let left = self.waters[k].ceil() as usize;
        for j in 0..self.map.pools[k].tiles.len() {
            let t = self.map.pools[k].tiles[j] as usize;
            let cold = self.map.warmth[t] + self.climate[0] + SEASON_SWING * self.season();
            let ice = self.map.pools[k].still && cold < fz && self.set.has(TEMPERATURE);
            let state = (j < left && !ice, j < left && ice);
            if state != (self.tiles.wet[t], self.tiles.ice[t]) {
                (self.tiles.wet[t], self.tiles.ice[t]) = state;
                self.mark(t);
            }
        }
    }

    /// High water leaves mud on its banks, which feeds the soil, and spoils stores in caverns. What it does to homes: `age_homes`.
    fn flood(&mut self, k: usize) {
        let grid = self.map.grid;
        for j in 0..self.map.pools[k].tiles.len() {
            grid.sides(self.map.pools[k].tiles[j] as usize, |n| {
                if self.map.kind[n] > FRESH {
                    if self.map.cave[n] && self.tiles.pile_look[n] >= 0 {
                        self.shrink_pile(n, 0.5 * self.tiles.pile[n]);
                    }
                    self.tiles.rich[n] = (self.tiles.rich[n] + SILT).min(1.0);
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
        let open = |n: usize| self.tiles.wet[n] || (self.tiles.ice[n] && breaks());
        let mut found = open(t).then_some(t);
        self.map.grid.sides(t, |n| found = found.or_else(|| open(n).then_some(n)));
        found
    }

    /// Takes water out of the pool that a tile belongs to.
    pub fn draw(&mut self, t: usize, amount: f64) {
        let k = self.map.pool[t] as usize;
        self.waters[k] = (self.waters[k] - amount / POOLFUL).max(0.0);
    }
}
