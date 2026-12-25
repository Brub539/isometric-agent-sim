//! Raising walls, doors and towers, and bringing them down.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Puts loads of wood and stone on tile t, for whoever `owner` is (a row), or takes them away with
    /// numbers below 0. With nothing left the tile is free again.
    pub fn pile_up(&mut self, t: usize, wood: f64, stone: f64, gate: bool, owner: Option<usize>) {
        let k = self.work_on(t).unwrap_or_else(|| self.found_work(t));
        let before = (self.rise(t), self.works.gate[k]);
        self.works.wood[k] = (self.works.wood[k] + wood).clamp(0.0, MOST_WOOD);
        let most = MOST_LOADS - self.works.wood[k];
        self.works.stone[k] = (self.works.stone[k] + stone).clamp(0.0, most);
        if gate {
            (self.works.gate[k], self.works.door[k]) = (true, 1.0);
        }
        if let Some(i) = owner {
            self.works.owner[k] = self.agents.uid[i];
            self.works.family[k] = self.agents.line[i];
            self.works.household[k] = self.agents.home[i];
        }
        if self.works.wood[k] + self.works.stone[k] < 1e-6 {
            self.works.clear(k);
            self.tiles.work[t] = -1;
        }
        if before != (self.rise(t), self.work_on(t).is_some_and(|k| self.works.gate[k])) {
            self.way_changed(t);
        }
    }

    fn found_work(&mut self, t: usize) -> usize {
        if self.tiles.plant_at[t] >= 0 {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        let empty =
            (0..self.works.len()).find(|&k| self.works.wood[k] + self.works.stone[k] <= 0.0);
        let k = empty.unwrap_or_else(|| self.works.push());
        self.works.clear(k);
        self.works.tile[k] = t as u32;
        self.works.since[k] = self.tick;
        self.tiles.work[t] = k as i32;
        k
    }

    /// Takes something off a door. What is broken lets everybody through.
    pub fn harm_door(&mut self, k: usize, harm: f64) {
        let before = self.works.door[k];
        self.works.door[k] = (before - harm).max(0.0);
        if before > 0.0 && self.works.door[k] <= 0.0 {
            self.way_changed(self.works.tile[k] as usize);
        }
    }

    /// Is there anything raised on this tile or on one of the eight around it?
    pub fn beside_wall(&self, t: usize) -> bool {
        if self.works.tile.is_empty() {
            return false;
        }
        let (x, y) = self.map.grid.place(t);
        let raised = |a: usize| {
            self.map
                .grid
                .tile(x + STEP_X[a], y + STEP_Y[a])
                .is_some_and(|n| self.tiles.work[n] >= 0)
        };
        (0..AROUND).any(raised)
    }

    /// Ways and views around tile t have to be worked out anew.
    pub fn way_changed(&mut self, t: usize) {
        let World { map, tiles, works, views, paths, .. } = self;
        let rise = |t: usize| match tiles.work[t] {
            k if k >= 0 => (works.wood[k as usize] + works.stone[k as usize]).ceil() as i32,
            _ => 0,
        };
        let floor = |t: usize| match tiles.work[t] {
            k if k >= 0 && works.gate[k as usize] => 0,
            _ => rise(t),
        };
        views.changed(map.grid, &map.level, t, rise, floor);
        paths.changed(
            map.grid,
            t,
            works
                .tile
                .iter()
                .zip(&works.wood)
                .zip(&works.stone)
                .any(|((&at, wood), stone)| at as usize == t && wood + stone > 0.0),
        );
        self.mark(t);
    }
}
