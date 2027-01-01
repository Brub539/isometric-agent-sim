//! Places for the dead below ground. Near homes, a dry dead end of a cave or of an old mine does as well as ground that
//! was set aside, and takes none that could be sown or built on. Whoever buries somebody brings them where it is less
//! of a way, and below where the ground above has no room. What a plain grave fouls stays below: that room and the blocks
//! around it, and whoever is there can fall ill.

use super::below::digging::OUTSIDE;
use crate::constants::*;
use crate::simulation::World;

/// A room below where the dead are laid.
#[derive(Clone, Debug, PartialEq)]
pub struct Vault {
    /// Its block, the tile of its entrance, and the ticks of walking between the two.
    pub room: u32,
    pub door: u32,
    pub ticks: u32,
    pub since: i32,
    /// How many have been laid here.
    pub laid: u32,
    /// It stands open and dry.
    pub open: bool,
}

/// Where somebody is to be buried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rest {
    /// The tile of the grave.
    Ground(usize),
    /// The block of the room.
    Below(usize),
}

impl World {
    /// Who lies in this room.
    pub fn lie_in(&self, room: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.bodies.len()).filter(move |&b| self.bodies.what[b] != NOBODY && self.bodies.below[b] == room as i32)
    }

    fn has_room_below(&self, v: &Vault) -> bool {
        v.open && self.lie_in(v.room as usize).count() < VAULT_HOLDS
    }

    /// Where the body on tile t is brought, of the ground that is set aside there and the rooms below. None if nobody lives
    /// near, or nothing is fit for it.
    pub(crate) fn place_for_dead(&mut self, i: usize, t: usize) -> Option<Rest> {
        let (x, y) = self.map.grid.centre(t);
        let steps = |n: usize| {
            let (u, v) = self.map.grid.centre(n);
            A_STEP * (u - x).hypot(v - y)
        };
        let below = self.room_for_dead(i, t);
        let ground = self.resting_near(t).filter(|_| self.rests).and_then(|k| self.spot_in(k, t));
        // New ground is some way off, as it has to keep away from the doors.
        let above = ground.map_or(A_STEP * FROM_DOORS, steps) + GRAVE_WORK[0];
        // Whoever goes in has to come out again.
        let nearer = below.as_ref().filter(|v| steps(v.door as usize) + 2.0 * v.ticks as f64 <= above).is_some();
        if !nearer {
            if let Some(t) = ground.or_else(|| self.brought_to(i, t)) {
                return Some(Rest::Ground(t));
            }
        }
        let new = below?;
        let room = new.room as usize;
        if !self.vaults.iter().any(|v| v.room == new.room) {
            self.note(super::Kind::SetAside, self.agents.uid[i], room as i32, new.door as usize);
            self.vaults.push(new);
        }
        Some(Rest::Below(room))
    }

    /// The room that i could bring a body from tile t to: one that is in use, or else a new one for those who live here.
    fn room_for_dead(&self, i: usize, t: usize) -> Option<Vault> {
        if !self.rests || !self.rests_below || !self.below.on || self.agents.tired[i] > TOO_TIRED_FOR_IT {
            return None;
        }
        let (x, y) = self.map.grid.centre(t);
        let far = |n: u32| {
            let (u, v) = self.map.grid.centre(n as usize);
            (u - x).hypot(v - y)
        };
        let walks = |n: u32| n as usize == t || self.way(i, t, n as usize).is_some();
        let near = self.vaults.iter().filter(|v| far(v.door) <= BROUGHT_FROM && self.has_room_below(v));
        let near = near.min_by(|p, q| far(p.door).total_cmp(&far(q.door)).then(p.room.cmp(&q.room)));
        if let Some(v) = near.filter(|v| walks(v.door)) {
            return Some(v.clone());
        }
        if self.homes_around(t) < HOMES_WITH_GROUND {
            return None;
        }
        let taken = |c: usize| self.vaults.iter().any(|v| v.room as usize == c);
        let (door, room, ticks) = self.room_near(t, BROUGHT_FROM as i32, |c| !taken(c))?;
        let new = Vault { room: room as u32, door: door as u32, ticks, since: self.tick, laid: 0, open: true };
        (ticks <= DEEPEST_REST && walks(new.door)).then_some(new)
    }

    /// A room that has fallen in, filled with water or was dug on takes nobody any more, and it is forgotten once nobody
    /// lies there.
    pub(crate) fn see_to_vaults(&mut self) {
        if self.vaults.is_empty() || self.tick % (DAY / 4) != 0 {
            return;
        }
        let mut all = std::mem::take(&mut self.vaults);
        for v in &mut all {
            v.open = self.is_a_room(v.room as usize);
        }
        all.retain(|v| v.open || self.lie_in(v.room as usize).next().is_some());
        self.vaults = all;
    }

    /// Would whoever digs block c away break into a room of the dead?
    pub fn beside_the_dead(&self, c: usize) -> bool {
        let (t, z) = self.below.place(c);
        let (x, y) = self.below.grid.place(t);
        self.vaults.iter().any(|v| {
            let (n, up) = self.below.place(v.room as usize);
            let (u, w) = self.below.grid.place(n);
            (x - u).abs() + (y - w).abs() <= 1 && (z - up).abs() <= 1
        })
    }

    /// How badly block c is fouled by those who were laid plainly into a room near it. It goes along the hollows and not
    /// through rock.
    pub fn foul_below(&self, c: usize) -> f64 {
        if self.vaults.is_empty() {
            return 0.0;
        }
        let (mut line, mut k, mut worst) = (vec![(c, 0)], 0, 0.0f64);
        while k < line.len() {
            let (at, far) = line[k];
            k += 1;
            if self.vaults.iter().any(|v| v.room as usize == at) {
                let plain = self.lie_in(at).filter(|&b| self.bodies.within[b] == NOBODY);
                worst = plain.map(|b| self.gives_off(b) * SEEPS[far]).fold(worst, f64::max);
            }
            if far as i32 == SEEP_REACH {
                continue;
            }
            self.below.around(at, |d, _| {
                if self.below.hollow(&self.map, d) && !line.iter().any(|l| l.0 == d) {
                    line.push((d, far + 1));
                }
            });
        }
        worst
    }

    /// The next thing that somebody does who is below with a body on its shoulder: on to the room, and lay it there. None
    /// if there is nothing for it to do here any more.
    pub(crate) fn bears_below(&mut self, i: usize) -> Option<u8> {
        let (Ok(_), true) = (usize::try_from(self.agents.bears[i]), matches!(self.agents.goal[i], BURY | BURY_IN_BEAST)) else { return None };
        let room = self.room_in_mind(i)?;
        let c = self.agents.below[i] as usize;
        if !self.vaults.iter().any(|v| v.room as usize == room && self.has_room_below(v)) {
            self.agents.goal_had[i] = 0.0;
            return None;
        }
        if c == room {
            return Some(INTER);
        }
        let mut next = None;
        self.explore(c, -1.0, |d, _, first, _| {
            next = next.or((d == room).then_some(first));
            next.is_some()
        });
        let Some(next) = next else {
            self.agents.goal_had[i] = 0.0;
            return None;
        };
        self.agents.face[i] = next as i32;
        Some(INTO)
    }

    /// Can one walk from this block to that room?
    pub(crate) fn leads_to(&self, from: usize, room: usize) -> bool {
        let mut found = false;
        self.explore(from, -1.0, |c, _, _, _| {
            found |= c == room;
            found
        });
        found
    }

    /// The room that i means to bring the body to, if it is one below.
    pub(crate) fn room_in_mind(&self, i: usize) -> Option<usize> {
        let had = self.agents.goal_had[i];
        (had >= BELOW_FROM).then(|| (had - BELOW_FROM) as usize)
    }

    /// Lays the body down that i carries, in the room where it stands, and closes the place with stones.
    pub(crate) fn lay_in_room(&mut self, i: usize) -> f64 {
        let Ok(b) = usize::try_from(self.agents.bears[i]) else { return 0.0 };
        let room = self.agents.below[i];
        let Some(k) = self.vaults.iter().position(|v| v.room as i32 == room && self.has_room_below(v)) else { return 0.0 };
        self.bodies.grave[b] += self.pace_at(i, STONEWORK) * self.agents.mass[i] / (VAULT_WORK * (0.4 + 0.6 * self.bodies.size[b]));
        self.practise(i, STONEWORK);
        self.agents.worked[i] = true;
        if self.bodies.grave[b] >= 1.0 {
            (self.agents.bears[i], self.bodies.by[b], self.bodies.below[b]) = (-1, -1, room);
            self.bodies.tile[b] = self.vaults[k].door;
            self.vaults[k].laid += 1;
            self.close_grave(i, b, self.vaults[k].door as usize);
            self.agents.face[i] = OUTSIDE;
            self.below.news += 1;
        }
        WORK_COST
    }
}
