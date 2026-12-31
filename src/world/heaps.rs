//! Loads that somebody put down: they lie there, and anybody can take them.

use super::mines::Ware;
use crate::constants::*;
use crate::simulation::World;

impl World {
    fn heap(&mut self, ware: Ware, t: usize) -> &mut f64 {
        match ware {
            Ware::Wood => &mut self.tiles.heap_wood[t],
            Ware::Stone => &mut self.tiles.heap_stone[t],
            Ware::Ore => &mut self.tiles.heap_ore[t],
            Ware::Earth => &mut self.tiles.heap_earth[t],
        }
    }

    pub fn heap_of(&self, ware: Ware, t: usize) -> f64 {
        match ware {
            Ware::Wood => self.tiles.heap_wood[t],
            Ware::Stone => self.tiles.heap_stone[t],
            Ware::Ore => self.tiles.heap_ore[t],
            Ware::Earth => self.tiles.heap_earth[t],
        }
    }

    /// The nearest heap of this ware that i can see, no further than some tiles.
    pub fn heap_near(&self, i: usize, ware: Ware, reach: f64) -> Option<usize> {
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let far = |t: usize| {
            let (hx, hy) = self.map.grid.centre(t);
            (hx - x).hypot(hy - y)
        };
        let there = self.heaps.iter().map(|&t| t as usize).filter(|&t| self.heap_of(ware, t) >= 0.25 && self.may_use_heap(i, t));
        let near = there.map(|t| (far(t), t)).filter(|h| h.0 <= reach);
        near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|h| h.1).filter(|&t| self.clear_view(self.tile(i), t))
    }

    /// Whatever i carries of wood, stone, ore or earth goes to the ground here. In the water it is lost.
    pub fn put_down(&mut self, i: usize) {
        let Some(ware) = self.ware_of(i) else { return };
        let t = self.tile(i);
        let (some, cut) = (self.agents.load[i], self.agents.cut[i]);
        (self.agents.load[i], self.agents.cut[i], self.agents.ore[i]) = (0.0, 0.0, false);
        self.agents.earth[i] = false;
        self.agents.worked[i] = true;
        if self.map.kind[t] <= FRESH {
            return;
        }
        if !self.lies_a_heap(t) {
            self.heaps.push(t as u32);
        }
        let heap = self.heap(ware, t);
        *heap = (*heap + some).min(HEAP);
        if ware != Ware::Wood {
            self.tiles.heap_cut[t] = self.tiles.heap_cut[t].max(cut);
        }
    }

    pub fn lies_a_heap(&self, t: usize) -> bool {
        let g = &self.tiles;
        g.heap_wood[t] + g.heap_stone[t] + g.heap_ore[t] + g.heap_earth[t] > 0.0
    }

    /// Somebody takes up to so much of a load off the heap. Returns how much it was, and how far it is worked.
    pub(super) fn off_the_heap(&mut self, ware: Ware, t: usize, most: f64) -> (f64, f64) {
        let heap = self.heap(ware, t);
        let some = heap.min(most);
        *heap -= some;
        if *heap < 0.01 {
            *heap = 0.0;
        }
        let cut = if ware == Ware::Wood { 0.0 } else { std::mem::take(&mut self.tiles.heap_cut[t]) };
        if !self.lies_a_heap(t) {
            self.heaps.retain(|&h| h != t as u32);
        }
        (some, cut)
    }

    /// Wood that lies about rots.
    pub(crate) fn rot_heaps(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.heaps.is_empty() || self.tick % every != 0 {
            return;
        }
        for k in (0..self.heaps.len()).rev() {
            let t = self.heaps[k] as usize;
            let left = self.tiles.heap_wood[t] - HEAP_ROTS * HEAP * every as f64;
            self.tiles.heap_wood[t] = if left < 0.01 { 0.0 } else { left };
            if !self.lies_a_heap(t) {
                self.heaps.swap_remove(k);
            }
        }
    }
}
