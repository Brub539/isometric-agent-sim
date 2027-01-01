//! Holes that people cut in the ice of frozen lakes. They stay open while somebody uses them and freeze over again
//! when nobody does. Whoever comes by may fish or drink there. The fish go on living under the ice.

use crate::columns::table;
use crate::constants::*;
use crate::simulation::World;

table! {
    /// One row for every hole. One without a tile is an empty row.
    Holes {
        tile: i32 = -1,
        /// How far it is cut, or how far it has not frozen over yet, from 0 to 1.
        open: f64 = 0.0,
        /// Rods that lie beside it, and how far the next one is made.
        rods: f64 = 0.0,
        rod_done: f64 = 0.0,
        /// How many hold a rod there in this tick and did in the last.
        lines: i32 = 0,
        lines_were: i32 = 0,
        /// When somebody last cut, fished or drank there.
        used: i32 = 0,
        /// The row in FISH_KINDS of what was caught there last, and when.
        landed: i32 = -1,
        landed_at: i32 = -1,
    }
}

impl World {
    pub fn hole_at(&self, t: usize) -> Option<usize> {
        self.holes.tile.iter().position(|&n| n == t as i32)
    }

    /// Is there a hole on tile t through which one gets at the water?
    pub fn hole_is_open(&self, t: usize) -> bool {
        self.hole_at(t).is_some_and(|k| self.holes.open[k] >= HOLE_OPEN)
    }

    /// Is there ice on tile t that people trust themselves to?
    pub fn holds_people(&self, t: usize) -> bool {
        self.tiles.ice[t] && (self.map.is_firm(t) || self.lake_here(t).is_none())
    }

    fn lake_here(&self, t: usize) -> Option<usize> {
        let k = usize::try_from(self.map.pool[t]).ok()?;
        self.map.lake_of(k).filter(|_| !self.frost.is_empty())
    }

    /// Ticks in which a grown person with a sharp tool cuts through the ice on tile t.
    pub fn ice_work(&self, t: usize) -> f64 {
        let holds = self.lake_here(t).map_or(ICE_TRUSTED, |lake| self.ice_holds(lake, t));
        HOLE_WORK + ICE_WORK * holds
    }

    /// Frost closes the holes that nobody uses, and thaw takes them all.
    pub fn close_holes(&mut self) {
        for k in 0..self.holes.len() {
            let Ok(t) = usize::try_from(self.holes.tile[k]) else { continue };
            let h = &mut self.holes;
            (h.lines_were[k], h.lines[k]) = (h.lines[k], 0);
            if self.tick - h.used[k] > HOLE_KEPT {
                h.open[k] -= HOLE_FREEZES;
            }
            if h.open[k] <= 0.0 || !self.tiles.ice[t] {
                h.clear(k);
            }
        }
    }

    /// Where i would do best to fish through the ice, and what that is worth, from 0 to about 1: at a hole that is
    /// there already or right above the fish.
    pub fn ice_spot(&self, i: usize) -> Option<(usize, f64)> {
        if !self.fishery.iced || !self.fishery.through_ice {
            return None;
        }
        let v = &self.fishery.shoals;
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let picks = self.agents.tool[i] >= ICE_PICK;
        let mut best: Option<(usize, f64)> = None;
        for s in (0..v.len()).filter(|&s| self.bites_through_ice(s)) {
            let far = (v.x[s] - x).hypot(v.y[s] - y);
            if far > WALKS_OUT {
                continue;
            }
            let near = |t: usize| {
                let (u, w) = self.map.grid.centre(t);
                (u - v.x[s]).hypot(w - v.y[s]) <= HOLE_DRAWS
            };
            let there = |k: &usize| self.holes.tile[*k] >= 0 && near(self.holes.tile[*k] as usize) && self.holes.open[*k] >= HOLE_OPEN;
            let hole = (0..self.holes.len()).find(there).map(|k| self.holes.tile[k] as usize);
            let t = self.shoal_tile(s);
            let Some(spot) = hole.or(Some(t).filter(|_| picks)).filter(|&t| self.holds_people(t)) else { continue };
            let cuts = if hole.is_some() { 0.0 } else { self.ice_work(spot) };
            // There and back and the cutting, next to the time that they fish.
            let worth = self.yields(s, 1, false) / 0.06 * 12.0 / (12.0 + far + 0.2 * cuts);
            if best.is_none_or(|k| worth > k.1) {
                best = Some((spot, worth));
            }
        }
        best
    }

    /// Can fish of shoal s be had through a hole: fish under ice that fit through one, and enough of them?
    pub(crate) fn bites_through_ice(&self, s: usize) -> bool {
        let v = &self.fishery.shoals;
        v.full[s] > 0.0
            && v.fish[s] >= 1.0
            && v.fish[s] > FEW_LEFT * v.full[s]
            && FISH_KINDS[v.kind[s] as usize].food <= FITS_THROUGH
            && self.tiles.ice[self.shoal_tile(s)]
    }
}
