//! What to do next for the goals that are about the core buildings of a village, see world/cores.rs, and about
//! warnings, see world/alarms.rs.

use super::*;
use crate::agent::weapons::Craft;
use crate::world::mines::Ware;

/// Ticks for which a robber goes through the barrels of others.
const SEARCHES_FOR: u8 = 12;
/// In `agents.seeks`, for a robber: this and the ticks it has searched.
const SEARCHED: u8 = 150;
/// So much of a load is worth carrying to a building that lacks no more than that.
const A_BIT: f64 = 0.02;

impl World {
    /// Can any of these goals be about this place? Only what a body knows.
    pub(super) fn could_for_village(&self, i: usize, goal: u8, q: usize, t: usize) -> bool {
        if !self.has_cores || self.agents.age[i] < offers::WORKS_FROM {
            return false;
        }
        let a = &self.agents;
        let Some(h) = self.home_on(t).filter(|&h| self.belongs(i, h) && self.homes.owner[h] >= 0) else {
            return goal == SOUND_ALARM && q == 0 && self.instrument_at(i).is_some() && self.danger_known(i).is_some();
        };
        let here = self.tile(i);
        let has_wood = self.map.wood[here] >= 0 || self.has_wood(i, 0.05);
        match goal {
            RAISE => {
                let [wood, stone] = self.lacks_loads(h);
                let has_stone = self.map.quarry[here] >= 0 || self.ware_of(i) == Some(Ware::Stone);
                self.homes.what[h] > 0 && self.lacks_work(h) && (wood > A_BIT && has_wood || stone > A_BIT && has_stone)
            }
            BURN_COAL => {
                let full = self.kept_in(h, Good::Wood) >= 0.95 * self.facts[PIT_TAKES];
                let room = self.kept_in(h, Good::Coal) + self.facts[PIT_GIVES] <= COAL_ROOM;
                self.is_sound(h, 1) && self.homes.smolders[h] <= 0 && room && (full || has_wood)
            }
            MAKE_DRUM => {
                let sharp = a.tool[i] >= PICK || self.map.stones[here] >= 0 || self.stones_at(here);
                self.wants_drum(h) && sharp && has_wood
            }
            GUARD => self.homes.strength[h] >= HUT && self.is_roofed(h) || self.is_sound(h, 3),
            SOUND_ALARM => {
                let has = if q == 0 { self.instrument_at(i) } else { self.hangs_at(i, t) };
                has.is_some() && self.danger_known(i).is_some()
            }
            _ => false,
        }
    }

    /// Is there what it takes to forge in the smithy on tile t: charcoal, ore, and something to break that with?
    pub fn could_smith(&self, i: usize, t: usize, tools: bool) -> bool {
        if !self.has_cores || self.agents.age[i] < offers::WORKS_FROM {
            return false;
        }
        let Some(h) = self.home_on(t).filter(|&h| self.is_sound(h, 2) && self.belongs(i, h)) else { return false };
        let has = self.ware_of(i);
        let ore = has == Some(Ware::Ore) || self.heap_of(Ware::Ore, t) >= 1.0 || tools && (self.map.vein[t] >= 0 || self.map.vein[self.tile(i)] >= 0);
        let coal = has == Some(Ware::Coal) || self.kept_in(h, Good::Coal) >= self.facts[FORGE_TAKES] - 1e-6 || self.pit_with_coal(i).is_some();
        (ore || tools && self.iron_for(i, t).is_some()) && coal
    }

    /// Load after load of what it lacks, until it stands. Whoever is paid for it is paid for each load.
    pub(super) fn raise_for_village(&mut self, i: usize, at: usize) -> Do {
        if self.in_ditch(at) {
            return self.digs_ditch(i, at);
        }
        if let Some(k) = self.cover_at(at) {
            return self.raises_cover(i, at, k);
        }
        let core = self.core_on(at);
        if core.is_none() && self.home_on(at).is_some() || core.is_some_and(|h| !self.belongs(i, h)) {
            return Do::Stuck;
        }
        let did = self.agents.goal_did[i] > 0;
        let lacks = match core {
            Some(h) => {
                let load_in = self.agents.job[i] >= 0 && did && self.homes.done[h] == self.tick - 1;
                let begun = self.begun_part(h).is_some();
                let whole = self.homes.sound[h] && !begun && self.share_up(h) >= 1.0 - 1e-6;
                if load_in || whole || did && !begun && self.homes.sound[h] && self.lacks_loads(h).iter().sum::<f64>() < 0.5 {
                    return Do::Done;
                }
                self.lacks_loads(h)
            }
            None => self.loads_of(self.raises_at(at)),
        };
        // It brings what it has already, if there is use for that, and wood before stone.
        let ware = match self.ware_of(i) {
            Some(Ware::Wood) if lacks[0] > 1e-6 => Ware::Wood,
            Some(Ware::Stone) if lacks[1] > 1e-6 && core.is_some() => Ware::Stone,
            _ if lacks[0] > 1e-6 && (self.map.wood[self.tile(i)] >= 0 || lacks[1] <= 1e-6) => Ware::Wood,
            _ => Ware::Stone,
        };
        let some = if ware == Ware::Wood { lacks[0] } else { lacks[1] };
        // A whole load at a time, and once it is there all of it.
        let brings = self.ware_of(i) == Some(ware) && (self.tile(i) == at || self.agents.load[i] >= some.min(1.0) - 1e-6);
        if !brings {
            return self.fetch(i, ware, some.clamp(A_BIT, 1.0)).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.work(i, BUILD)
    }

    /// Fills the pit and lights it.
    pub(super) fn burn_coal(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.is_sound(h, 1) && self.belongs(i, h)) else { return Do::Stuck };
        if self.homes.smolders[h] > 0 {
            return Do::Done;
        }
        if self.kept_in(h, Good::Wood) < 0.95 * self.facts[PIT_TAKES] {
            if let Some(next) = self.fetch(i, Ware::Wood, 1.0) {
                return next;
            }
            self.now_does(i, CARRIES);
            if let Some(next) = self.go(i, at) {
                return next;
            }
            return self.work(i, LAY_BY);
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.now_does(i, LIGHTS_FIRE);
        if self.may_light_pit(i, at) {
            Do::Act(KINDLE)
        } else {
            Do::Stuck
        }
    }

    /// Charcoal first, then ore, then the work at the hearth of the smithy.
    pub(super) fn make_iron_hot(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.is_sound(h, 2) && self.belongs(i, h)) else { return Do::Stuck };
        if self.agents.goal_did[i] > 0 && self.agents.forged_at[i] == self.tick - 1 {
            return Do::Done;
        }
        let hot = self.kept_in(h, Good::Coal) >= self.facts[FORGE_TAKES] - 1e-6 || self.hot_smithy(i, at).is_some();
        let has_ore = self.ware_of(i) == Some(Ware::Ore) && self.agents.load[i] >= 1.0;
        if !hot {
            if let Some(ware) = self.ware_of(i).filter(|&w| w != Ware::Coal) {
                // The ore waits in the smithy until there is something to smelt it with.
                self.now_does(i, CARRIES);
                let next = if ware == Ware::Ore { self.go(i, at) } else { None };
                return next.unwrap_or(Do::Act(PUT_DOWN));
            }
            if let Some(next) = self.fetch(i, Ware::Coal, 0.25) {
                return next;
            }
        }
        if self.ware_of(i) == Some(Ware::Coal) {
            self.now_does(i, CARRIES);
            if let Some(next) = self.go(i, at) {
                return next;
            }
            return self.work(i, if self.may_charge(i, at) { LAY_BY } else { PUT_DOWN });
        }
        if !has_ore {
            // Iron from the mine first: it is brought for that, and makes steel.
            if let Some(n) = self.iron_for(i, at) {
                if let Some(next) = self.free_hands_for_work(i) {
                    return next;
                }
                if self.ware_of(i).is_some() {
                    return Do::Act(PUT_DOWN);
                }
                self.now_does(i, FETCHES_ORE);
                if self.home_on(n).is_some() && self.is_beside(self.ground(i), n) {
                    return Do::Act(HANDLE);
                }
                return self.go(i, n).unwrap_or(Do::Act(HANDLE));
            }
            let waits = self.heap_of(Ware::Ore, at) > 0.0;
            if !waits {
                if let Some(next) = self.sharpen(i, if self.agents.load[i] > 0.0 { PICK } else { 1.5 * PICK }) {
                    return next;
                }
            }
            return self.fetch(i, Ware::Ore, 1.0).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Iron) {
            return self.work(i, MAKE);
        }
        self.free_hands_for_work(i).unwrap_or(Do::Stuck)
    }

    /// Where iron from below lies for the smith i, whose smithy is on tile `at`.
    pub(crate) fn iron_for(&self, i: usize, at: usize) -> Option<usize> {
        let v = self.village_of(i).filter(|&v| self.ironwork && self.core_of(v, 2).is_some_and(|h| self.homes.tile[h] as usize == at))?;
        self.iron_of(v)
    }

    /// Goes to where the horn or the drum is, unless it has a horn, and sounds it for a while.
    pub(super) fn sound_alarm(&mut self, i: usize, at: usize) -> Do {
        if self.agents.goal_did[i] >= BLOWS_FOR {
            return Do::Done;
        }
        if self.instrument_at(i).is_none() {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        self.work(i, SOUND)
    }

    pub(super) fn make_drum(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.belongs(i, h)) else { return Do::Stuck };
        if !self.wants_drum(h) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        if let Some(next) = self.sharpen_first(i, PICK) {
            return next;
        }
        let left = (1.0 + self.homes.drum[h].min(0.0)) * self.facts[DRUM_WOOD];
        // Once it is at work there it uses up what it has.
        let enough = if self.tile(i) == at { 1e-3 } else { left.clamp(0.1, 1.0) };
        if let Some(next) = self.fetch(i, Ware::Wood, enough) {
            return next;
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Drum) {
            return self.work(i, MAKE);
        }
        self.free_hands_for_work(i).unwrap_or(Do::Stuck)
    }

    /// Whoever has broken in takes iron and a horn as well, and goes through the barrels for a while.
    pub(super) fn rob_goods(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.has_cores || self.tile(i) != at {
            return None;
        }
        let lies = self.finds_iron(i, at).is_some() || self.finds_horn(i, at) && !self.is_hidden_from(i, at);
        if !lies {
            let did = self.agents.seeks[i].max(SEARCHED) - SEARCHED;
            if !self.may_search(i, at) || did >= SEARCHES_FOR {
                return None;
            }
            self.agents.seeks[i] = SEARCHED + did + 1;
        }
        Some(self.work(i, TAKE))
    }

    /// Where somebody does this who is told to: at the building of its village, or on ground for one that is lacking.
    pub(super) fn core_place(&self, i: usize, goal: u8) -> Option<usize> {
        let v = self.village_of(i).filter(|_| self.has_cores);
        let at = |k: usize| v.and_then(|v| self.core_of(v, k)).map(|h| self.homes.tile[h] as usize);
        match goal {
            RAISE => {
                let v = v?;
                let begun = self.center_work(v).map(|n| n.0);
                if begun.is_some() {
                    return begun;
                }
                let begun = (0..ALONE).filter_map(|k| self.core_of(v, k)).find(|&h| self.lacks_work(h));
                begun.map(|h| self.homes.tile[h] as usize).or_else(|| (0..ALONE).filter(|&k| self.core_of(v, k).is_none()).find_map(|k| self.core_ground(v, k)))
            }
            BURN_COAL => at(1),
            SMITH => at(2),
            MAKE_DRUM => at(3).or(v.map(|v| self.villages.tile[v] as usize)).or(usize::try_from(self.agents.home[i]).ok()),
            _ => Some(at(3).unwrap_or(self.tile(i))),
        }
    }
}
