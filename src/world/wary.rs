//! What hunting does to wild animals: they lie low among trees, reeds and the thickets that come up where a wood was cut,
//! where people find them only from close by, and those that were hunted learn to fear them and teach it to their young.
//! People hunt them only when they are hungry.

use super::animals::*;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Fear of people, from 0 to 1. It is calm below nothing.
    pub fn wariness(&self, a: usize) -> f64 {
        (-self.animals.calm[a]).max(0.0)
    }

    /// Would i hunt animal a? Whoever has enough leaves wild ones alone, but finishes a hunt that it has begun or was called
    /// to, and strikes a wolf that is after somebody. What families keep has rules of its own: see `is_game`.
    pub fn would_hunt(&self, i: usize, a: usize) -> bool {
        let (w, g) = (&self.animals, &self.agents);
        // Where animals fight back whoever is badly hurt leaves them be, but for one that is after people.
        let after_people = w.kind[a] == HUNTER && w.mode[a] == CHASING || w.mode[a] == TURNED && w.prey[a] >= 0;
        if self.stands && self.circle.on && g.hurt[i] > LEAVES_BE && w.owner[a] < 0 && !after_people {
            return false;
        }
        !(self.spares && self.circle.on)
            || w.owner[a] >= 0
            || g.energy[i] + g.broth[i] < HUNTS_BELOW_FULL * g.cap[i]
            || g.goal[i] == CHASE && g.goal_row[i] == a as i32
            || after_people
    }

    /// Can nobody make out a wild animal from so far away (squared)? Whoever runs is heard and seen from further, and whoever
    /// bleeds leaves a trail. Where people live snakes are stepped on and dug up, in their holes or out.
    pub fn escapes_eye(&self, a: usize, far2: f64) -> bool {
        let w = &self.animals;
        if !self.circle.on || w.owner[a] >= 0 || w.kind[a] == SNAKE {
            return false;
        }
        let shows = if w.hurt[a] > WARY || [CHASING, FLEEING, TURNED].contains(&w.mode[a]) { RUNS_SEEN } else { 1.0 };
        let from = self.circle.found_from * shows * (1.0 - WARY_HIDE * self.wariness(a));
        far2 > from * from && self.in_cover(self.animal_tile(a))
    }

    /// Ticks that a runs from `who`. A wary one doesn't stop as soon where that is a person.
    pub(super) fn runs_for(&self, a: usize, who: i32) -> i32 {
        let more = if self.circle.on && who >= 0 { 1.0 + self.wariness(a) } else { 1.0 };
        (STAMINA[self.animals.kind[a] as usize] as f64 * more) as i32
    }

    /// Ticks that a lies still after it ran. One that was hunted before is soon up again.
    pub(super) fn recovers_for(&self, a: usize) -> i32 {
        let rest = RECOVER[self.animals.kind[a] as usize];
        if self.circle.on { (rest as f64 * (1.0 - GETS_UP * self.wariness(a))) as i32 } else { rest }
    }

    /// Animal a was struck by people. It fears them from now on, and so does its kind near by that saw it, and each
    /// takes the rest over from its mother.
    pub(super) fn learn_fear(&mut self, a: usize) {
        let (x, y, kind) = (self.animals.x[a], self.animals.y[a], self.animals.kind[a]);
        let much = self.circle.frightens;
        for b in 0..self.animals.len() {
            let w = &mut self.animals;
            if w.food[b] <= 0.0 || w.kind[b] != kind || w.owner[b] >= 0 || (w.x[b] - x).hypot(w.y[b] - y) > SAW_IT {
                continue;
            }
            w.calm[b] = if a == b { -1.0 } else { (w.calm[b].min(0.0) - much).max(-1.0) };
        }
    }

    /// Fear wears off where nobody feeds it. Those that are kept unlearn it from whoever looks after them. Says whether a is
    /// afraid.
    pub(super) fn forgets_fear(&mut self, a: usize) -> bool {
        if self.animals.calm[a] >= 0.0 || self.animals.owner[a] >= 0 {
            return false;
        }
        self.animals.calm[a] = (self.animals.calm[a] + FEAR_WEARS_OFF * self.every(LOOKS_EVERY) as f64).min(0.0);
        true
    }
}
