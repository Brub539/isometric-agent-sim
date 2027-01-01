//! What people do for a village rather than for themselves: carrying, standing guard, and fetching what is due
//! to them. Walls, homes, barrels and firewood are the same work as at home.

use super::*;
use crate::world::goods::Spot;
use crate::world::mines::Ware;

/// Food in the hands or in the store that is too little to bother with.
const CRUMBS: f64 = 0.05;
/// In `agents.seeks`: it has what it came for.
const LADEN: u8 = 6;
/// Tiles from which one gathers food for the store.
const GATHERS_FROM: f64 = 12.0;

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

    /// Brings what it is sent for from where that lies, or grows, to where it is of use. One way there and back is one
    /// piece of work.
    pub(super) fn carry(&mut self, i: usize, at: usize) -> Do {
        if self.agents.goal_did[i] > 0 && self.agents.gave_at[i] == self.tick - 1 {
            return Do::Done;
        }
        let (good, mine) = (Good::from(self.agents.errand[i]), Spot::Hands(self.agents.uid[i]));
        let laden = self.amount(good, mine);
        if let Some(next) = self.carry_with_team(i, laden) {
            return next;
        }
        let field = Spot::from(self.agents.errand_from[i]).and_then(|s| self.tile_of(s)).filter(|&t| good == Good::Food && self.tiles.plant_at[t] >= 0);
        if good == Good::Food && (self.agents.errand_from[i] < 0 || field.is_some()) {
            // Until both arms are full, or no more is to be seen.
            if self.agents.seeks[i] != LADEN || laden < WORTH_CARRYING {
                if let Some(t) = field.filter(|_| self.agents.goal_did[i] == 0) {
                    if let Some(next) = self.go(i, t) {
                        return next;
                    }
                }
                if let Some(next) = self.fetch_food(i, f64::MAX, GATHERS_FROM) {
                    return next;
                }
                self.agents.seeks[i] = LADEN;
            }
        }
        let from = Spot::from(self.agents.errand_from[i]).filter(|&s| field.is_none() && self.amount(good, s) >= WORTH_CARRYING);
        // What it has in its hands is enough, or all there was.
        if laden < WORTH_CARRYING || from.is_none() && laden < 1.0 && good.grows() && good != Good::Food {
            let Some(from) = from else {
                return match good {
                    Good::Wood => self.haul(i, at, Ware::Wood),
                    Good::Stone => self.haul(i, at, Ware::Stone),
                    Good::Ore => self.haul(i, at, Ware::Ore),
                    _ => Do::Stuck,
                };
            };
            if let Some(next) = self.hands_for(i, good) {
                return next;
            }
            self.now_does(i, CARRIES);
            let Some(there) = self.tile_of(from) else { return Do::Stuck };
            return self.go(i, there).unwrap_or(Do::Act(HAND_ON));
        }
        self.now_does(i, CARRIES);
        if !self.can_set_down(i, at) {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        if self.room_for(good, self.spot_on(at)) <= 0.0 {
            return Do::Stuck;
        }
        Do::Act(HAND_ON)
    }

    /// Can i put this down there from where it stands? At a home it is handed in at the door or stacked against the wall,
    /// however full it is inside.
    fn can_set_down(&self, i: usize, at: usize) -> bool {
        let Some(h) = self.home_on(at) else { return self.tile(i) == at };
        let (x, y) = self.map.grid.place(self.ground(i));
        let there = |k: usize| self.map.grid.tile(x + STEP_X[k], y + STEP_Y[k]).is_some_and(|n| self.home_on(n) == Some(h));
        (0..AROUND).any(there)
    }

    /// Makes room in the hands for this good, if it takes any.
    fn hands_for(&mut self, i: usize, good: Good) -> Option<Do> {
        match good.info().carried {
            Carried::Pouch => None,
            Carried::Arms => self.free_hands_for_work(i),
            Carried::Shoulder if self.agents.load[i] > 0.0 => Some(Do::Act(PUT_DOWN)),
            Carried::Shoulder => self.free_hands_for_work(i),
        }
    }

    /// One act of the hands on what i carries for this goal: down where it is to go, or up from where it lies.
    pub(crate) fn hand_over(&mut self, i: usize) {
        if self.agents.goal[i] != CARRY || self.agents.goal_at[i] < 0 {
            return;
        }
        let (t, at) = (self.tile(i), self.heart(self.agents.goal_at[i] as usize));
        let (good, mine) = (Good::from(self.agents.errand[i]), Spot::Hands(self.agents.uid[i]));
        let there = if self.amount(good, mine) > 0.0 && self.can_set_down(i, at) {
            Some((mine, self.spot_on(at)))
        } else {
            Spot::from(self.agents.errand_from[i]).filter(|&s| self.tile_of(s) == Some(t)).map(|s| (s, mine))
        };
        let Some((from, to)) = there else { return };
        let moved = self.move_goods(good, from, to, f64::MAX);
        let store = self.home_on(at).and_then(|h| self.store_of(h));
        if let Some(v) = store.filter(|_| good == Good::Food && from == mine) {
            self.villages.brought[v] += moved;
            self.shares_harvest(i, v, moved);
        }
        if moved > 0.0 {
            self.agents.worked[i] = true;
            if from == mine {
                self.agents.gave_at[i] = self.tick;
            }
        }
    }

    /// Has i somebody beside it who guards it? Or is it one of those?
    pub(crate) fn is_warded(&self, i: usize) -> bool {
        let a = &self.agents;
        if !self.guards || !a.sent[i] {
            return false;
        }
        if a.goal[i] == GUARD {
            return true;
        }
        let guards = |j: usize| a.goal[j] == GUARD && a.sent[j] && a.village[j] == a.village[i] && a.asleep[j] <= 0;
        (0..a.len()).any(|j| guards(j) && a.energy[j] > 0.0 && self.apart2(i, j) <= WARDS * WARDS)
    }

    /// Whom a guard of village v drives off: a stranger near it who is after one of them or has just struck one.
    fn threat(&self, i: usize, at: usize) -> Option<usize> {
        let a = &self.agents;
        let v = a.village[i];
        let (x, y) = self.map.grid.centre(at);
        let ours = |j: usize| a.village[j] == v && a.energy[j] > 0.0;
        let mut found: Option<(f64, usize)> = None;
        self.crowd.each(a.x[i], a.y[i], between(WATCHES, self.knack(i, GUARDING)).min(self.sight()), |j| {
            let after = a.goal[j] == ATTACK && self.goal_person(j).is_some_and(ours);
            let struck = self.tick - a.hits_at[j] <= HUNTS_DOWN && usize::try_from(a.hits[j]).is_ok_and(ours);
            let near = (a.x[j] - x).hypot(a.y[j] - y) <= DRIVES_OFF;
            let bad = a.village[j] != v && a.energy[j] > 0.0 && a.asleep[j] <= 0 && (after || struck) && near;
            let d2 = self.apart2(i, j);
            if bad && !self.akin(i, j) && !self.is_below(j) && found.is_none_or(|best| (d2, j) < best) {
                found = Some((d2, j));
            }
        });
        found.map(|f| f.1)
    }

    /// Goes along with those of its village who are at work in the mine behind this entrance: beside them on the way,
    /// and at the entrance while they are below. It is over when they are done.
    fn guard_mine(&mut self, i: usize, at: usize) -> Do {
        let a = &self.agents;
        let ward = |j: &usize| {
            a.village[*j] == a.village[i] && a.energy[*j] > 0.0 && a.goal_at[*j] == at as i32 && matches!(a.goal[*j], MINE | SHORE_UP | LAY_TRACK)
        };
        let all: Vec<usize> = (0..a.len()).filter(ward).collect();
        let calm = self.village_of(i).is_none_or(|v| self.tick - self.villages.beset[v] > WATCHFUL);
        if all.is_empty() || calm {
            return Do::Done;
        }
        self.practise(i, GUARDING);
        if let Some(j) = self.threat(i, at) {
            self.agents.meets[i] = self.agents.uid[j];
            if self.enemy(i).is_some_and(|e| e.0 == j) {
                return self.work(i, HIT);
            }
            let there = self.tile(j);
            if let Some(next) = self.go(i, there) {
                return next;
            }
        }
        // The one who is out in the open and farthest from the others' way in needs it most.
        let (x, y) = self.map.grid.centre(at);
        let far = |j: usize| (self.agents.x[j] - x).hypot(self.agents.y[j] - y);
        let out = all.into_iter().filter(|&j| !self.is_below(j) && far(j) > 2.0).max_by(|&p, &q| far(p).total_cmp(&far(q)).then(q.cmp(&p)));
        let there = out.map_or(at, |j| self.tile(j));
        if self.tile(i) != there {
            if let Some(next) = self.go(i, there) {
                return next;
            }
        }
        self.now_does(i, WAITS);
        Do::Act(REST)
    }

    /// Stays at a place, and strikes at whoever breaks in there or carries off what is not theirs.
    pub(super) fn stand_guard(&mut self, i: usize, at: usize) -> Do {
        let h = self.home_on(at);
        if self.guards && self.agents.sent[i] {
            return self.guard_mine(i, at);
        }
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
        if !self.waits_at_door(i, at) {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        if self.is_smithy(at) {
            return if self.finds_iron(i, at).is_some() { self.work(i, TAKE) } else { Do::Done };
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
