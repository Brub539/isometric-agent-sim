//! Loads that somebody put down: they lie there, and anybody can take them.

use super::mines::Ware;
use super::owners::Whose;
use crate::constants::*;
use crate::simulation::World;

impl World {
    fn heap(&mut self, ware: Ware, t: usize) -> &mut f64 {
        match ware {
            Ware::Wood => &mut self.tiles.heap_wood[t],
            Ware::Stone => &mut self.tiles.heap_stone[t],
            Ware::Ore => &mut self.tiles.heap_ore[t],
            Ware::Earth | Ware::Lode => &mut self.tiles.heap_earth[t],
            Ware::Coal => unreachable!("coal lies in the common list of goods"),
        }
    }

    pub fn heap_of(&self, ware: Ware, t: usize) -> f64 {
        match ware {
            Ware::Wood => self.tiles.heap_wood[t],
            Ware::Stone => self.tiles.heap_stone[t],
            Ware::Ore => self.tiles.heap_ore[t],
            Ware::Earth => self.tiles.heap_earth[t],
            Ware::Coal => self.amount(Good::Coal, self.spot_on(t)),
            Ware::Lode => 0.0,
        }
    }

    /// The nearest heap of this ware that i can see, no further than some tiles.
    pub fn heap_near(&self, i: usize, ware: Ware, reach: f64) -> Option<usize> {
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let far = |t: usize| {
            let (hx, hy) = self.map.grid.centre(t);
            (hx - x).hypot(hy - y)
        };
        let coal = self.lots.iter().filter(|l| ware == Ware::Coal && l.good == Good::Coal).filter_map(|l| self.tile_of(l.spot));
        let there = self.heaps.iter().map(|&t| t as usize).filter(|_| ware != Ware::Coal).chain(coal).filter(|&t| self.heap_of(ware, t) >= 0.25 && self.may_use_heap(i, t));
        let near = there.map(|t| (far(t), t)).filter(|h| h.0 <= reach);
        near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|h| h.1).filter(|&t| self.clear_view(self.tile(i), t))
    }

    /// Whatever i carries of wood, stone, ore or earth goes to the ground here. In the water it is lost.
    pub fn put_down(&mut self, i: usize) {
        self.set_down(i);
        let Some(ware) = self.ware_of(i) else { return };
        let t = self.tile(i);
        let lode = std::mem::take(&mut self.agents.lode[i]);
        if lode > 0 {
            let some = std::mem::take(&mut self.agents.load[i]) + std::mem::take(&mut self.agents.cart[i]);
            (self.agents.cut[i], self.agents.ore[i], self.agents.worked[i]) = (0.0, false, true);
            let whose = match std::mem::take(&mut self.agents.load_whose[i]) {
                _ if !self.miners => self.whose_ore(i),
                0 => self.whose_ore(i),
                code => Whose::from(code),
            };
            self.lay_ore(lode, t, some, whose);
            return;
        }
        let t = if self.is_below(i) { t } else { self.puts_it(ware, t) };
        let (some, cut) = (self.agents.load[i], self.agents.cut[i]);
        (self.agents.load[i], self.agents.cut[i], self.agents.ore[i]) = (0.0, 0.0, false);
        (self.agents.earth[i], self.agents.coal[i]) = (false, false);
        self.agents.worked[i] = true;
        if self.map.kind[t] <= FRESH || self.on_plan && ware == Ware::Wood && some < TWIGS_LEFT {
            return;
        }
        let whose = match std::mem::take(&mut self.agents.load_whose[i]) {
            0 => Whose::House(self.agents.house[i]).code(),
            others => others,
        };
        self.add_to_heap(ware, t, some, cut);
        self.tiles.heap_whose[t] = whose;
    }

    /// Lays loads on the heap on tile t. What finds no room there is lost.
    pub(super) fn add_to_heap(&mut self, ware: Ware, t: usize, some: f64, cut: f64) {
        if some <= 0.0 {
            return;
        }
        if ware == Ware::Coal {
            self.put_goods(Good::Coal, self.spot_on(t), some, Whose::Nobody);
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
        if ware == Ware::Coal {
            return (self.take_goods(Good::Coal, self.spot_on(t), most), 0.0);
        }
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
            // In a lane feet scatter it, and earth with it.
            let lane = self.lane_in_use(t) || matches!(self.meant_for(t), HOMES_HERE | FIELDS_HERE);
            let some = HEAP_ROTS * HEAP * every as f64 * if lane { LANES_CLEAR } else { 1.0 };
            let left = self.tiles.heap_wood[t] - some;
            self.tiles.heap_wood[t] = if left < 0.01 { 0.0 } else { left };
            if lane {
                let left = self.tiles.heap_earth[t] - some;
                self.tiles.heap_earth[t] = if left < 0.01 { 0.0 } else { left };
            }
            if !self.lies_a_heap(t) {
                self.heaps.swap_remove(k);
            }
        }
    }
}
