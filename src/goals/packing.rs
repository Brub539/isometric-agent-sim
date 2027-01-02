//! Before a long way people see to their pack: water from the shore, food from home, from the store of their village or from what grows
//! beside them, and whoever has no pack makes one if there is something near to make it of. It is one of the steps of whatever they set out
//! for, like a torch for a mine. Nobody has to do it: who finds nothing in time goes without.

use super::*;
use crate::agent::weapons::Craft;

impl World {
    /// Is i about to go somewhere for something that can wait for a while?
    fn sets_out(&self, i: usize) -> bool {
        let a = &self.agents;
        let urgent = matches!(
            a.goal[i],
            IDLE | NAP | WATER | MEAL | FEED | VISIT | COURT | ATTACK | JOIN | ANSWER_FIRE | SOUND_ALARM | CARRY_OFF | BURY | BURY_IN_BEAST | COLLECT | PUT_BY | PICK_UP
        );
        self.has_packs && !urgent && a.age[i] >= HIRED_FROM && a.goal_at[i] >= 0
    }

    /// The water and the energy that i will lack on its way there and back, by what it has in itself and what such a way takes: 0 if it
    /// has enough.
    pub fn will_lack(&self, i: usize) -> [f64; 2] {
        if !self.sets_out(i) {
            return [0.0; 2];
        }
        let a = &self.agents;
        let stays = STAYS[!(World::is_mining(a.goal[i]) || a.goal[i] == GUARD) as usize];
        let ticks = 2.0 * TICKS_A_TILE / self.walks_at * self.gap_to(i, a.goal_at[i] as usize) + stays;
        let water = a.water[i] - ticks * self.dries * WORK_DRIES * WATER_LOSS;
        let food = a.energy[i] + a.broth[i] - ticks * self.burns * WORK_BURNS * BASAL_COST * a.mass[i];
        [(BACK_WITH[0] * WATER_FULL - water).max(0.0), (BACK_WITH[1] * a.cap[i] - food).max(0.0)]
    }

    /// Does food lie or grow here that fits into the pack of i?
    pub(super) fn packs_here(&self, i: usize) -> bool {
        self.has_pack(i) && self.stowable(i).is_some()
    }

    /// The next thing to do for its pack before i sets out, or None once that is as good as it gets.
    pub(super) fn packs_first(&mut self, i: usize, at: usize) -> Option<Do> {
        let a = &self.agents;
        if !self.has_packs || a.packed_for[i] == a.goal_since[i] {
            return None;
        }
        let may = self.sets_out(i) && self.tick - a.goal_since[i] <= PACKS_FOR && a.boat[i] < 0 && a.bears[i] < 0 && a.load[i] <= 0.0 && !a.cask[i];
        // Whoever has done nothing for it yet is where it was.
        let fresh = if a.goal_step[i] == PACKS { (-1, 0, -1, 0, 0) } else { (a.goal_to[i], a.bumps[i], a.detour[i], a.seeks[i], a.makes[i]) };
        // Whatever can't be had is done without.
        if let Some(Do::Act(act)) = if may { self.sees_to_pack(i, at) } else { None } {
            self.now_does(i, PACKS);
            return Some(Do::Act(act));
        }
        let a = &mut self.agents;
        a.packed_for[i] = a.goal_since[i];
        (a.goal_to[i], a.bumps[i], a.detour[i], a.seeks[i], a.makes[i]) = fresh;
        None
    }

    fn sees_to_pack(&mut self, i: usize, at: usize) -> Option<Do> {
        let t = self.tile(i);
        let sews = self.agents.makes[i] == 1 + Craft::Pack as u8;
        if self.agents.pack[i] < if sews { 1.0 } else { PACK_WORN } && (sews || self.gap_to(i, at) >= FAR_OFF) {
            if let Some(next) = self.makes_pack(i) {
                return Some(next);
            }
        }
        if !self.has_pack(i) {
            return None;
        }
        let [water, food] = self.will_lack(i);
        if self.agents.skin[i] < water.min(0.9 * self.skin_holds(i)) {
            if self.fills_skin(i, t) {
                return Some(Do::Act(PACK_UP));
            }
            let shore = self.nearest_around(t, PACKS_WITHIN, |n| self.is_shore(n) && self.drinks_from(i, n).is_some());
            if let Some(next) = shore.and_then(|n| self.walk_to(i, n)).filter(|n| matches!(n, Do::Act(_))) {
                return Some(next);
            }
        }
        if self.agents.pack_food[i] < (food / PLANT_ENERGY).min(0.9 * self.pack_holds(i)) {
            if self.packs_here(i) {
                return Some(Do::Act(PACK_UP));
            }
            return self.larder_near(i).and_then(|n| self.walk_to(i, n));
        }
        None
    }

    /// Where i gets food for the way: at home, or out of the store if that can spare some.
    fn larder_near(&self, i: usize) -> Option<usize> {
        let t = self.tile(i);
        let near = |n: usize| n != t && self.gap_to(i, n) <= PACKS_WITHIN as f64 && self.tiles.pile[n] > 0.3;
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&n| near(n) && self.home_on(n).is_some_and(|h| self.belongs(i, h)));
        let store = || {
            let v = self.village_of(i).filter(|&v| self.storehouse(v).is_some() && self.allowance(i, v) > 0.3)?;
            Some(self.villages.tile[v] as usize).filter(|&n| near(n))
        };
        home.or_else(store)
    }

    /// Makes itself a pack, or does the next thing for that.
    fn makes_pack(&mut self, i: usize) -> Option<Do> {
        if self.agents.tool[i] < CARVES {
            return None;
        }
        if self.wants_to_make(i, Craft::Pack) {
            return Some(Do::Act(MAKE));
        }
        let t = self.tile(i);
        let grows = |n: usize| self.home_on(n).is_none() && self.tiles.blaze[n] <= 0.0 && self.map.kind[n] > FRESH;
        let fiber = |n: usize| grows(n) && (self.map.reeds_at(n) || self.tiles.pile_look[n] == MEAT as i8);
        let there = self.nearest_around(t, FIBER_WITHIN, fiber).or_else(|| self.nearest_around(t, FIBER_WITHIN, |n| grows(n) && self.map.trees_at(n)));
        there.and_then(|n| self.walk_to(i, n)).filter(|n| matches!(n, Do::Act(_)))
    }
}
