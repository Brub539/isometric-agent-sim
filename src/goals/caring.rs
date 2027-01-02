//! Baking pots, and looking after the sick.

use super::*;
use crate::agent::weapons::Craft;
use crate::world::mines::Ware;

impl World {
    /// The next thing for a batch of pots that is to be baked at home `at`: wood for the fire, clay from the water's edge, and the work.
    pub(super) fn make_pots(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at) else { return Do::Stuck };
        if self.agents.baked[i] <= 0.0 && self.homes.wood[h] < KILN_TAKES {
            if let Some(next) = self.fetch(i, Ware::Wood, KILN_TAKES) {
                return next;
            }
            self.now_does(i, CARRIES);
            return self.go(i, at).unwrap_or_else(|| self.work(i, LAY_BY));
        }
        if self.agents.clay[i] < 1.0 {
            if let Some(next) = self.free_hands_for_work(i) {
                return next;
            }
            if self.can_dig_clay(i, self.tile(i)) {
                return if self.wants_to_make(i, Craft::Clay) { self.work(i, MAKE) } else { Do::Stuck };
            }
            if self.agents.fills_at[i] < 0 {
                self.agents.fills_at[i] = self.water_near(i, at).map_or(-1, |t| t as i32);
            }
            let Ok(shore) = usize::try_from(self.agents.fills_at[i]) else { return Do::Stuck };
            return self.go(i, shore).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Pots) {
            self.work(i, MAKE)
        } else {
            Do::Stuck
        }
    }

    /// A healer on its round: to somebody who needs it, or for herbs when nobody does.
    pub(super) fn treat(&mut self, i: usize, at: usize) -> Do {
        let Some(j) = self.goal_person(i) else {
            return if self.agents.goal_who[i] >= 0 { Do::Stuck } else { self.sees_to_herbs(i, at) };
        };
        if !self.needs_healer(j) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        // The sick lie at home behind a shut door: whoever comes to help is let in.
        let inside = self.home_on(self.tile(j)).filter(|&h| self.shut(h) && self.belongs(j, h));
        if let Some(h) = inside.filter(|_| self.apart2(i, j) <= MATE_REACH * MATE_REACH) {
            self.homes.ajar[h] = self.tick + AJAR;
        }
        if let Some(next) = self.go_to(i, j, MATE_REACH) {
            self.agents.beside[i] = 0;
            return next;
        }
        self.now_does(i, WORKS);
        self.practise(i, HEALCRAFT);
        self.agents.worked[i] = true;
        (self.agents.beside[i], self.agents.goal_did[i]) = (self.agents.beside[i] + 1, self.agents.goal_did[i] + 1);
        Do::Act(REST)
    }

    /// Leaves some of its herbs at the home on tile `at`, or fills its pouch with the leaves of the bitter plant there.
    fn sees_to_herbs(&mut self, i: usize, at: usize) -> Do {
        if let Some(h) = self.home_on(at) {
            if self.gap_to(i, at) > MATE_REACH {
                self.now_does(i, CARRIES);
                return self.go(i, at).unwrap_or(Do::Stuck);
            }
            self.leaves_herbs(i, h);
            return Do::Done;
        }
        if self.agents.herbs[i] >= HERBS_CARRIED - 0.1 {
            return Do::Done;
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if !self.takes_herbs(i, at) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        self.now_does(i, WORKS);
        self.agents.goal_did[i] += 1;
        Do::Act(REST)
    }
}
