//! What people do for a village rather than for themselves: carrying, standing guard, and fetching what is due
//! to them. Walls, homes, barrels and firewood are the same work as at home.

use super::*;
use crate::world::mines::Ware;

/// Food in the hands or in the store that is too little to bother with.
const CRUMBS: f64 = 0.05;

impl World {
    /// Stands i in the store of its village with nothing more due to it? Whoever goes on taking then steals, and
    /// that is a choice of its own.
    pub(super) fn has_had_its_share(&self, i: usize) -> bool {
        self.at_store(i).is_some_and(|v| self.allowance(i, v) < CRUMBS)
    }

    /// Brings a load of this ware to a tile and puts it down there.
    pub(super) fn haul(&mut self, i: usize, at: usize, ware: Ware) -> Do {
        if self.agents.goal_did[i] > 0 && self.agents.gave_at[i] == self.tick - 1 {
            return Do::Done;
        }
        if ware == Ware::Ore && self.ware_of(i) != Some(ware) {
            if let Some(next) = self.sharpen(i, 1.5 * PICK) {
                return next;
            }
        }
        if let Some(next) = self.fetch(i, ware, 1.0) {
            return next;
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.agents.gave_at[i] = self.tick;
        self.work(i, PUT_DOWN)
    }

    /// Stays at a place, and strikes at whoever breaks in there or carries off what is not theirs.
    pub(super) fn stand_guard(&mut self, i: usize, at: usize) -> Do {
        let h = self.home_on(at);
        let foe = self.enemy(i).map(|e| e.0).filter(|&j| {
            let stranger = h.is_some_and(|h| !self.belongs(j, h));
            let loot = self.agents.held[j] > 0.0 && h.is_some_and(|h| self.agents.held_whose[j] == self.whose_home(h).code());
            stranger && (loot || self.raided(h.unwrap()))
        });
        if foe.is_some() {
            return self.work(i, HIT);
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.now_does(i, WAITS);
        Do::Act(REST)
    }

    /// Sets young trees on a tile, out of the wood that it brings, as long as there is room.
    pub(super) fn plant_trees(&mut self, i: usize, at: usize) -> Do {
        // One load is enough for a tile. Nobody cuts down again what they have just set.
        let begun = self.tiles.trees[at] > self.agents.goal_had[i] + 1e-6;
        if begun && !self.has_wood(i, CUTTINGS) {
            return Do::Done;
        }
        if begun && !self.takes_trees(at) {
            return Do::Done;
        }
        if !begun {
            if !self.wants_trees(at) {
                return Do::Stuck;
            }
            if let Some(next) = self.fetch(i, Ware::Wood, 1.0) {
                return next;
            }
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.work(i, SET_TREE)
    }

    /// Fetches what is due to it from the store on this tile.
    pub(super) fn collect(&mut self, i: usize, at: usize) -> Do {
        if self.agents.held[i] >= 0.95 * self.arms_full(i) {
            return Do::Done;
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.at_store(i).is_none() || self.has_had_its_share(i) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        if self.agents.load[i] > 0.0 {
            return Do::Act(PUT_DOWN);
        }
        if !self.takes_food(i, self.within_reach(i, at)) && self.can(i, EAT_HELD) {
            return Do::Act(EAT_HELD);
        }
        self.now_does(i, FETCHES_FOOD);
        self.work(i, TAKE)
    }
}
