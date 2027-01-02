//! What stands in the way: of a step, of a look and of an arrow. Everyone who wants to know asks
//! here, so that there is one answer to it.
//!
//! Heights are in levels of land. A body reaches one level above whatever it stands on, and its eyes
//! are at the top.

use crate::constants::*;
use crate::simulation::World;

/// Who wants to pass: the row of a person, or of an animal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Person(usize),
    Animal(usize),
    /// Anybody of this family who lives on this tile, and of this village, for working out ways that many can share.
    Kin(i32, i32, i32),
}

/// What it takes to get from one tile to the next.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Open,
    /// So many ticks of climbing, for a grown body with free hands.
    Climb(f64),
    /// Down so many levels at once, which hurts.
    Drop(f64),
    Shut,
}

impl World {
    /// The wall, door or tower on tile t.
    #[inline]
    pub fn work_on(&self, t: usize) -> Option<usize> {
        let k = self.tiles.work[t];
        (k >= 0).then_some(k as usize)
    }

    /// How high what stands on tile t rises above the ground: 0 for nothing, 0.5 for a fence, 1 for a
    /// wall that hides a person, 2 and more for a tower. Homes are not counted.
    #[inline]
    pub fn rise(&self, t: usize) -> f64 {
        self.work_on(t)
            .map_or(0.0, |k| (self.works.wood[k] + self.works.stone[k]).ceil() * LOAD_RISE)
    }

    /// How high somebody on tile t stands above the ground: on top of a wall, but in a doorway on the
    /// ground.
    #[inline]
    pub fn footing(&self, t: usize) -> f64 {
        self.work_on(t).map_or(0.0, |k| if self.works.gate[k] { 0.0 } else { self.rise(t) })
    }

    /// Does whoever it is know how the latch of this door opens?
    pub fn knows_latch(&self, who: Who, k: usize) -> bool {
        let (family, home, of) = match who {
            Who::Person(i) => (self.agents.line[i], self.agents.home[i], self.agents.village[i]),
            Who::Kin(family, home, of) => (family, home, of),
            Who::Animal(a) => return self.is_let_through(a, k),
        };
        let village = self.works.village[k];
        village >= 0 && of == village
            || self.works.family[k] == family
            || home >= 0 && self.works.household[k] == home
            || self.has_rings && self.lives_inside(home, k)
    }

    /// How high tile t is for whoever wants to step on it.
    fn hurdle(&self, t: usize, who: Who) -> f64 {
        let Some(k) = self.work_on(t) else { return 0.0 };
        let through = self.works.gate[k] && (self.works.door[k] <= 0.0 || self.knows_latch(who, k));
        if through {
            0.0
        } else {
            self.rise(t)
        }
    }

    /// From one tile straight to the next, whatever stands at the corners.
    fn straight(&self, from: usize, to: usize, who: Who) -> Step {
        let shut = match who {
            Who::Person(i) => !self.may_enter(i, to),
            // One that was there when the roof went up finds its way out of a center.
            Who::Animal(_) => self.set.has(WALLS) && self.roof(to) >= HUT && !self.in_one_center(from, to),
            Who::Kin(..) => false,
        };
        let shut = shut || self.closed_site(to) && !self.closed_site(from);
        if shut || self.map.glows(to) {
            return Step::Shut;
        }
        let (mine, hurdle) = (self.footing(from), self.hurdle(to, who));
        let rises = self.map.height(to) - self.map.height(from);
        if let Who::Animal(a) = who {
            // Four legs go over single steps. A hunter also leaps a fence, and up or down a cliff that stops people
            // without a ladder: that is what it is built for. A wall on top of a step is too much for it.
            let hunter = self.animals.kind[a] == HUNTER;
            let steps = if hunter && hurdle == 0.0 && self.map.steep { POUNCES } else { WALKED };
            // Between the rails of a pen a snake slips through.
            let slips = self.animals.kind[a] == SNAKE
                && self.work_on(to).is_some_and(|k| self.works.rails[k]);
            let free = rises.abs() <= steps
                && (hurdle <= mine || slips || hunter && hurdle < LEAP * LOAD_RISE);
            return if free { Step::Open } else { Step::Shut };
        }
        if mine == 0.0 && hurdle == 0.0 {
            return self.map.step(from, to);
        }
        // From feet to feet. A single step of the ground is no climb, up or down, but what stands on it is one from
        // either side.
        let whole = rises + hurdle - mine;
        let up = rises - rises.clamp(-WALKED, WALKED) + hurdle - mine;
        if !self.map.steep {
            // As it was before, for trials: everybody gets over anything up to three levels that people raised.
            let cliff = rises - mine > WALKED || -rises - hurdle > WALKED;
            return match up {
                _ if cliff || whole.abs() > 3.0 || up > 3.0 => Step::Shut,
                up if up <= 0.0 => Step::Open,
                up => Step::Climb(CLIMB * up * up),
            };
        }
        let laddered = self.map.ladder(from, to);
        if up > 0.0 {
            return match whole.max(up) {
                high if laddered && high <= LADDER_REACHES => Step::Climb(ON_RUNGS * high),
                high if high <= CLIMBED => Step::Climb(CLIMB * up * up),
                _ => Step::Shut,
            };
        }
        match -whole {
            down if down <= WALKED => Step::Open,
            down if laddered && down <= LADDER_REACHES => Step::Climb(ON_RUNGS * down),
            down if down <= CLIMBED => Step::Climb(CLIMBS_DOWN * CLIMB * (down - WALKED).powi(2)),
            down if down <= JUMPED || self.map.kind[to] <= FRESH => Step::Drop(down),
            _ => Step::Shut,
        }
    }

    /// What it takes `who` to get from a tile to one of the eight around it. Two walls that touch at a
    /// corner close the way between them, and so do a wall and a cliff or a home.
    pub fn step_into(&self, from: usize, to: usize, who: Who) -> Step {
        if from == to {
            return Step::Open;
        }
        let ((x, y), (nx, ny)) = (self.map.grid.place(from), self.map.grid.place(to));
        let step = self.straight(from, to, who);
        if step == Step::Shut || x == nx || y == ny || self.works.tile.is_empty() {
            return step;
        }
        let beside = [(x, ny), (nx, y)].map(|(x, y)| self.map.grid.tile(x, y).unwrap());
        let walled = beside.iter().any(|&n| self.tiles.work[n] >= 0);
        let round = beside.iter().any(|&n| self.straight(from, n, who) == Step::Open);
        if walled && !round {
            Step::Shut
        } else {
            step
        }
    }

    /// Can `who` step from a tile to one of the eight around it, without climbing?
    #[inline]
    pub fn passes(&self, from: usize, to: usize, who: Who) -> bool {
        self.step_into(from, to, who) == Step::Open
    }

    /// Share of a body on tile `to` that is out of reach of a shot from tile `from`: 0 in the open, 1
    /// when there is no line at all. Hills, walls and shut homes stop arrows, and whoever shoots from
    /// higher up sees over more.
    pub fn hidden(&self, from: usize, to: usize) -> f64 {
        if from == to {
            return 0.0;
        }
        let shut = |t: usize| self.home_on(t).is_some_and(|h| self.shut(h));
        if shut(from) || shut(to) {
            return 1.0;
        }
        let ((x0, y0), (x1, y1)) = (self.map.grid.place(from), self.map.grid.place(to));
        let stands = |t: usize| self.map.level[t] as f64 + self.footing(t);
        let (eye, feet) = (stands(from) + 1.0, stands(to));
        let n = (x1 - x0).abs().max((y1 - y0).abs());
        // The lowest height above the target that the line still reaches.
        let mut lowest = if self.footing(to) >= 1.0 { feet + PARAPET } else { feet };
        for k in 1..n {
            let x = x0 + (2 * (x1 - x0) * k + n).div_euclid(2 * n);
            let y = y0 + (2 * (y1 - y0) * k + n).div_euclid(2 * n);
            let t = self.map.grid.tile(x, y).unwrap();
            let home = shut(t) as u8 as f64;
            let top = self.map.level[t] as f64 + self.rise(t).max(home);
            lowest = lowest.max(eye + (top - eye) * n as f64 / k as f64);
        }
        (lowest - feet).clamp(0.0, 1.0)
    }

    /// Are two who stand close together kept apart by a wall, or by the height one stands at?
    pub fn out_of_arm(&self, t: usize, u: usize) -> bool {
        if self.works.tile.is_empty() || t == u {
            return false;
        }
        let stands = |t: usize| self.map.level[t] as f64 + self.footing(t);
        let raised = self.footing(t) + self.footing(u) > 0.0;
        if raised && (stands(t) - stands(u)).abs() > 1.0 {
            return true;
        }
        let ((x, y), (ux, uy)) = (self.map.grid.place(t), self.map.grid.place(u));
        let between = self.map.grid.tile((x + ux).div_euclid(2), (y + uy).div_euclid(2)).unwrap();
        let high = self.map.level[between] as f64 + self.rise(between);
        between != t && between != u && high >= stands(t).max(stands(u)) + 1.0
    }

    /// Does nothing that people raised stand in the way of a step?
    pub fn clear_ahead(&self, (x, y): (i32, i32), (nx, ny): (i32, i32), i: usize) -> bool {
        let grid = self.map.grid;
        self.works.tile.is_empty()
            || self.passes(grid.tile(x, y).unwrap(), grid.tile(nx, ny).unwrap(), Who::Person(i))
    }

    /// Goes on climbing if step a from tile t leads over something tall, or jumps down. Returns the energy it took.
    pub fn climb(&mut self, i: usize, t: usize, a: usize, (x, y): (f64, f64)) -> Option<f64> {
        let (tx, ty) = self.map.grid.place(t);
        let there = self.map.grid.tile(tx + STEP_X[a], ty + STEP_Y[a])?;
        if self.map.grid.tile(x.floor() as i32, y.floor() as i32) != Some(there) {
            return None;
        }
        let ticks = match self.step_into(t, there, Who::Person(i)) {
            Step::Climb(ticks) => ticks,
            Step::Drop(high) => {
                (self.agents.x[i], self.agents.y[i]) = (x, y);
                self.falls(i, high);
                return Some(0.0);
            }
            _ => return None,
        };
        let ticks = self.climbing_ticks(i, t, there, ticks);
        // What one holds is in the way: a full load makes it take three times as long.
        let load = self.agents.held[i] / (HANDS * self.agents.mass[i]) + self.agents.load[i];
        let fit = 1.0 - 0.5 * self.agents.hurt[i].min(1.0);
        self.agents.climbed[i] += fit / (1.0 + 2.0 * load);
        self.agents.worked[i] = true;
        (self.agents.climbs_to[i], self.agents.climbs_for[i]) = (there as i32, ticks);
        if self.loses_hold(i, t, there) {
            return Some(0.0);
        }
        if self.agents.climbed[i] >= ticks {
            (self.agents.x[i], self.agents.y[i]) = (x, y);
            self.agents.climbed[i] = 0.0;
        }
        Some(CLIMB_COST * self.agents.mass[i])
    }
}
