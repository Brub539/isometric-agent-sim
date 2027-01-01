//! What people do on a frozen lake: cut a hole in the ice, make a rod beside it, and hold it into the water below.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;

impl World {
    /// The hole that i stands at.
    pub fn at_hole(&self, i: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(self.tile(i));
        let near = |&k: &usize| {
            usize::try_from(self.holes.tile[k]).is_ok_and(|t| {
                let (u, v) = self.map.grid.place(t);
                (x - u).abs().max((y - v).abs()) <= 1
            })
        };
        let all = (0..self.holes.len()).filter(near);
        all.max_by(|&p, &q| self.holes.open[p].total_cmp(&self.holes.open[q]))
    }

    /// Cuts at the hole beside i, or begins one where i stands. Only a sharp tool gets through ice.
    pub(crate) fn cut_hole(&mut self, i: usize) -> f64 {
        let t = self.tile(i);
        if self.agents.tool[i] < ICE_PICK || self.agents.boat[i] >= 0 {
            return 0.0;
        }
        let k = match self.at_hole(i) {
            Some(k) => k,
            None if self.tiles.ice[t] && !self.map.floored(t) => {
                let k = (0..self.holes.len()).find(|&k| self.holes.tile[k] < 0).unwrap_or_else(|| self.holes.push());
                self.holes.tile[k] = t as i32;
                k
            }
            None => return 0.0,
        };
        let work = self.ice_work(self.holes.tile[k] as usize);
        let some = (0.3 + 0.7 * self.edge(i)) * self.agents.mass[i] / work;
        self.holes.open[k] = (self.holes.open[k] + some).min(1.0);
        self.holes.used[k] = self.tick;
        // Ice is softer than wood.
        self.blunt(i, CARVING / 3.0);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Holds a rod through the ice, or makes one from what is at hand.
    pub(crate) fn at_the_hole(&mut self, i: usize, act: u8) -> f64 {
        let Some(k) = self.at_hole(i).filter(|&k| self.holes.open[k] >= HOLE_OPEN) else { return 0.0 };
        self.holes.used[k] = self.tick;
        self.agents.worked[i] = true;
        if act == TWINE {
            self.holes.rod_done[k] += (0.4 + 0.6 * self.edge(i)) * self.pace_at(i, WOODWORK) / ROD_WORK;
            if self.holes.rod_done[k] >= 1.0 {
                (self.holes.rods[k], self.holes.rod_done[k]) = (self.holes.rods[k] + 1.0, 0.0);
            }
            self.practise(i, WOODWORK);
            self.blunt(i, CARVING / 4.0);
            return WORK_COST;
        }
        if act != ANGLE || self.holes.lines[k] as f64 >= self.holes.rods[k].ceil().min(HOLE_LINES) {
            return 0.0;
        }
        self.holes.lines[k] += 1;
        let spent = ANGLING * WORK_COST;
        let (x, y) = self.map.grid.centre(self.holes.tile[k] as usize);
        let v = &self.fishery.shoals;
        let near = |s: &usize| self.bites_through_ice(*s) && (v.x[*s] - x).hypot(v.y[*s] - y) <= HOLE_DRAWS;
        let Some(s) = (0..v.len()).filter(near).max_by(|&p, &q| self.yields(p, 1, false).total_cmp(&self.yields(q, 1, false))) else {
            return spent;
        };
        let (kind, share) = (v.kind[s], (v.fish[s] / v.full[s]).sqrt());
        let fish = &FISH_KINDS[kind as usize];
        // In winter nobody digs up worms. The first one takes a bare hook, and pieces of it bring the others. What is
        // left of it lies by the hole for a while.
        let bait = PIECE * fish.bait;
        let has = self.agents.held[i] > bait && self.agents.held_look[i] == A_FISH as i8;
        let left = self.holes.landed[k] >= 0 && self.tick - self.holes.landed_at[k] < SCRAPS_LAST;
        if self.fishery.dice.unit() >= fish.bites * share * if has || left { 1.0 } else { BARE_HOOK } {
            return spent;
        }
        if has && !left {
            self.use_held(i, bait);
        }
        self.agents.got_on[i] = self.tick;
        let off = self.fishery.dice.unit() < fish.breaks / self.holes.lines_were[k].max(1) as f64;
        self.holes.rods[k] = (self.holes.rods[k] - if off { 0.5 } else { fish.wears }).max(0.0);
        if off {
            return WORK_COST;
        }
        self.fishery.shoals.fish[s] -= 1.0;
        (self.holes.landed[k], self.holes.landed_at[k]) = (kind as i32, self.tick);
        let room = ON_A_POLE * self.arms_full(i) - self.agents.held[i];
        let food = Food { look: A_FISH, amount: fish.food.min(room), toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 };
        if food.amount > 0.0 && (self.agents.held_look[i] < 0 || self.agents.held_look[i] == A_FISH as i8) {
            self.hold_more(i, food, Whose::Nobody);
        }
        WORK_COST
    }
}
