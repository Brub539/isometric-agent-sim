//! Whose land this is, as far as eyes can tell: whom one knows, whose signs are on the ground, how
//! many there are of either. Nobody is told where a border runs, because there is none.

use super::senses::{raise, Senses};
use crate::brain::notebook::Notebook;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Does i count j as one of its own family? Relatives who never meet are strangers.
    pub fn ours(&self, i: usize, j: usize) -> bool {
        if !self.set.has(GROUPS) {
            return self.akin(i, j);
        }
        let close = self.parent_of(i, j) || self.parent_of(j, i);
        close || self.agents.line[i] == self.agents.line[j] && self.knows(i, j) >= KNOWN
    }

    /// Would i shoot at j when it shoots at strangers?
    pub fn strange(&self, i: usize, j: usize) -> bool {
        !self.ours(i, j) && !(self.set.has(GROUPS) && self.knows(i, j) >= KNOWN)
    }

    /// Signs of people i knows, itself among them, and of strangers in the block of tile t.
    pub fn signs_for(&self, i: usize, t: usize) -> (f32, f32, f32) {
        let (mut no_ours, mut no_theirs) = (1.0, 1.0);
        let mut add = |row: usize, much: f32| {
            let known = if row == i { 1.0 } else { self.knows(i, row) };
            no_ours *= 1.0 - much * known;
            no_theirs *= 1.0 - much * (1.0 - known);
        };
        self.trails_at(t).for_each(|(row, fresh)| add(row, fresh));
        let mark = self.mark_at(t);
        if let Some((row, much)) = mark {
            add(row, much);
        }
        (1.0 - no_ours, 1.0 - no_theirs, mark.map_or(0.0, |m| m.1))
    }

    /// Adds to every place on offer whose signs are there, and to the body who is around.
    pub fn sense_land(&self, i: usize, book: &Notebook, out: &mut Senses) {
        if !self.set.has(GROUPS) {
            return;
        }
        for q in 0..PLACES {
            let t = if q == 0 { self.tile(i) as i32 } else { out.goals[q] };
            let Ok(t) = usize::try_from(t) else { continue };
            let place = &mut out.places[q];
            let near = if q == 0 { 1.0 } else { place[P_NEAR] };
            place[P_THEIRS_WAS] = near * book.strangers_near(self, t);
            if place[P_RECALLED] == 0.0 {
                let (ours, theirs, mark) = self.signs_for(i, t);
                (place[P_OURS], place[P_THEIRS]) = (near * ours, near * theirs);
                place[P_MARKED] = near * mark;
            }
        }
        let known = |j: i32| usize::try_from(j).map_or(0.0, |j| self.knows(i, j));
        (out.me[S_FEEDS_KNOWN], out.me[S_FACES_KNOWN]) = (known(out.feeds), known(out.faces));
        let (mut friends, mut strangers) = (0.0, 0.0);
        let a = &self.agents;
        let reach = self.sight();
        self.crowd.each(a.x[i], a.y[i], reach, |j| {
            let grown = j != i && a.energy[j] > 0.0 && a.age[j] >= ADULT;
            if grown && self.sees(i, a.x[j], a.y[j], reach).is_some() {
                let how = self.knows(i, j);
                (friends, strangers) = (friends + how, strangers + 1.0 - how);
            }
        });
        out.me[S_FRIENDS] = (friends / CROWD).min(1.0);
        out.me[S_STRANGERS] = (strangers / CROWD).min(1.0);
    }

    /// How well i knows the one it looks at, shown with everything else about that one.
    pub(super) fn recognise(&self, i: usize, j: usize, near: f32, place: &mut [f32; PLACE]) {
        if self.set.has(GROUPS) {
            raise(place, P_KNOWN, near * self.knows(i, j));
        }
    }
}
