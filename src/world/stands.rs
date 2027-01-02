//! Animals that fight back. Whoever strikes one from close by is kicked or bitten as before (see `fight_back`). Here others come to
//! its help, and it may turn on whoever struck it: a mother for her young, a herd or a pack for one of its own, a boar
//! that is hurt or has no way out. And a snake bites whoever treads too close. Tame cattle leave that to others.

use super::animals::*;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Do animals do any of this in this world?
    fn stands_its_ground(&self) -> bool {
        self.stands && self.circle.on && self.set.has(WEAPONS)
    }

    /// Could a turn on somebody now? One that is led, at work, hunting or badly hurt doesn't.
    fn is_free_to_turn(&self, a: usize) -> bool {
        let w = &self.animals;
        w.food[a] > 0.0 && w.led[a] < 0 && w.errand[a] == 0 && w.age[a] >= GROWN_AT && !matches!(w.mode[a], CHASING | TURNED) && !self.is_beaten(a)
    }

    /// Has a had enough?
    fn is_beaten(&self, a: usize) -> bool {
        self.animals.hurt[a] > GIVES_IN * TOUGH[self.animals.kind[a] as usize]
    }

    fn turn_on(&mut self, a: usize, who: i32) {
        let w = &mut self.animals;
        (w.mode[a], w.prey[a], w.clock[a], w.line[a]) = (TURNED, who, TURNS_FOR, 9.0);
    }

    /// Animal a was struck or bitten by `who`, a person or another animal, and lives or fell. Who turns on it?
    pub(crate) fn rouse(&mut self, a: usize, who: i32) {
        if !self.stands_its_ground() {
            return;
        }
        let w = &self.animals;
        let (kind, x, y) = (w.kind[a], w.x[a], w.y[a]);
        // What its own people do to one that they keep alarms no herd.
        let own = usize::try_from(who).is_ok_and(|i| self.is_our_animal(i, a));
        if own || kind == SNAKE {
            return;
        }
        let dares = if who < 0 { self.circle.braves_wolves } else { 1.0 };
        let young = w.age[a] < GROWN_AT;
        let mother = usize::try_from(w.mother_row[a]).ok().filter(|&m| young && w.uid[m] == w.mother[a]);
        let mut near: Vec<(f64, usize)> = (0..w.len())
            .filter(|&b| b != a && w.kind[b] == kind && self.is_free_to_turn(b) && (w.owner[b] < 0 || who < 0))
            .map(|b| ((w.x[b] - x).hypot(w.y[b] - y), b))
            .filter(|&(far, b)| far < COMES_FROM[kind as usize] && (w.calm[b] < TAME || Some(b) == mother))
            .collect();
        near.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
        if let Some(m) = mother.filter(|m| near.iter().any(|(_, b)| b == m)) {
            if dares >= 1.0 || self.rng.unit() < dares {
                self.turn_on(m, who);
            }
            near.retain(|&(_, b)| b != m);
        }
        // They stand together where they are more than those who came, who think twice about a herd in turn.
        let foes = usize::try_from(who).map_or(1, |i| self.friends_around(i) + 1);
        if near.len() + 1 >= STANDS_FROM[kind as usize].max(foes + 1) {
            for &(_, b) in near.iter().take(COME_AT_ONCE) {
                if self.rng.unit() < dares * self.circle.brave[kind as usize] {
                    self.turn_on(b, who);
                }
            }
        }
        if kind == BOAR && self.animals.calm[a] < TAME && self.is_free_to_turn(a) && self.rng.unit() < dares * self.circle.brave[kind as usize] {
            self.turn_on(a, who);
        }
    }

    /// Would whoever sees a take fright at it? Hunters are feared as ever, and others while they go for people.
    pub fn is_dangerous(&self, a: usize) -> bool {
        self.animals.kind[a] == HUNTER || self.animals.mode[a] == TURNED && self.animals.prey[a] >= 0
    }

    /// A boar that can't get away from whoever is upon it turns round. People who only live where it runs by don't corner it.
    pub(super) fn is_cornered(&mut self, a: usize) -> bool {
        if self.animals.kind[a] != BOAR || !self.stands_its_ground() {
            return false;
        }
        let who = self.animals.prey[a];
        let after_it = |i: usize| self.animals.hurt[a] > 0.0 && self.agents.asleep[i] == 0 || self.agents.goal[i] == CHASE && self.agents.goal_row[i] == a as i32;
        let hunted = usize::try_from(who).map_or(true, after_it);
        let near = hunted && self.whereabouts(who).is_some_and(|(x, y)| (x - self.animals.x[a]).hypot(y - self.animals.y[a]) < CORNERED);
        let dares = who >= 0 || self.rng.unit() < self.circle.braves_wolves;
        let turns = near && dares && self.animals.calm[a] < TAME && self.is_free_to_turn(a);
        if turns {
            self.turn_on(a, who);
        }
        turns
    }

    /// Goes at whoever it has turned on, and lets go when that one is gone, far off, or has hurt it too much.
    pub(super) fn stand(&mut self, a: usize) {
        let kind = self.animals.kind[a] as usize;
        let who = self.animals.prey[a];
        let here = (self.animals.x[a], self.animals.y[a]);
        let far = |(x, y): (f64, f64)| (x - here.0).hypot(y - here.1);
        let safe = usize::try_from(who).is_ok_and(|i| self.agents.carried[i] || self.home_on(self.tile(i)).is_some());
        let place = self.whereabouts(who).filter(|&p| self.animals.clock[a] > 0 && far(p) < GIVES_UP_AT && !self.is_beaten(a) && !safe);
        let Some((x, y)) = place else {
            let goes_on = self.whereabouts(who).is_some_and(|p| far(p) < GIVES_UP_AT) && !safe;
            if goes_on && self.is_livestock(a) {
                (self.animals.mode[a], self.animals.clock[a]) = (FLEEING, STAMINA[kind]);
            } else {
                (self.animals.mode[a], self.animals.clock[a]) = (TIRED, RECOVER[kind]);
            }
            return;
        };
        let gap = far((x, y));
        if gap > 0.5 {
            let step = (RUN[kind] * self.animals.speed[a] * self.grown(a).sqrt() * self.drags(a)).min(gap);
            let (dx, dy) = self.charges_along(a, (x - here.0, y - here.1), gap);
            self.go_round(a, dx * step, dy * step);
        }
        if gap < STRIKES_FROM && self.animals.pause[a] == 0 {
            self.animals.pause[a] = GATHERS_ITSELF;
            self.gore(a, who, GORES[kind] * self.grown(a));
        }
    }

    /// Which way a goes that has turned on somebody. What runs at full speed can't turn on the spot, so whoever steps aside at the
    /// last moment may be missed.
    fn charges_along(&mut self, a: usize, (dx, dy): (f64, f64), gap: f64) -> (f64, f64) {
        if !self.scripted || self.animals.prey[a] < 0 {
            return (dx / gap, dy / gap);
        }
        use std::f64::consts::{PI, TAU};
        let (to, was) = (dy.atan2(dx), self.animals.line[a]);
        let turn = (to - was + PI).rem_euclid(TAU) - PI;
        let most = TURNS_BY[self.animals.kind[a] as usize];
        let way = if was > 8.0 || gap > CANT_TURN_FROM { to } else { was + turn.clamp(-most, most) };
        self.animals.line[a] = way;
        (way.cos(), way.sin())
    }

    /// Horns, tusks or teeth, for a person or for another animal, which has had enough then.
    fn gore(&mut self, a: usize, who: i32, wound: f64) {
        let from = (self.animals.x[a], self.animals.y[a]);
        self.charges[self.animals.kind[a] as usize] += 1;
        let Ok(i) = usize::try_from(who) else {
            let b = (-2 - who) as usize;
            self.note(Kind::Charged, -2 - a as i32, who, self.animal_tile(a));
            self.animals.hurt[b] += TEARS * wound;
            if self.animals.hurt[b] >= TOUGH[self.animals.kind[b] as usize] * self.grown(b) {
                self.animals.food[b] = 0.0;
                self.fates[self.animals.kind[b] as usize][self.animals.kind[a] as usize] += 1;
                self.leave_carcass(b);
            } else {
                let kind = self.animals.kind[b] as usize;
                (self.animals.mode[b], self.animals.prey[b], self.animals.clock[b]) = (FLEEING, -2 - a as i32, STAMINA[kind]);
            }
            return;
        };
        self.note(Kind::Charged, -2 - a as i32, self.agents.uid[i], self.animal_tile(a));
        self.agents.asleep[i] = 0;
        let wound = self.parry(i, wound, from, -2 - a as i32);
        self.hurts(i, wound);
    }

    fn hurts(&mut self, i: usize, wound: f64) {
        self.agents.hurt[i] += wound / (0.4 + 0.6 * self.agents.mass[i]);
        if self.agents.hurt[i] >= 1.0 {
            self.die(i, KILLED);
        }
    }

    /// A snake that somebody treads on, or nearly, bites. A shield is no help there.
    pub(super) fn bites_the_foot(&mut self, a: usize) {
        if !self.stands_its_ground() || self.animals.pause[a] > 0 {
            return;
        }
        let reach = TREADS_ON;
        let Some((_, i)) = self.nearest_person_to(a, reach, false) else { return };
        let walks = self.agents.moved[i] > 0.0 && self.home_on(self.tile(i)).is_none();
        if walks && self.rng.unit() < self.circle.brave[SNAKE as usize] {
            self.animals.pause[a] = EMPTY_FANGS;
            self.charges[SNAKE as usize] += 1;
            self.note(Kind::Charged, -2 - a as i32, self.agents.uid[i], self.animal_tile(a));
            self.hurts(i, GORES[SNAKE as usize] * self.grown(a));
        }
    }
}
