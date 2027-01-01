//! Seeing to the dead: to bury them, plainly or in the body of an animal, or to carry them out of the way.

use super::*;
use crate::world::mines::Ware;
use crate::world::vaults::Rest;

impl World {
    /// Puts the body into the ground where it lies, or beside that where nobody can dig there. In an animal's
    /// body first, if that is what i means to do.
    pub(super) fn bury(&mut self, i: usize, in_beast: bool) -> Do {
        let Some(b) = self.sees_to(i) else {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        };
        let (here, lies) = (self.tile(i), self.lies_at(b));
        let bears = self.agents.bears[i] == b as i32;
        if in_beast && self.bodies.within[b] == NOBODY {
            let Some(c) = self.beast_for(b) else { return Do::Stuck };
            let there = self.lies_at(c);
            if bears {
                self.now_does(i, CARRIES);
                return self.go(i, there).unwrap_or(Do::Act(PUT_DOWN));
            }
            if lies != there {
                return self.shoulder(i, lies);
            }
            return match self.go(i, lies) {
                Some(next) => next,
                None => self.work(i, WRAP),
            };
        }
        // Where they have ground for their dead, that is where it goes.
        let at = if bears { here } else { lies };
        if self.agents.goal_had[i] <= 0.0 {
            self.agents.goal_had[i] = match self.place_for_dead(i, at) {
                Some(Rest::Ground(t)) => 2.0 + t as f64,
                Some(Rest::Below(room)) => BELOW_FROM + room as f64,
                None => 1.0,
            };
        }
        if let Some(room) = self.room_in_mind(i) {
            return self.bring_below(i, room, lies);
        }
        let spot = Some(self.agents.goal_had[i]).filter(|&had| had >= 2.0).map(|had| had as usize - 2);
        if let Some(t) = spot.filter(|&t| t != lies || bears) {
            if !self.takes_grave(t) {
                self.agents.goal_had[i] = 0.0;
            }
            if bears {
                self.now_does(i, CARRIES);
                return self.go(i, t).unwrap_or(Do::Act(PUT_DOWN));
            }
            return self.shoulder(i, lies);
        }
        if bears {
            self.now_does(i, CARRIES);
            return match self.grave_near(here) {
                Some(t) => self.go(i, t).unwrap_or(Do::Act(PUT_DOWN)),
                None => Do::Stuck,
            };
        }
        if !self.takes_grave(lies) {
            return self.shoulder(i, lies);
        }
        if let Some(next) = self.free_for_body(i) {
            return next;
        }
        match self.go(i, lies) {
            Some(next) => next,
            None => self.work(i, INTER),
        }
    }

    /// To the way in to that room, and through it. What comes below is in world/vaults.rs.
    fn bring_below(&mut self, i: usize, room: usize, lies: usize) -> Do {
        let Some(v) = self.vaults.iter().find(|v| v.room as usize == room && v.open).cloned() else {
            self.agents.goal_had[i] = 0.0;
            return Do::Act(REST);
        };
        if self.agents.bears[i] < 0 {
            // A torch first, if it is far in. Without wood near it goes into the ground.
            if v.ticks > DARK_WAY && self.agents.torch[i] < 0.5 * TORCH {
                if self.has_wood(i, TORCH_WOOD) {
                    self.light_torch(i);
                } else {
                    match self.fetch(i, Ware::Wood, TORCH_WOOD) {
                        Some(Do::Stuck) | None => {
                            self.agents.goal_had[i] = self.brought_to(i, lies).map_or(1.0, |t| 2.0 + t as f64);
                            return Do::Act(REST);
                        }
                        Some(next) => return next,
                    }
                }
            }
            return self.shoulder(i, lies);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, v.door as usize) {
            return next;
        }
        let all = self.below.doors.iter().filter(|d| d.open && d.tile == v.door).map(|d| d.cell);
        let door = all.into_iter().find(|&d| self.leads_to(d as usize, room));
        let Some(door) = door else {
            self.agents.goal_had[i] = 0.0;
            return Do::Act(REST);
        };
        self.agents.face[i] = door as i32;
        Do::Act(INTO)
    }

    /// Takes the body away from where people live, and lays it down there.
    pub(super) fn carry_off(&mut self, i: usize, at: usize) -> Do {
        let Some(b) = self.sees_to(i) else { return Do::Stuck };
        if self.agents.bears[i] == b as i32 {
            if self.agents.goal_had[i] <= 0.0 {
                let Some(t) = self.out_of_the_way(i, self.tile(i)) else { return Do::Stuck };
                (self.agents.goal_at[i], self.agents.goal_had[i]) = (t as i32, 1.0);
                self.now_does(i, CARRIES);
                return self.go(i, t).unwrap_or(Do::Act(PUT_DOWN));
            }
            self.now_does(i, CARRIES);
            return self.go(i, at).unwrap_or(Do::Act(PUT_DOWN));
        }
        if self.agents.goal_had[i] > 0.0 {
            return Do::Done;
        }
        self.shoulder(i, self.lies_at(b))
    }

    fn free_for_body(&mut self, i: usize) -> Option<Do> {
        if self.ware_of(i).is_some() {
            return Some(Do::Act(PUT_DOWN));
        }
        self.free_hands_for_work(i)
    }

    fn shoulder(&mut self, i: usize, lies: usize) -> Do {
        if let Some(next) = self.free_for_body(i) {
            return next;
        }
        match self.go(i, lies) {
            Some(next) => next,
            None => self.work(i, LIFT),
        }
    }
}
