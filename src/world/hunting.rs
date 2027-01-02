//! Who runs after whom.

use super::animals::*;
use crate::constants::*;
use crate::simulation::World;

/// More tiles than any animal gets in a tick.
const LEAP: f64 = 2.0;

fn gap2(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (ex, ey) = (bx - ax, by - ay);
    ex * ex + ey * ey
}

impl World {
    pub fn friends_around(&self, i: usize) -> usize {
        let mut n = 0;
        self.crowd.each(self.agents.x[i], self.agents.y[i], HUDDLE_REACH, |j| {
            let near = self.apart2(i, j) <= HUDDLE_REACH * HUDDLE_REACH;
            n += (near && self.agents.energy[j] > 0.0) as usize;
        });
        n
    }

    pub fn fire_near(&self, x: f64, y: f64) -> bool {
        self.fires.iter().any(|&t| {
            let (fx, fy) = self.map.grid.centre(t as usize);
            gap2(x, y, fx, fy) <= FIRE_REACH * FIRE_REACH
        })
    }

    /// A fire or a hut keeps hunters away, and so does company or a guard as long as they are not desperate.
    pub fn safe(&self, i: usize, desperate: bool) -> bool {
        let company = self.set.has(COMPANY) && self.friends_around(i) >= MOBBING;
        (company || self.is_warded(i)) && !desperate
            || self.roof(self.tile(i)) >= HUT
            || self.fire_near(self.agents.x[i], self.agents.y[i])
    }

    /// Does an animal of this kind go after b?
    fn eats(&self, kind: u8, b: usize) -> bool {
        let prey = self.animals.kind[b];
        match kind {
            HUNTER => prey == GRAZER || prey == BOAR,
            BOAR => prey == SNAKE,
            SNAKE => prey == HUNTER && self.animals.age[b] < GROWN_AT,
            _ => false,
        }
    }

    /// The nearest that it eats, or else the nearest wolf, closer than a squared distance. Cover hides cattle and
    /// boars until one is close.
    fn nearest_wild(&self, a: usize, reach2: f64, hunting: bool) -> Option<(f64, usize)> {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let mut found: Option<(f64, usize)> = None;
        let look = |b: usize| {
            let d2 = gap2(x, y, self.animals.x[b], self.animals.y[b]);
            // Of two that are as near, the one in the first row.
            let closer = d2 < reach2 && found.is_none_or(|best| (d2, b) < best);
            let fits = if hunting { self.eats(self.animals.kind[a], b) } else { self.animals.kind[b] == HUNTER };
            // Wolves don't dare go near a fire, or a group of people who are awake.
            let there = closer && fits && self.animals.food[b] > 0.0 && b != a && !(hunting && (self.is_hidden(b, d2) || self.circle.on && (self.is_guarded(b) || self.pack_watches(b))));
            if there && !(d2 > COVER_SIGHT * COVER_SIGHT && self.lies_low(b)) {
                found = Some((d2, b));
            }
        };
        self.wild_around((x, y), reach2.sqrt(), hunting, look);
        found
    }

    /// Calls `f` with every animal, or only the hunters, that might be within reach of a point while the animals
    /// move, and with some that are not.
    pub(super) fn wild_around(
        &self,
        (x, y): (f64, f64),
        reach: f64,
        all: bool,
        mut f: impl FnMut(usize),
    ) {
        let near = if all { &self.wild_near } else { &self.hunters_near };
        near.each(x, y, reach + LEAP, &mut f);
        self.cubs.iter().for_each(|&b| f(b as usize));
    }

    fn lies_low(&self, b: usize) -> bool {
        self.is_livestock(b) && self.in_cover(self.animal_tile(b))
    }

    /// The nearest forager, by distance and then by row. A hunter passes over the safe ones.
    pub(super) fn nearest_person_to(
        &self,
        a: usize,
        reach: f64,
        hunting: bool,
    ) -> Option<(f64, usize)> {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let desperate = self.animals.food[a] < DESPERATE;
        let mut found: Option<(f64, usize)> = None;
        self.crowd.each(x, y, reach, |i| {
            let d2 = gap2(x, y, self.agents.x[i], self.agents.y[i]);
            let closer = d2 < reach * reach && found.is_none_or(|best| (d2, i) < best);
            let there = self.agents.energy[i] > 0.0 && !self.agents.carried[i];
            if closer && there && !(hunting && self.safe(i, desperate)) {
                found = Some((d2, i));
            }
        });
        found
    }

    /// Whoever is nearest of the foragers and of the grazers, for a hunter, or of the hunters, for a
    /// grazer.
    fn nearest_body(&self, a: usize, reach: f64, hunting: bool) -> i32 {
        let dares = if hunting { reach } else { self.shies_at(a) };
        let people = !hunting || self.animals.kind[a] == HUNTER;
        let person = if people { self.nearest_person_to(a, dares, hunting) } else { None };
        let reach2 = person.map_or(reach * reach, |(d2, _)| d2);
        match (self.nearest_wild(a, reach2, hunting), person) {
            (Some((_, b)), _) => -2 - b as i32,
            (_, Some((_, i))) => i as i32,
            _ => -1,
        }
    }

    pub(super) fn whereabouts(&self, who: i32) -> Option<(f64, f64)> {
        if who >= 0 {
            let i = who as usize;
            return (self.agents.energy[i] > 0.0).then_some((self.agents.x[i], self.agents.y[i]));
        }
        let b = (-2 - who) as usize;
        (self.animals.food[b] > 0.0).then_some((self.animals.x[b], self.animals.y[b]))
    }

    /// Is this one after somebody, or hungry enough to be soon?
    pub(crate) fn is_after_people(&self, a: usize) -> bool {
        match self.animals.mode[a] {
            CHASING | TURNED => self.animals.prey[a] >= 0,
            ROAMING => self.animals.food[a] < self.hunts_at(self.animals.kind[a] as usize),
            _ => false,
        }
    }

    pub fn hunt(&mut self, a: usize) {
        let kind = self.animals.kind[a] as usize;
        if self.animals.mode[a] == ROAMING && self.animals.food[a] < self.hunts_at(kind) {
            let prey = self.nearest_body(a, NOTICE[kind] * self.animals.sight[a], true);
            if prey != -1 {
                (self.animals.mode[a], self.animals.prey[a]) = (CHASING, prey);
                self.animals.clock[a] = STAMINA[kind];
            }
        }
        if self.animals.mode[a] != CHASING {
            return;
        }
        let place = self.whereabouts(self.animals.prey[a]).filter(|_| self.animals.clock[a] > 0);
        // The row of one that died can be that of another kind by now.
        let same = |a: usize| usize::try_from(-2 - self.animals.prey[a]).is_ok_and(|b| self.eats(kind as u8, b));
        let place = place.filter(|_| !self.circle.on || self.animals.prey[a] >= 0 || same(a));
        let Some((x, y)) = place else {
            (self.animals.mode[a], self.animals.clock[a]) = (TIRED, RECOVER[kind]);
            return;
        };
        let far = gap2(self.animals.x[a], self.animals.y[a], x, y).sqrt();
        let step = (RUN[kind] * self.animals.speed[a] * self.grown(a).sqrt() * self.drags(a)).min(far);
        if far > 0.0 {
            let (ex, ey) = (x - self.animals.x[a], y - self.animals.y[a]);
            if self.map.steep {
                self.go_round(a, ex / far * step, ey / far * step);
            } else {
                self.advance(a, ex / far * step, ey / far * step);
            }
        }
        if far < 0.8 && self.animals.pause[a] == 0 {
            self.animals.pause[a] = 5;
            let meal = self.meal_on(self.animals.prey[a]);
            if self.bite(a, self.animals.prey[a], BITE[kind] * self.grown(a)) {
                self.animals.food[a] = (self.animals.food[a] + meal).min(ANIMAL_FULL);
                let sleeps = if self.circle.on { self.circle.digests[kind] as i32 } else { KILL_SLEEP };
                (self.animals.mode[a], self.animals.clock[a]) = (TIRED, sleeps);
            }
        }
    }

    /// Says whether it killed.
    fn bite(&mut self, a: usize, prey: i32, wound: f64) -> bool {
        if prey >= 0 {
            let i = prey as usize;
            self.agents.asleep[i] = 0;
            let from = (self.animals.x[a], self.animals.y[a]);
            let wound = self.parry(i, wound, from, -2 - a as i32);
            self.agents.hurt[i] += wound / (0.4 + 0.6 * self.agents.mass[i]);
            let dead = self.agents.hurt[i] >= 1.0;
            if dead {
                self.die(i, KILLED);
            }
            return dead;
        }
        let b = (-2 - prey) as usize;
        self.animals.hurt[b] += TEARS * wound;
        // Without the circle a row that went to another animal during the chase counts as one of the cattle, as before.
        let kind = if self.circle.on { self.animals.kind[b] } else { GRAZER };
        let dead = self.animals.hurt[b] >= TOUGH[kind as usize] * self.grown(b);
        if dead {
            self.animals.food[b] = 0.0;
            self.eats_sick(a, b);
            self.leave_carcass(b);
            self.fates[kind as usize][self.animals.kind[a] as usize] += 1;
        }
        self.rouse(b, -2 - a as i32);
        dead
    }

    /// A grazer looks out for hunters, and for people.
    pub fn beware(&mut self, a: usize) {
        let kind = self.animals.kind[a] as usize;
        let who = self.nearest_body(a, NOTICE[kind] * self.animals.sight[a], false);
        // Among many, nobody runs from a hunter that only lies there.
        let calm = who < -1 && self.animals.drove[a] >= 0 && self.animals.mode[(-2 - who) as usize] != CHASING;
        if who != -1 && !calm {
            (self.animals.mode[a], self.animals.prey[a]) = (FLEEING, who);
            self.animals.clock[a] = self.runs_for(a, who);
        }
    }

    /// A wounded hunter keeps away from people until it has healed.
    pub fn shy_away(&mut self, a: usize) {
        let reach = NOTICE[HUNTER as usize] * self.animals.sight[a];
        if let Some((_, i)) = self.nearest_person_to(a, reach, false) {
            (self.animals.mode[a], self.animals.prey[a]) = (FLEEING, i as i32);
            self.animals.clock[a] = STAMINA[HUNTER as usize];
        }
    }

    pub fn flee(&mut self, a: usize) {
        let kind = self.animals.kind[a] as usize;
        let place = self.whereabouts(self.animals.prey[a]).filter(|_| self.animals.clock[a] > 0);
        let Some((x, y)) = place else {
            (self.animals.mode[a], self.animals.clock[a]) = (TIRED, self.recovers_for(a));
            return;
        };
        let (ex, ey) = (self.animals.x[a] - x, self.animals.y[a] - y);
        let far = (ex * ex + ey * ey).sqrt();
        let v = RUN[kind] * self.animals.speed[a] * self.grown(a).sqrt() * self.drags(a);
        if self.animals.pressed[a] >= 0 && self.flees_as_driven(a, v) {
            return;
        }
        if far == 0.0 || !self.advance(a, ex / far * v, ey / far * v) {
            if self.is_cornered(a) {
                return;
            }
            let d = 1 + self.rng.below(8);
            self.advance(a, DX[d] * v, DY[d] * v);
        }
    }
}
