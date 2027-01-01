//! Rivers that turn. Water always takes the lowest way to the sea. Whoever puts a wall across it, digs a
//! ditch below its surface or heaps up a bank changes which way that is.

use super::rivers::{rivers, Course};
use super::terrain::Grid;
use crate::constants::*;
use crate::simulation::World;

/// Tiles from water within which a change of the ground may turn it.
const NEAR_WATER: i32 = 2;
/// Tiles that may move at once before all ways and views are worked out anew.
const FEW: usize = 24;

impl World {
    /// Something was raised or lowered on tile t. If water is near, it has to find its way again.
    pub(super) fn stir(&mut self, t: usize) {
        if self.stirred || !self.set.has(EARTHWORKS) {
            return;
        }
        let (grid, (x, y)) = (self.map.grid, self.map.grid.place(t));
        let near = |d: i32| -NEAR_WATER <= d && d <= NEAR_WATER;
        let mut around = (-NEAR_WATER..=NEAR_WATER)
            .flat_map(|dy| (-NEAR_WATER..=NEAR_WATER).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| near(dx) && near(dy))
            .filter_map(|(dx, dy)| grid.tile(x + dx, y + dy));
        self.stirred = around.any(|n| self.map.kind[n] == FRESH);
    }

    /// How much water stands on tile t, from 0 to 1.
    pub fn stands_on(&self, t: usize) -> f64 {
        let Ok(k) = usize::try_from(self.map.pool[t]) else { return 0.0 };
        let j = self.map.pools[k].tiles.iter().position(|&n| n as usize == t).unwrap();
        (self.waters[k] - j as f64).clamp(0.0, 1.0)
    }

    /// The same for all tiles at once.
    fn stands_everywhere(&self) -> Vec<f64> {
        let mut all = vec![0.0; self.map.kind.len()];
        for (pool, &water) in self.map.pools.iter().zip(&self.waters) {
            for (j, &t) in pool.tiles.iter().enumerate() {
                all[t as usize] = (water - j as f64).clamp(0.0, 1.0);
            }
        }
        all
    }

    /// Finds the way of all waters anew, as the ground and the walls are now. What water there is stays
    /// where it is, and an old bed runs dry bit by bit.
    pub fn turn_rivers(&mut self) {
        self.stirred = false;
        let (grid, first) = (self.map.grid, self.map.first.clone());
        let (mut heights, mut level) = (first.heights.clone(), first.level.clone());
        for &t in &self.map.shaped {
            let (t, dug) = (t as usize, self.map.dug[t as usize]);
            let higher = dug as f64 / EARTH_LEVEL as f64 * first.unit;
            heights[t] = (heights[t] + higher).max(first.sea + 0.1 * first.unit);
            level[t] = (level[t] + dug / EARTH_LEVEL).max(1);
        }
        // Through a doorway water runs as well.
        let mut dams = vec![];
        for k in 0..self.works.len() {
            let loads = self.works.wood[k] + self.works.stone[k];
            let t = self.works.tile[k] as usize;
            if loads > 0.0 && !self.works.gate[k] && heights[t] > first.sea {
                let rise = loads.ceil() * LOAD_RISE;
                heights[t] += rise * first.unit;
                dams.push((t as u32, level[t] + rise as i8));
            }
        }
        let mut ditches = vec![false; heights.len()];
        for &t in self.map.shaped.iter().filter(|&&t| self.map.dug[t as usize] < 0) {
            ditches[t as usize] = true;
        }
        let course = Course {
            enough: Some(first.enough),
            lakes: &first.lakes,
            dams: &dams,
            ditches: &ditches,
            beds: &first.beds,
        };
        let water = rivers(grid, &heights, first.sea, &first.rain, &mut level, course);
        let mut stood = self.stands_everywhere();
        for &(t, _) in &dams {
            give_way(grid, &mut stood, t as usize, &water.fresh);
        }
        let was = std::mem::take(&mut self.map.kind);
        let left: Vec<bool> =
            (0..was.len()).map(|t| !water.fresh[t] && stood[t] >= LAST_DROPS).collect();
        for t in (0..was.len()).filter(|&t| left[t]) {
            level[t] = level[t].min(self.map.level[t]);
        }
        self.map.kind = was.clone();
        self.map.run(&water, &left);
        self.waters = (self.map.pools.iter())
            .map(|pool| pool.tiles.iter().map(|&t| stood[t as usize]).sum())
            .collect();
        let before = std::mem::replace(&mut self.map.level, level);
        let moved: Vec<usize> =
            (0..was.len()).filter(|&t| before[t] != self.map.level[t]).collect();
        for &t in &moved {
            self.map.warmth[t] = SEA_TEMPERATURE - LAPSE * self.map.level[t] as f64;
        }
        let turned: Vec<usize> = (0..was.len())
            .filter(|&t| was[t] != SEA && (water.fresh[t] || left[t]) != (was[t] == FRESH))
            .collect();
        for &t in &turned {
            self.cover_or_clear(t);
        }
        for k in 0..self.waters.len() {
            self.show_water(k);
        }
        if moved.len() + turned.len() > FEW {
            self.see_anew();
            self.renew_ways();
        } else {
            moved.iter().for_each(|&t| self.see_past(t, true));
            moved.iter().chain(&turned).for_each(|&t| self.move_ways(t));
        }
        if !turned.is_empty() {
            self.map.find_wood();
        }
        moved.iter().chain(&turned).for_each(|&t| self.mark(t));
        self.turns += 1;
        self.shores.stale = true;
    }

    /// Tile t has become the bed of some water, or is dry land again.
    fn cover_or_clear(&mut self, t: usize) {
        if self.map.kind[t] == FRESH {
            (self.tiles.wet[t], self.tiles.ice[t]) = (false, false);
            let ground = self.map.ground(t, self.climate[0], 1.0 + self.climate[1]);
            self.map.kind[t] = if self.set.has(STOCKS) { self.stands(t, ground) } else { ground };
            self.tiles.rich[t] = 0.6; // mud
            return;
        }
        self.set_trees(t, 0.0);
        if self.tiles.plant_at[t] >= 0 && self.map.props[t] < BED {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        if self.tiles.home[t] < 0 && !self.map.floored(t) {
            (self.tiles.pile[t], self.tiles.pile_look[t]) = (0.0, -1);
        }
        (self.tiles.pit[t], self.tiles.pit_look[t]) = (0.0, -1);
        (self.tiles.grass[t], self.tiles.tilled[t], self.tiles.worn[t]) = (0.0, 0.0, 0.0);
        self.map.kind[t] = FRESH;
        self.map.woodland[t] = false;
    }
}

/// What stood where there is a wall now goes beside it.
fn give_way(grid: Grid, stood: &mut [f64], t: usize, fresh: &[bool]) {
    let some = std::mem::take(&mut stood[t]);
    if some <= 0.0 {
        return;
    }
    let mut beside = vec![];
    grid.sides(t, |n| beside.extend(fresh[n].then_some(n)));
    for &n in &beside {
        stood[n] += some / beside.len() as f64;
    }
}
