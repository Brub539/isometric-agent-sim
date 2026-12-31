//! Who runs after whom.

use super::animals::*;
use crate::constants::*;
use crate::simulation::World;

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

    /// A fire or a hut keeps hunters away, and so does company as long as they are not desperate.
    pub fn safe(&self, i: usize, desperate: bool) -> bool {
        let company = self.set.has(COMPANY) && self.friends_around(i) >= MOBBING;
        company && !desperate
            || self.roof(self.tile(i)) >= HUT
            || self.fire_near(self.agents.x[i], self.agents.y[i])
    }

    /// The nearest grazer, or else the nearest hunter, closer than a squared distance. Cover hides a
    /// grazer until one is close.
    fn nearest_wild(&self, a: usize, reach2: f64, grazers: bool) -> Option<(f64, usize)> {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let mut found = None;
        let mut best = reach2;
        let mut look = |b: usize| {
            let d2 = gap2(x, y, self.animals.x[b], self.animals.y[b]);
            let fits = (self.animals.kind[b] == GRAZER) == grazers;
            let there = self.animals.food[b] > 0.0 && fits && b != a;
            if d2 < best && there && !(d2 > COVER_SIGHT * COVER_SIGHT && self.lies_low(b)) {
                (best, found) = (d2, Some((d2, b)));
            }
        };
        // There are few hunters, and every grazer looks out for them all the time.
        if grazers {
            (0..self.animals.len()).for_each(look);
        } else {
            self.hunters.iter().for_each(|&b| look(b as usize));
        }
        found
    }

    fn lies_low(&self, b: usize) -> bool {
        self.animals.kind[b] == GRAZER && self.in_cover(self.animal_tile(b))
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
        let person = self.nearest_person_to(a, dares, hunting);
        let reach2 = person.map_or(reach * reach, |(d2, _)| d2);
        match (self.nearest_wild(a, reach2, hunting), person) {
            (Some((_, b)), _) => -2 - b as i32,
            (_, Some((_, i))) => i as i32,
            _ => -1,
        }
    }

    fn position(&self, who: i32) -> Option<(f64, f64)> {
        if who >= 0 {
            let i = who as usize;
            return (self.agents.energy[i] > 0.0).then_some((self.agents.x[i], self.agents.y[i]));
        }
        let b = (-2 - who) as usize;
        (self.animals.food[b] > 0.0).then_some((self.animals.x[b], self.animals.y[b]))
    }

    pub fn hunt(&mut self, a: usize) {
        let kind = self.animals.kind[a] as usize;
        if self.animals.mode[a] == ROAMING && self.animals.food[a] < HUNGRY {
            let prey = self.nearest_body(a, NOTICE[kind] * self.animals.sight[a], true);
            if prey != -1 {
                (self.animals.mode[a], self.animals.prey[a]) = (CHASING, prey);
                self.animals.clock[a] = STAMINA[kind];
            }
        }
        if self.animals.mode[a] != CHASING {
            return;
        }
        let place = self.position(self.animals.prey[a]).filter(|_| self.animals.clock[a] > 0);
        let Some((x, y)) = place else {
            (self.animals.mode[a], self.animals.clock[a]) = (TIRED, RECOVER[kind]);
            return;
        };
        let far = gap2(self.animals.x[a], self.animals.y[a], x, y).sqrt();
        let step = (RUN[kind] * self.animals.speed[a] * self.grown(a).sqrt()).min(far);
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
            if self.bite(a, self.animals.prey[a], BITE[kind] * self.grown(a)) {
                self.animals.food[a] = (self.animals.food[a] + KILL_MEAL).min(ANIMAL_FULL);
                (self.animals.mode[a], self.animals.clock[a]) = (TIRED, KILL_SLEEP);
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
        let dead = self.animals.hurt[b] >= TOUGH[GRAZER as usize] * self.grown(b);
        if dead {
            self.animals.food[b] = 0.0;
        }
        dead
    }

    /// A grazer looks out for hunters, and for people.
    pub fn beware(&mut self, a: usize) {
        let kind = GRAZER as usize;
        let who = self.nearest_body(a, NOTICE[kind] * self.animals.sight[a], false);
        if who != -1 {
            (self.animals.mode[a], self.animals.prey[a]) = (FLEEING, who);
            self.animals.clock[a] = STAMINA[kind];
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
        let place = self.position(self.animals.prey[a]).filter(|_| self.animals.clock[a] > 0);
        let Some((x, y)) = place else {
            (self.animals.mode[a], self.animals.clock[a]) = (TIRED, RECOVER[kind]);
            return;
        };
        let (ex, ey) = (self.animals.x[a] - x, self.animals.y[a] - y);
        let far = (ex * ex + ey * ey).sqrt();
        let v = RUN[kind] * self.animals.speed[a] * self.grown(a).sqrt();
        if far == 0.0 || !self.advance(a, ex / far * v, ey / far * v) {
            let d = 1 + self.rng.below(8);
            self.advance(a, DX[d] * v, DY[d] * v);
        }
    }
}
