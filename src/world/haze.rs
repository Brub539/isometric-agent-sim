//! What hides people from each other without standing in the way: the tall reeds of a swamp, and fog, which comes up
//! from the water before dawn when the night was calm, and is gone when the sun stands high.

use crate::constants::*;
use crate::simulation::World;

/// A bank of fog: where its middle is, and how far it reaches, in tiles.
pub type Fog = [f64; 3];

impl World {
    pub fn begin_haze(&mut self) {
        if !self.map.bog.is_empty() || self.wonders & FOGS != 0 && self.map.grid.w.min(self.map.grid.h) >= GREAT {
            self.haze = vec![[0; 2]; self.map.kind.len()];
            self.look_through_haze();
        }
    }

    /// Tiles from which on somebody on `from` can't see what is on `to`, or more than anybody sees.
    #[inline]
    pub fn sees_through(&self, from: usize, to: usize) -> f64 {
        let Some(there) = self.haze.get(to) else { return f64::MAX };
        let least = |a: u8, b: u8| if a == 0 { b } else if b == 0 { a } else { a.min(b) };
        // Out of the reeds one sees well, and into them badly. Fog is the same from both sides.
        match least(least(there[0], there[1]), self.haze[from][1]) {
            0 => f64::MAX,
            far => far as f64,
        }
    }

    /// How many times more often than elsewhere one falls ill on tile t.
    pub fn bad_air(&self, t: usize) -> f64 {
        let warm = self.map.warmth[t] + self.climate[0] + SEASON_SWING * self.season() > FEVER_FROM;
        if warm && self.map.bog.binary_search(&(t as u32)).is_ok() { BOG_FEVER } else { 1.0 }
    }

    /// How thick fog is at this hour, from 0 to 1.
    pub fn fog_now(&self) -> f64 {
        let hour = (self.tick % DAY) as f64 / DAY as f64;
        let hour = if hour > 0.5 { hour - 1.0 } else { hour };
        let rises = ((hour - FOG_HOURS.0) / 0.06).clamp(0.0, 1.0);
        rises * ((FOG_HOURS.1 - hour) / 0.07).clamp(0.0, 1.0)
    }

    /// Fog comes and goes. Call it as often as the soil is looked after.
    pub(super) fn drift_fog(&mut self) {
        if self.haze.is_empty() || self.wonders & FOGS == 0 {
            return;
        }
        let evening = self.tick % DAY == (FOG_HOURS.0 * DAY as f64) as i32 + DAY;
        if evening && self.set.has(WEATHER) {
            let odds = FOG_ODDS * (1.0 - 0.7 * self.season()) * self.wetness().min(1.2);
            let comes = self.weather == [0, 0] && self.rng.unit() < odds;
            let banks = if comes { 3 + self.rng.below(4) } else { 0 };
            self.fogs = (0..banks).filter_map(|_| self.bank_of_fog()).collect();
        }
        if !self.fogs.is_empty() {
            self.look_through_haze();
            if self.fog_now() == 0.0 && !evening {
                self.fogs.clear();
            }
        }
    }

    /// Somewhere by the water.
    fn bank_of_fog(&mut self) -> Option<Fog> {
        for _ in 0..40 {
            let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
            if self.map.coast[t] || self.map.shore[t] || self.map.bog.binary_search(&(t as u32)).is_ok() {
                let (x, y) = self.map.grid.centre(t);
                return Some([x, y, FOG_REACH.0 + (FOG_REACH.1 - FOG_REACH.0) * self.rng.unit()]);
            }
        }
        None
    }

    /// Works out how far one sees on every tile.
    fn look_through_haze(&mut self) {
        let grid = self.map.grid;
        self.haze.fill([0; 2]);
        for &t in &self.map.bog {
            let reeds = self.map.kind[t as usize] == MARSH && self.tiles.trees[t as usize] >= A_WOOD;
            self.haze[t as usize][0] = if reeds { REEDS_HIDE } else { 0 };
        }
        let thick = self.fog_now();
        for &[x, y, reach] in &self.fogs {
            super::layout::Draft::around(grid, (x, y), reach, |t, far| {
                let here = thick * (2.5 * (1.0 - far / reach)).min(1.0);
                if here > 0.15 {
                    let sees = SIGHT as f64 - (SIGHT as f64 - IN_FOG) * here;
                    let old = self.haze[t][1];
                    let new = sees.round() as u8;
                    self.haze[t][1] = if old == 0 { new } else { old.min(new) };
                }
            });
        }
    }
}
