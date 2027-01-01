//! What happens at the door of a home: who may come in, breaking in, barring the way, and who lives
//! there afterwards.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Does the door of home h keep strangers out? One that nobody owns any more stands open.
    pub fn shut(&self, h: usize) -> bool {
        self.homes.strength[h] >= HUT
            && self.homes.door[h] > 0.0
            && self.homes.owner[h] >= 0
            && self.homes.ajar[h] <= self.tick
    }

    /// Is there a wall between two tiles that nobody can reach through?
    pub fn walled(&self, t: usize, u: usize) -> bool {
        let shut = |t: usize| self.home_on(t).is_some_and(|h| self.shut(h));
        t != u && (shut(t) || shut(u) || self.out_of_arm(t, u))
    }

    /// Can i strike at j? Out of the door of its own home it can, though nobody can strike in.
    pub fn reaches(&self, i: usize, j: usize) -> bool {
        let (t, u) = (self.tile(i), self.tile(j));
        let inside = self.home_on(t).is_some_and(|h| self.belongs(i, h));
        !self.walled(t, u) || inside && self.home_on(u).is_none() && !self.out_of_arm(t, u)
    }

    /// Whoever of the household goes through a shut door opens it, in or out, and for a moment it is
    /// open to everybody: to the friend one goes out to meet, and to whoever lurks beside it.
    pub(crate) fn through_door(&mut self, i: usize, from: usize, to: usize) {
        let within = self.tiles.home[from] >= 0 && self.tiles.home[from] == self.tiles.home[to];
        if from == to || within || !self.set.has(GROUPS) {
            return;
        }
        if let Some(h) = self.home_on(to).filter(|&h| !self.belongs(i, h)) {
            if self.homes.strength[h] >= HUT && self.homes.ajar[h] > self.tick {
                self.note(Kind::LetIn, self.agents.uid[i], self.homes.owner[h], to);
            }
        }
        for t in [from, to] {
            if let Some(h) = self.home_on(t).filter(|&h| self.belongs(i, h)) {
                self.homes.ajar[h] = self.tick + AJAR;
            }
        }
    }

    /// Home is where one sleeps. Whoever has slept in the home of others knows from then on how its
    /// latch opens, and leaves its old home to those who still live there.
    pub fn settle(&mut self, i: usize, t: usize) {
        let lived_in = |&h: &usize| self.homes.owner[h] >= 0 && self.homes.village[h] < 0;
        let Some(h) = self.home_on(t).filter(lived_in) else { return };
        if !self.set.has(GROUPS) || self.agents.home[i] == t as i32 {
            return;
        }
        if !self.at_home_with(i, h) {
            return;
        }
        let empty = !(0..self.agents.len())
            .any(|j| self.agents.energy[j] > 0.0 && self.agents.home[j] == t as i32);
        if empty {
            self.homes.house[h] = self.agents.house[i];
        } else if self.homes.house[h] != self.agents.house[i] {
            self.join_house(i, Some(self.homes.house[h]));
        }
        self.bequeath(i);
        self.agents.home[i] = t as i32;
        self.note(Kind::MovedIn, self.agents.uid[i], self.homes.owner[h], t);
    }

    /// Is one of i's family living in home h, or nobody any more? Others sleep there as guests: it does
    /// not become theirs.
    fn at_home_with(&self, i: usize, h: usize) -> bool {
        let (a, t) = (&self.agents, self.homes.tile[h] as i32);
        let mut lives =
            (0..a.len()).filter(|&j| j != i && a.energy[j] > 0.0 && a.home[j] == t).peekable();
        lives.peek().is_none()
            || lives.any(|j| self.akin(i, j) || self.parent_of(i, j) || self.parent_of(j, i))
    }

    /// How many grown members of its household are in home h and could stand up to someone.
    pub fn guards(&self, h: usize) -> usize {
        let mut count = 0;
        self.each_inside(h, |j| {
            let grown = self.agents.age[j] >= ADULT && self.agents.hurt[j] < DRIVEN_OUT;
            count += (grown && self.belongs(j, h)) as usize;
        });
        count
    }

    /// Nobody comes in when it is full, and no stranger while the door is shut. Whoever is inside
    /// has to see to it that those who break in go out again.
    pub fn may_enter(&self, i: usize, t: usize) -> bool {
        let Some(h) = self.home_on(t) else { return true };
        if self.tiles.heart[t] >= 0 || self.homes.wide[h] > 1 || self.homes.deep[h] > 1 {
            // From one of its squares to the next there is nothing in the way.
            if self.home_on(self.ground(i)) == Some(h) {
                return true;
            }
        }
        if self.has_limits {
            return (self.belongs(i, h) || !self.shut(h)) && self.finds_room(i, h);
        }
        let mut inside = 0.0;
        self.each_inside(h, |j| inside += (j != i && !self.agents.carried[j]) as u8 as f64);
        inside < gives(&ROOM, self.homes.strength[h]) && (self.belongs(i, h) || !self.shut(h))
    }

    /// The home of others next to i whose door is shut.
    pub fn strange_home(&self, i: usize) -> Option<usize> {
        let mut found = None;
        self.map.grid.sides(self.ground(i), |n| found = found.or(self.home_on(n)));
        found.filter(|&h| self.shut(h) && !self.belongs(i, h))
    }

    /// Breaks into a home, blow by blow. It can be heard.
    pub fn batter(&mut self, i: usize, h: usize, power: f64) {
        let t = self.homes.tile[h] as usize;
        self.homes.door[h] = (self.homes.door[h] - BREAKS * power).max(0.0);
        self.homes.struck[h] = self.tick;
        self.note(Kind::Raided, self.agents.uid[i], self.homes.owner[h], t);
        if self.homes.door[h] <= 0.0 {
            self.note(Kind::BrokenIn, self.agents.uid[i], self.homes.owner[h], t);
        }
        self.mark(t);
    }

    /// Has somebody struck this door just now?
    pub fn raided(&self, h: usize) -> bool {
        self.tick - self.homes.struck[h] < ALARM
    }

    /// What a door withstands without a bar: more in a house than in a hut.
    pub fn sound_door(&self, h: usize) -> f64 {
        if !self.is_roofed(h) {
            return 0.0;
        }
        gives(&DOORS, self.homes.strength[h])
    }

    pub(super) fn needs_work(&self, i: usize, h: usize) -> bool {
        let wood = self.has_wood(i, 1e-3) || self.map.wood_at(self.homes.tile[h] as usize);
        let strength = self.homes.strength[h];
        let most = self.could_be(h);
        wood && strength < SOUND_HUT.min(most) - SLIGHT
            || strength < HOUSE.min(most) && strength >= HUT && (wood || self.has_blocks(i)) && !self.must_level(h)
            || wood && self.homes.door[h] < self.sound_door(h)
            || self.homes.wood[h] > 0.0 && self.homes.door[h] < self.sound_door(h) + BAR
    }

    /// Wedges the door shut from inside with wood from the pile.
    pub(super) fn bar(&mut self, i: usize, h: usize, work: f64) {
        let barred = self.homes.door[h] > self.sound_door(h);
        let most =
            (self.homes.wood[h] / BAR_WOOD).min(self.sound_door(h) + BAR - self.homes.door[h]);
        let some = work.min(most).max(0.0);
        self.homes.door[h] += some;
        self.homes.wood[h] -= some * BAR_WOOD;
        if !barred && some > 0.0 {
            let t = self.homes.tile[h] as usize;
            self.note(Kind::Barred, self.agents.uid[i], -1, t);
        }
    }

    /// A door is no better than its walls, and a bar holds only while somebody is inside.
    pub(super) fn wear_door(&mut self, h: usize) {
        let mut most = self.sound_door(h);
        if self.homes.door[h] > most {
            let mut manned = false;
            self.each_inside(h, |_| manned = true);
            most += if manned { BAR } else { 0.0 };
        }
        self.homes.door[h] = self.homes.door[h].min(most);
    }

    /// Whoever comes to stay owns a home from now on, and brings along the children who are not
    /// grown up. Those who lived here have lost it.
    pub(super) fn move_into(&mut self, i: usize, h: usize) {
        let (t, uid, line) = (self.homes.tile[h], self.agents.uid[i], self.agents.line[i]);
        let had = self.homes.owner[h];
        if had != uid && self.homes.strength[h] > 0.0 {
            self.note(Kind::Taken, uid, had, t as usize);
        }
        self.make_home(i, h);
        self.bequeath(i);
        for j in 0..self.agents.len() {
            if self.parent_of(i, j) && self.agents.age[j] < ADULT {
                self.agents.home[j] = t as i32;
            } else if self.agents.home[j] == t as i32 && self.agents.line[j] != line {
                self.agents.home[j] = -1;
            } else if self.agents.home[j] == t as i32 {
                self.agents.house[j] = self.agents.house[i];
            }
        }
        (self.homes.owner[h], self.homes.family[h]) = (uid, line);
        self.agents.home[i] = t as i32;
    }

    /// Whoever is beaten at home finds itself outside.
    pub fn drive_out(&mut self, i: usize, j: usize) {
        let t = self.tile(j);
        if self.home_on(t).is_none() || self.agents.hurt[j] < DRIVEN_OUT {
            return;
        }
        // Straight on in the first direction in which that leads out of it.
        let (x, y) = self.map.grid.place(self.ground(j));
        let leads = |a: usize, far: i32| {
            let (nx, ny) = (x + far * STEP_X[a], y + far * STEP_Y[a]);
            let n = self.map.grid.tile(nx, ny)?;
            let step = self.map.passable(nx - STEP_X[a], ny - STEP_Y[a], nx, ny);
            step.then_some(self.tiles.home[n] == self.tiles.home[t])
        };
        let out = (1..=LONGEST as i32).find_map(|far| {
            let clear = |a: &usize| (1..far).all(|k| leads(*a, k) == Some(true)) && leads(*a, far) == Some(false);
            (1..AROUND).find(clear).map(|a| (a, far as f64))
        });
        let Some((a, far)) = out else { return };
        self.agents.x[j] += far * STEP_X[a] as f64;
        self.agents.y[j] += far * STEP_Y[a] as f64;
        self.note(Kind::DrivenOut, self.agents.uid[i], self.agents.uid[j], t);
    }
}
