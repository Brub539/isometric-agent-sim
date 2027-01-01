//! The dead. Whoever dies stays where they fell, and so does every animal. Bodies rot in stages, the warmer the
//! faster, and foul the air around them until they are bones. All numbers are in constants/plague.rs.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// How strongly a body smells next to its worst, by how far it has rotted.
pub fn reeks(rot: f64, ill: bool) -> f64 {
    let [full, last] = REEKS_MOST;
    let least = if ill { DIED_SICK } else { 0.0 };
    match rot {
        r if r >= 1.0 => 0.0,
        r if r > last => (1.0 - r) / (1.0 - last),
        r if r >= full => 1.0,
        r => ((r - REEKS_FROM) / (full - REEKS_FROM)).max(least),
    }
}

/// Which of the STAGES it is in.
pub fn stage(rot: f64) -> usize {
    STAGES.iter().rposition(|&from| rot >= from).unwrap_or(0)
}

impl World {
    /// Whether the dead stay and rot from now on. When that ends, all that lies about or is in the ground is gone at
    /// once, and so is what it did to the air and the ground. Whoever is ill gets over it, or doesn't.
    pub fn let_rot(&mut self, yes: bool) {
        self.decays = yes;
        if yes {
            return;
        }
        for b in 0..self.bodies.len() {
            if self.bodies.what[b] != NOBODY {
                self.forget_body(b);
            }
        }
        self.reeking.drain(..).for_each(|t| self.tiles.reek[t as usize] = 0.0);
        self.fouled.drain(..).for_each(|t| self.tiles.foul[t as usize] = 0.0);
        self.tiles.grave.fill(false);
        self.tiles.rest.fill(false);
        self.resting.clear();
        self.vaults.clear();
    }

    /// The rows of bodies that lie somewhere in the open or are carried.
    pub fn unburied(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.bodies.len()).filter(|&b| self.bodies.what[b] != NOBODY && !self.bodies.buried[b])
    }

    fn lay_body(&mut self, what: u8, t: usize, (x, y): (f64, f64)) -> Option<usize> {
        // The sea and the rivers keep what falls into them.
        if !self.decays || self.swims(t) {
            return None;
        }
        let empty = (0..self.bodies.len()).find(|&b| self.bodies.what[b] == NOBODY);
        let b = empty.unwrap_or_else(|| self.bodies.push());
        self.bodies.clear(b);
        (self.bodies.what[b], self.bodies.tile[b], self.bodies.since[b]) = (what, t as u32, self.tick);
        (self.bodies.x[b], self.bodies.y[b]) = (x, y);
        Some(b)
    }

    /// i has died, and stays where it is.
    pub(crate) fn leave_body(&mut self, i: usize, why: u8) {
        self.set_down(i);
        // Fire leaves nothing that could rot.
        if why == BURNT {
            return;
        }
        let (t, place) = (self.tile(i), (self.agents.x[i], self.agents.y[i]));
        let Some(b) = self.lay_body(A_PERSON, t, place) else { return };
        let grown = (self.agents.age[i] as f64 / ADULT as f64).min(1.0);
        self.bodies.size[b] = 0.25 + 0.75 * grown;
        (self.bodies.uid[b], self.bodies.house[b]) = (self.agents.uid[i], self.agents.house[i]);
        self.bodies.ill[b] = self.agents.sick[i] > 0;
        self.note(Kind::Died, self.agents.uid[i], why as i32, t);
    }

    /// Animal a has died, by whatever it was.
    pub(crate) fn leave_carcass(&mut self, a: usize) {
        // Of a snake hardly anything is left to lie about.
        if self.animals.kind[a] == SNAKE {
            return;
        }
        let place = (self.animals.x[a], self.animals.y[a]);
        let t = self.heart(self.animal_tile(a));
        let Some(b) = self.lay_body(self.animals.kind[a], t, place) else { return };
        self.bodies.size[b] = self.grown(a);
        self.bodies.uid[b] = self.animals.uid[a];
        self.bodies.ill[b] = self.animals.sick[a] > 0;
    }

    /// Time does its work on the dead, and the air over them is what they make of it.
    pub(crate) fn rot_bodies(&mut self) {
        if !self.decays {
            return;
        }
        for b in 0..self.bodies.len() {
            if self.bodies.what[b] == NOBODY {
                continue;
            }
            if let Ok(i) = usize::try_from(self.bodies.by[b]) {
                let t = self.tile(i) as u32;
                (self.bodies.tile[b], self.bodies.x[b], self.bodies.y[b]) = (t, self.agents.x[i], self.agents.y[i]);
            }
            let rot = self.bodies.rot[b];
            let ticks = if rot >= 1.0 {
                BONES_LAST
            } else {
                let warm = self.growing_warmth(self.bodies.tile[b] as usize);
                ROTS_IN[self.bodies.what[b] as usize] / (FROZEN_ROT + (1.0 - FROZEN_ROT) * warm)
            };
            self.bodies.rot[b] = (rot + 1.0 / ticks).min(2.0);
            let bare = rot < 1.0 && self.bodies.rot[b] >= 1.0;
            if bare && self.bodies.below[b] < 0 && !(self.bodies.buried[b] && self.bodies.within[b] == NOBODY) {
                // What the flesh was is in the soil now. From a plain grave it goes too deep, and fouls.
                self.feed_soil(self.bodies.tile[b] as usize, FEEDS * self.bodies.size[b].min(1.0));
            }
            if self.bodies.rot[b] >= 2.0 && !self.bodies.buried[b] {
                self.forget_body(b);
            }
        }
        if self.tick % self.every(REEK_EVERY) == 0 {
            self.foul_the_air();
        }
    }

    /// Nothing is left of body b.
    pub(super) fn forget_body(&mut self, b: usize) {
        if let Ok(i) = usize::try_from(self.bodies.by[b]) {
            self.agents.bears[i] = -1;
        }
        self.bodies.clear(b);
    }

    fn foul_the_air(&mut self) {
        self.reeking.drain(..).for_each(|t| self.tiles.reek[t as usize] = 0.0);
        let round = REEK_REACH as i32;
        for b in 0..self.bodies.len() {
            let g = &self.bodies;
            if g.what[b] == NOBODY || g.buried[b] {
                continue;
            }
            let kept = if g.within[b] != NOBODY { WRAPPED } else { 1.0 };
            let much = REEK_OF[g.what[b] as usize] * g.size[b].sqrt() * reeks(g.rot[b], g.ill[b]) * kept;
            if much <= 0.0 {
                continue;
            }
            let (x, y) = self.map.grid.place(g.tile[b] as usize);
            for (dx, dy) in (-round..=round).flat_map(|dy| (-round..=round).map(move |dx| (dx, dy))) {
                let near = much * (1.0 - ((dx * dx + dy * dy) as f64).sqrt() / REEK_REACH);
                let Some(t) = self.map.grid.tile(x + dx, y + dy).filter(|_| near > 0.0) else { continue };
                if self.tiles.reek[t] <= 0.0 {
                    self.reeking.push(t as u32);
                }
                self.tiles.reek[t] = 1.0 - (1.0 - self.tiles.reek[t]) * (1.0 - near);
            }
        }
    }

    /// What lies on tile t, in the words of any place.
    pub(crate) fn see_bodies(&self, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.decays {
            return;
        }
        place[P_REEK] = near * self.tiles.reek[t] as f32;
        place[P_FOUL] = near * self.tiles.foul[t] as f32;
        if self.bodies.len() == 0 {
            return;
        }
        for b in self.unburied().filter(|&b| self.lies_at(b) == t && self.bodies.by[b] < 0) {
            let k = if self.bodies.what[b] == A_PERSON { P_BODY } else { P_CARCASS };
            place[k] = place[k].max(near * self.bodies.size[b] as f32);
        }
    }

    /// The body that i would notice first: somebody's before an animal's, and the nearest.
    pub(crate) fn body_in_view(&self, i: usize, here: usize) -> Option<usize> {
        if !self.decays || self.bodies.len() == 0 || self.agents.bears[i] >= 0 {
            return None;
        }
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let reach = self.sight();
        let far = |b: usize| {
            let (bx, by) = self.map.grid.centre(self.lies_at(b));
            (bx - x).hypot(by - y) + if self.bodies.what[b] == A_PERSON { 0.0 } else { SIGHT as f64 }
        };
        let seen = |b: &usize| {
            let t = self.lies_at(*b);
            let (bx, by) = self.map.grid.centre(t);
            let away = (bx - x).hypot(by - y);
            t != here && self.bodies.by[*b] < 0 && away <= reach && (away <= REEK_REACH || self.clear_view(here, t))
        };
        let near = self.unburied().filter(seen).map(|b| (far(b), b));
        near.min_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1))).map(|n| self.lies_at(n.1))
    }

    /// The tile of body b, or the heart of the building that stands over it now.
    pub fn lies_at(&self, b: usize) -> usize {
        self.heart(self.bodies.tile[b] as usize)
    }
}
