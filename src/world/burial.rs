//! What hands can do with the dead: take a body up and carry it, open an animal and lay somebody into it, and
//! put either into the ground. Nothing here says that any of it is wise.

use super::mines::NONE;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// Whoever is younger than this bears no bodies.
const BEARS_FROM: i32 = ADULT * 2 / 3;

impl World {
    /// The body that i sees to, as long as it is there and nobody else carries it.
    pub fn sees_to(&self, i: usize) -> Option<usize> {
        let b = usize::try_from(self.agents.buries[i]).ok().filter(|&b| b < self.bodies.len())?;
        let same = self.bodies.what[b] != NOBODY && self.bodies.uid[b] == self.agents.buries_uid[i];
        let free = self.bodies.by[b] < 0 || self.bodies.by[b] == i as i32;
        (same && free && !self.bodies.buried[b]).then_some(b)
    }

    /// The body that lies on tile t: somebody's, or else an animal's.
    pub fn body_on(&self, t: usize) -> Option<usize> {
        let there = self.unburied().filter(|&b| self.bodies.by[b] < 0 && self.lies_at(b) == t);
        there.max_by_key(|&b| (self.bodies.what[b] == A_PERSON, std::cmp::Reverse(b)))
    }

    /// Is i old enough, and are there bodies at all?
    pub fn may_see_to_bodies(&self, i: usize) -> bool {
        self.decays && self.custom != LEFT_LYING && self.agents.age[i] >= BEARS_FROM
    }

    /// i means to see to the body on this tile, or to the one that it carries.
    pub(crate) fn turn_to_body(&mut self, i: usize, t: usize) {
        let b = usize::try_from(self.agents.bears[i]).ok().or_else(|| self.body_on(t));
        self.agents.buries[i] = b.map_or(-1, |b| b as i32);
        self.agents.buries_uid[i] = b.map_or(-1, |b| self.bodies.uid[b]);
    }

    pub fn can_lift(&self, i: usize) -> bool {
        let a = &self.agents;
        let free = a.bears[i] < 0 && a.held[i] <= 0.0 && a.load[i] <= 0.0 && a.pail[i] <= 0.0;
        free && self.may_see_to_bodies(i)
            && self.sees_to(i).is_some_and(|b| self.lies_at(b) == self.tile(i))
    }

    /// What a body takes from whoever carries it.
    #[inline]
    pub fn bier(&self, i: usize, of: f64) -> f64 {
        usize::try_from(self.agents.bears[i]).map_or(0.0, |b| of * self.bodies.size[b])
    }

    /// Takes the body up.
    pub(crate) fn lift(&mut self, i: usize) -> f64 {
        let Some(b) = self.sees_to(i).filter(|_| self.can_lift(i)) else { return 0.0 };
        (self.agents.bears[i], self.bodies.by[b], self.bodies.grave[b]) = (b as i32, i as i32, 0.0);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// The body that i carries, if any, lies where i stands from now on. Water takes it. Nobody leaves one in a passage
    /// below: whoever wants to be rid of it there brings it out first.
    pub(crate) fn set_down(&mut self, i: usize) {
        if self.is_below(i) {
            return;
        }
        let Ok(b) = usize::try_from(std::mem::replace(&mut self.agents.bears[i], -1)) else { return };
        let t = self.tile(i);
        self.bodies.by[b] = -1;
        (self.bodies.tile[b], self.bodies.x[b], self.bodies.y[b]) = (t as u32, self.agents.x[i], self.agents.y[i]);
        self.agents.worked[i] = true;
        if self.swims(t) {
            self.forget_body(b);
        }
    }

    /// Would somebody's body b find room in the animal's body c?
    fn holds(&self, c: usize, b: usize) -> bool {
        let g = &self.bodies;
        g.what[c] < A_PERSON && g.by[c] < 0 && g.rot[c] <= TOO_FAR_GONE && g.size[c] >= ROOM_WITHIN * g.size[b]
    }

    /// The nearest animal's body that somebody's body b could be laid into.
    pub fn beast_for(&self, b: usize) -> Option<usize> {
        if self.bodies.what[b] != A_PERSON || self.bodies.within[b] != NOBODY {
            return None;
        }
        let (x, y) = self.map.grid.centre(self.lies_at(b));
        let far = |c: usize| {
            let (cx, cy) = self.map.grid.centre(self.lies_at(c));
            (cx - x).hypot(cy - y)
        };
        let near = self.unburied().filter(|&c| self.holds(c, b)).map(|c| (far(c), c));
        // The one on the way to the ground where the dead are brought, if there is any.
        let ground = self.resting_near(self.lies_at(b)).map(|k| self.resting[k].middle);
        let near = near.filter(|n| n.0 <= BEASTS_SEEN).map(|(d, c)| {
            let (cx, cy) = self.map.grid.centre(self.lies_at(c));
            (d + ground.map_or(0.0, |(gx, gy)| (cx - gx).hypot(cy - gy)), c)
        });
        near.min_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1))).map(|n| n.1)
    }

    /// Is somebody's body b laid into an animal's, or is there one near that it could be laid into?
    pub fn can_be_laid_to_rest(&self, b: usize) -> bool {
        self.bodies.what[b] == A_PERSON && self.bodies.rot[b] < 1.0 && (self.bodies.within[b] != NOBODY || self.beast_for(b).is_some())
    }

    /// The body that job k is about, if it still lies somewhere.
    pub(super) fn body_of(&self, k: usize) -> Option<usize> {
        let uid = self.jobs.person[k];
        self.unburied().find(|&b| self.jobs.goal[k] == BURY_IN_BEAST && self.bodies.what[b] == A_PERSON && self.bodies.uid[b] == uid)
    }

    /// The animal that lies beside body b and has room for it.
    fn beast_beside(&self, b: usize) -> Option<usize> {
        self.beast_for(b).filter(|&c| self.lies_at(c) == self.lies_at(b))
    }

    pub fn can_wrap(&self, i: usize) -> bool {
        let here = |b: usize| self.agents.bears[i] < 0 && self.lies_at(b) == self.tile(i);
        self.may_see_to_bodies(i) && self.sees_to(i).is_some_and(|b| here(b) && self.beast_beside(b).is_some())
    }

    /// Opens the animal and lays the body into it.
    pub(crate) fn wrap(&mut self, i: usize) -> f64 {
        let Some(b) = self.sees_to(i).filter(|_| self.can_wrap(i)) else { return 0.0 };
        let c = self.beast_beside(b).unwrap();
        let edge = self.edge(i).min(1.0);
        self.bodies.wrapped[b] += self.pace_at(i, HUNTING) / between(WRAP_WORK, edge);
        self.practise(i, HUNTING);
        self.blunt(i, TOOL_WEAR);
        self.agents.worked[i] = true;
        if self.bodies.wrapped[b] >= 1.0 {
            self.bodies.within[b] = self.bodies.what[c];
            self.forget_body(c);
            self.note(Kind::Wrapped, self.agents.uid[i], self.bodies.uid[b], self.tile(i));
        }
        WORK_COST
    }

    /// Could a grave be dug on tile t?
    pub fn takes_grave(&self, t: usize) -> bool {
        let (g, map) = (&self.tiles, &self.map);
        let soft = !matches!(map.kind[t], SEA | FRESH | ROCK | SNOW) && map.mines[t] == NONE && map.props[t] == 0;
        let bare = g.home[t] < 0 && g.work[t] < 0 && g.site[t] < 0 && g.fire[t] <= 0 && !g.grave[t];
        // Nobody digs one in a field, or in a pen.
        let field = usize::try_from(g.plant_at[t]).is_ok_and(|f| self.plants.care[f] >= CARE);
        soft && bare && !field && !g.wet[t] && !g.ice[t] && !self.before_a_door(t) && self.pen_around(t).is_none()
    }

    /// The nearest tile that would.
    pub(crate) fn grave_near(&self, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let ring = |r: i32| {
            let all = (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)));
            all.filter(move |(dx, dy)| dx.abs().max(dy.abs()) == r)
        };
        (0..=2 * SIGHT).find_map(|r| {
            let near = ring(r).filter_map(|(dx, dy)| Some((dx * dx + dy * dy, self.map.grid.tile(x + dx, y + dy)?)));
            near.filter(|&(_, n)| self.takes_grave(n)).min().map(|n| n.1)
        })
    }

    pub fn can_inter(&self, i: usize) -> bool {
        let here = |b: usize| self.agents.bears[i] < 0 && self.lies_at(b) == self.tile(i);
        self.may_see_to_bodies(i) && self.takes_grave(self.tile(i)) && self.sees_to(i).is_some_and(here)
    }

    /// Digs, and closes the grave over the body.
    pub(crate) fn inter(&mut self, i: usize) -> f64 {
        let Some(b) = self.sees_to(i).filter(|_| self.can_inter(i)) else { return 0.0 };
        let t = self.tile(i);
        let soft = if self.tiles.rest[t] { SOFT_THERE } else { 1.0 };
        let work = soft * between(GRAVE_WORK, self.edge(i).min(1.0)) * (0.4 + 0.6 * self.bodies.size[b]);
        self.bodies.grave[b] += self.pace_at(i, FIELDWORK) * self.agents.mass[i] / work;
        self.practise(i, FIELDWORK);
        self.blunt(i, TOOL_WEAR);
        self.agents.worked[i] = true;
        if self.bodies.grave[b] >= 1.0 {
            self.tiles.grave[t] = true;
            if self.tiles.plant_at[t] >= 0 {
                self.uproot(self.tiles.plant_at[t] as usize);
            }
            self.laid_here(t);
            self.close_grave(i, b, t);
        }
        WORK_COST
    }

    /// Body b is buried from now on, by i.
    pub(super) fn close_grave(&mut self, i: usize, b: usize, t: usize) {
        // Bones have little left to give.
        let left = (1.5 * (1.0 - self.bodies.rot[b])).clamp(0.1, 1.0);
        (self.bodies.buried[b], self.bodies.seeps[b]) = (true, left);
        let kind = if self.bodies.within[b] != NOBODY { Kind::LaidToRest } else { Kind::Interred };
        self.note(kind, self.agents.uid[i], self.bodies.uid[b], t);
    }

    /// Where a watcher has them all bury their dead one way, the nearest grown one who is awake, fed, at nothing that
    /// matters and well away from the worst of the smell is sent to each body that lies near people.
    pub(crate) fn heed_custom(&mut self) {
        if !self.decays || self.custom < PLAIN_GRAVES || self.tick % CUSTOM_EVERY != 0 {
            return;
        }
        let all: Vec<usize> = self.unburied().filter(|&b| self.bodies.what[b] == A_PERSON && self.bodies.by[b] < 0).collect();
        for b in all {
            let t = self.lies_at(b);
            let Some(goal) = self.custom_for(b, t) else { continue };
            let (x, y) = self.map.grid.centre(t);
            let a = &self.agents;
            let far = |i: usize| (a.x[i] - x).hypot(a.y[i] - y);
            let lives = |i: usize| a.energy[i] > 0.0;
            let at_it = |i: usize| (a.ordered[i] || a.serves[i]) && matches!(a.goal[i], BURY | BURY_IN_BEAST | CARRY_OFF);
            if !(0..a.len()).any(|i| lives(i) && far(i) < MATTERS_WITHIN) || (0..a.len()).any(|i| lives(i) && a.buries[i] == b as i32 && at_it(i)) {
                continue;
            }
            // Where a village has people for it one of them goes, and the others stay at what they are at, as long as it can wait.
            if self.calls_digger(b, t, goal) {
                continue;
            }
            let a = &self.agents;
            let far = |i: usize| (a.x[i] - x).hypot(a.y[i] - y);
            let lives = |i: usize| a.energy[i] > 0.0;
            let soon = self.bodies.rot[b] > SOON_SMELLS;
            let nurses = |i: usize| a.female[i] && a.children[i] > 0 && (0..a.len()).any(|j| a.energy[j] > 0.0 && a.mother[j] == a.uid[i] && a.age[j] < NURSING);
            let able = |i: usize| {
                // Not from a field, a child or somebody they court: fewer would be born for it.
                // Once it will soon smell nobody waits for that any more.
                let spare = matches!(a.goal[i], IDLE | EXPLORE | PICK_UP | HANDIWORK | MARK_LAND | VISIT | WALL)
                    || soon && !(self.miners && a.sent[i]) && !matches!(a.goal[i], NAP | WATER | MEAL | FEED | ATTACK | RAID | GUARD | COURT | GATHER | TEND | CHASE);
                let well = a.energy[i] > FED_FOR_IT * a.cap[i] && a.water[i] > 0.4 * WATER_FULL && a.hurt[i] < 0.25 && self.tiles.reek[self.tile(i)] < 0.9;
                // Healers keep away from it, for the sake of those they go to next.
                let heals = self.healers && a.trade[i] == HEALCRAFT as i8;
                lives(i) && !heals && a.age[i] >= ADULT && a.asleep[i] <= 0 && !a.ordered[i] && !a.serves[i] && spare && well && a.pregnant[i] == 0 && !nurses(i) && far(i) < CALLED_FROM
            };
            if let Some(i) = (0..a.len()).filter(|&i| able(i)).min_by(|&i, &j| (far(i)).total_cmp(&(far(j)))) {
                // Where the village offers food for it, whoever goes is paid.
                let uid = self.bodies.uid[b];
                let paid = |k: &usize| self.jobs.number[*k] >= 0 && self.jobs.goal[*k] == goal && self.jobs.person[*k] == uid;
                match (0..self.jobs.len()).find(paid).filter(|&k| goal == BURY_IN_BEAST && self.can_be_hired(i, k)) {
                    Some(k) if self.take_job(i, k) => self.agents.ordered[i] = true,
                    _ => self.order(i, goal, t, None),
                }
            }
        }
    }

    /// What the custom asks for body b on tile t.
    pub(crate) fn custom_for(&self, b: usize, t: usize) -> Option<u8> {
        if self.custom == PLAIN_GRAVES {
            return Some(BURY);
        }
        if self.bodies.within[b] != NOBODY || self.beast_for(b).is_some() {
            return Some(BURY_IN_BEAST);
        }
        (self.near_homes(t) && !self.tiles.rest[t]).then_some(CARRY_OFF)
    }

    /// Is there a home so near that a body on tile t would trouble it?
    pub fn near_homes(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.centre(t);
        let homes = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0 && self.homes.owner[h] >= 0);
        homes.map(|h| self.map.grid.centre(self.homes.tile[h] as usize)).any(|(hx, hy)| (hx - x).hypot(hy - y) < OUT_OF_THE_WAY)
    }

    /// The nearest place to bring a body that is out of everybody's way.
    pub(crate) fn out_of_the_way(&self, i: usize, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let ring = |r: i32| {
            let all = (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)));
            all.filter(move |(dx, dy)| dx.abs().max(dy.abs()) == r)
        };
        if let Some(k) = self.resting_near(t) {
            return self.spot_in(k, t);
        }
        (1..=CARRIED_OFF).find_map(|r| {
            let there = ring(r).filter_map(|(dx, dy)| Some((dx * dx + dy * dy, self.map.grid.tile(x + dx, y + dy)?)));
            let fit = there.filter(|&(_, n)| self.takes_grave(n) && !self.near_homes(n) && self.way(i, t, n).is_some());
            fit.min().map(|n| n.1)
        })
    }
}
