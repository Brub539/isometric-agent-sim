//! What people know of the ways below around them, and of what there is to be had.

use super::senses::{raise, Senses};
use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;
use crate::world::below::ways::head_class;

impl World {
    /// Could i dig at all: has it a pickaxe, or what it takes to make one? Nobody takes a baby along.
    pub(crate) fn could_dig(&self, i: usize) -> bool {
        let a = &self.agents;
        let t = self.tile(i);
        let baby = || a.children[i] > 0 && (0..a.len()).any(|j| a.carried[j] && a.mother_row[j] == i as i32 && a.energy[j] > 0.0);
        let makes = || (a.tool[i] >= PICK || self.map.stones[t] >= 0) && (self.map.wood[t] >= 0 || self.has_wood(i, 0.4));
        a.age[i] >= WORKS_FROM.max(ADULT / 2) && (a.pick[i] >= 2.0 * PICK_LEAST || makes()) && !baby()
    }

    /// One way in, and one kind of ore behind it, each time other ones: so everybody gets to see many, and a mind can
    /// wait for what it wants. Of two that the lot falls on it is the one that takes less time.
    pub fn sense_mines(&self, i: usize, here: usize, out: &mut Senses) {
        let a = &self.agents;
        if self.below.doors.is_empty() {
            return;
        }
        // It occurs to those who are fed, by day, and not each time. Whoever goes on with such work needs no telling.
        let lot = ((a.uid[i] as u64) << 32 ^ self.tick as u64 ^ 0xCA7E).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 24;
        let digger = a.pick[i] >= 2.0 * PICK_LEAST;
        let free = a.energy[i] + a.broth[i] >= THINKS_OF_MINES * a.cap[i] && self.light() > 0.3;
        if !free || !digger && (lot >> 32) % 2 > 0 || !self.could_dig(i) {
            return;
        }
        let (x, y) = self.map.grid.place(here);
        let far = |tile: u32| {
            let (u, v) = self.map.grid.place(tile as usize);
            (x - u).abs().max((y - v).abs())
        };
        let class = head_class(if a.pick[i] >= 2.0 * PICK_LEAST { a.pick_of[i].max(a.iron[i]) } else { a.iron[i] });
        let homeless = a.home[i] < 0;
        let useful = |kind: usize| {
            let lode = FIRST_LODE + kind as u8;
            !homeless || World::is_metal(lode) || lode == FLINT
        };
        let doors: Vec<_> = self.below.doors.iter().filter(|d| far(d.tile) <= MINES_IN_MIND).collect();
        let seams = doors.iter().flat_map(|d| {
            let trouble = d.bare as f32;
            d.finds[class].iter().enumerate().filter(|(k, f)| f.cell >= 0 && useful(*k)).map(move |(k, f)| {
                let open = if d.open { 1.0 } else { 0.5 };
                (d.tile, f.cell, k, f.ticks, open, (0.2 * f.soft as f32 + 0.1 * trouble).min(1.0))
            })
        });
        let lying = self.ore_for(i).map(|(t, good)| (t, (good - FIRST_LODE) as usize));
        let lying = lying.filter(|&(t, k)| far(t) <= MINES_IN_MIND && useful(k)).map(|(t, k)| (t, -2 - k as i32, k, 0, 1.0, 0.0));
        let all: Vec<_> = seams.chain(lying).collect();
        let trade = doors.iter().filter(|d| d.open && d.bare + d.trail > 0);
        let pick = |lot: u64| all.get(lot as usize % all.len().max(1));
        let first = pick(lot);
        let other = pick(lot >> 16);
        let Some(&(tile, seam, kind, ticks, open, risk)) = first.into_iter().chain(other).min_by_key(|f| (f.3 + 8 * far(f.0) as u32, f.1)) else {
            // Nothing to dig for, but there may be something to mend.
            if let Some(d) = trade.min_by_key(|d| (far(d.tile), d.cell)) {
                self.offer(out, MOUTH_AT, (i, here), d.tile as usize, false);
            }
            return;
        };
        let near = self.offer(out, MOUTH_AT, (i, here), tile as usize, false);
        let place = &mut out.places[MOUTH_AT];
        place[P_ENTRANCE] = near * open;
        place[P_DEEP] = (ticks as f32 / 300.0).min(1.5);
        place[P_RISK] = risk;
        let (word, much) = use_of(FIRST_LODE + kind as u8).unwrap();
        raise(place, P_FUEL + word, near * much);
        out.seam = seam;
    }

    pub(super) fn feel_mines(&self, i: usize, me: &mut [f32; SELF]) {
        let a = &self.agents;
        me[S_PICK] = (a.pick[i] * (0.4 + 0.6 * a.pick_of[i])) as f32;
        me[S_LODE] = if a.lode[i] > 0 { a.load[i] as f32 } else { 0.0 };
        me[S_BELOW] = (a.below[i] >= 0) as u8 as f32;
    }
}
