//! Ground that nature itself raises or lowers: a slope that slides, a fault that breaks. Unlike what people dig, it
//! stays so.

use crate::constants::*;
use crate::simulation::World;

/// Tiles that may move at once before all ways and views are worked out anew.
const FEW: usize = 24;

impl World {
    /// Raises tiles by so many levels, or lowers them with a number below 0. Where there is water near by it finds
    /// its way anew at the next look at it.
    pub(super) fn raise_land(&mut self, moves: &[(usize, i32)]) {
        let first = std::sync::Arc::make_mut(&mut self.map.first);
        for &(t, by) in moves {
            first.heights[t] = (first.heights[t] + by as f64 * first.unit).max(first.sea + 0.1 * first.unit);
            first.level[t] = (first.level[t] as i32 + by).max(1) as i8;
            self.map.level[t] = (self.map.level[t] as i32 + by).max(1) as i8;
            self.map.warmth[t] = SEA_TEMPERATURE - LAPSE * self.map.level[t] as f64;
        }
        if moves.len() > FEW {
            self.see_anew();
            self.renew_ways();
        }
        for &(t, _) in moves {
            if moves.len() > FEW {
                self.mark(t);
                self.check_ladders(t);
            } else {
                self.ground_moved(t);
            }
            self.stir(t);
        }
        self.moved_above(&moves.iter().map(|m| m.0).collect::<Vec<_>>());
        self.turns += 1;
        self.shores.stale = true;
    }

    /// Something heavy comes down on tile t: earth, or lava. Nothing that stands or lies there is left.
    pub(super) fn bury_under(&mut self, t: usize) {
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            self.uproot(f);
        }
        self.set_trees(t, 0.0);
        self.set_fallen(t, 0.0);
        (self.tiles.grass[t], self.tiles.tilled[t], self.tiles.worn[t]) = (0.0, 0.0, 0.0);
        self.tiles.fire[t] = self.tiles.fire[t].min(1);
        self.tiles.blaze[t] = 0.0;
        (self.tiles.pile[t], self.tiles.pile_look[t]) = (0.0, -1);
        if let Some(h) = self.home_on(t) {
            self.homes.strength[h] = 1e-9; // what is left falls in when homes age
        }
        if let Some(k) = self.work_on(t) {
            self.wear_work(k, self.works.wood[k], self.works.stone[k], -1);
        }
        for b in 0..self.boats.len() {
            if self.boats.number[b] >= 0 && self.boat_tile(b) == t && !self.floats(t) {
                self.boats.sound[b] = 0.0; // one on the stocks or laid dry; it goes when boats are looked after
            }
        }
        self.clear_post(t);
        self.mark(t);
    }

    /// Hurts everybody on those tiles by so much, and wakes them.
    pub(super) fn strike_on(&mut self, tiles: &[usize], harm: f64, why: u8) {
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && tiles.contains(&self.ground(i)) {
                self.agents.asleep[i] = 0;
                self.agents.hurt[i] += harm;
                if self.agents.hurt[i] >= 1.0 {
                    self.die(i, why);
                }
            }
        }
    }
}
