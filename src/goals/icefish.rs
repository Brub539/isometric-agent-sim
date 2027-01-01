//! Fishing through the ice of a frozen lake, with no boat: walk out, cut a hole or go to one that is open, make a rod,
//! fish until the arms are full or nothing bites, and carry the catch home. The same goal as fishing from a boat.

use super::fishing::{FOR_ALL, LANDED};
use super::*;

impl World {
    /// Where i would go to fish through the ice, if that is better than what it could do with a boat.
    pub(super) fn ice_first(&self, i: usize) -> Option<usize> {
        let holds = self.agents.held[i] > 0.0 && self.agents.held_look[i] != A_FISH as i8;
        let (t, worth) = self.ice_spot(i).filter(|k| k.1 > WORTH_A_TRIP && !holds)?;
        if self.weather[0] > 0 || self.aboard(i).is_some() {
            return None;
        }
        let boat = self.boat_for(i).filter(|&b| self.could_fish_from(i, b));
        let other = boat.and_then(|b| self.best_shoal(self.boat_tile(b), 1, false));
        other.is_none_or(|k| k.1 < worth).then_some(t)
    }

    /// The next thing to do for whoever fishes at the hole on tile t, or where one is to be.
    pub(super) fn fish_through_ice(&mut self, i: usize, t: usize) -> Do {
        let holds = self.agents.held[i];
        if matches!(self.agents.seeks[i], LANDED | FOR_ALL) {
            return if holds > 0.0 { self.carry_home(i, t) } else { Do::Done };
        }
        // What is on the hook next is not eaten.
        let hungry = self.agents.gut[i] < 0.3 * GUT * self.agents.mass[i] && self.agents.energy[i] < 0.6 * self.agents.cap[i];
        if hungry && holds > 0.3 && self.can(i, EAT_HELD) {
            return Do::Act(EAT_HELD);
        }
        let quiet = self.tick - self.agents.got_on[i].max(self.agents.goal_since[i]);
        let enough = holds >= 0.95 * ON_A_POLE * self.arms_full(i);
        if enough || quiet > NOTHING_BITES || self.weather[0] > 0 || !self.holds_people(t) {
            self.agents.seeks[i] = LANDED;
            return if holds > 0.05 { self.carry_home(i, t) } else { Do::Stuck };
        }
        if self.agents.load[i] > 0.0 {
            return Do::Act(PUT_DOWN);
        }
        let ((x, y), (u, v)) = (self.map.grid.place(self.tile(i)), self.map.grid.place(t));
        let hole = self.hole_at(t);
        // One stands beside a hole, and cuts a new one where one stands.
        if (x - u).abs().max((y - v).abs()) > hole.is_some() as i32 {
            self.now_does(i, WALKS);
            self.agents.got_on[i] = self.tick;
            return self.walk_to(i, t).unwrap_or(Do::Stuck);
        }
        let Some(k) = hole.filter(|&k| self.holes.open[k] >= HOLE_OPEN && (self.holes.open[k] >= 1.0 || self.agents.last_action[i] != CUT_HOLE)) else {
            if self.agents.tool[i] < ICE_PICK {
                return Do::Stuck;
            }
            self.now_does(i, CUTS_HOLE);
            self.agents.got_on[i] = self.tick;
            return Do::Act(CUT_HOLE);
        };
        let others = self.holes.lines_were[k] - (self.agents.last_action[i] == ANGLE) as i32;
        if others as f64 >= HOLE_LINES {
            return Do::Stuck;
        }
        // One rod for each.
        if self.holes.rods[k].ceil() <= others as f64 {
            self.now_does(i, MAKES_ROD);
            self.agents.got_on[i] = self.tick;
            return Do::Act(TWINE);
        }
        self.now_does(i, HOLDS_ROD);
        Do::Act(ANGLE)
    }
}
