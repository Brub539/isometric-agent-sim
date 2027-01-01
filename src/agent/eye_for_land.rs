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

    /// Signs of people i knows, itself among them, and of strangers in the block of tile t.
    pub fn signs_for(&self, i: usize, t: usize) -> (f32, f32) {
        let (mut no_ours, mut no_theirs) = (1.0, 1.0);
        self.trails_at(t).for_each(|(row, much)| {
            let known = if row == i { 1.0 } else { self.knows(i, row) };
            no_ours *= 1.0 - much * known;
            no_theirs *= 1.0 - much * (1.0 - known);
        });
        (1.0 - no_ours, 1.0 - no_theirs)
    }

    /// Adds to every place on offer whose signs are there.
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
                let (ours, theirs) = self.signs_for(i, t);
                (place[P_OURS], place[P_THEIRS]) = (near * ours, near * theirs);
            }
        }
        let known = |j: i32| usize::try_from(j).map_or(0.0, |j| self.knows(i, j));
        out.me[S_FACES_KNOWN] = known(out.faces);
    }

    /// How well i knows the one it looks at, shown with everything else about that one.
    pub(super) fn recognise(&self, i: usize, j: usize, near: f32, place: &mut [f32; PLACE]) {
        self.see_standing(i, j, near, place);
        if self.set.has(GROUPS) {
            raise(place, P_KNOWN, near * self.knows(i, j));
            if self.tick - self.agents.hit_at[j] < OUTCRY {
                raise(place, P_WRONGED, near);
            }
            raise(place, P_WRONGS, near * self.wrongs(i, j));
        }
    }

    /// Did j just strike somebody, or help itself to what grows on the land of i? From 0 to 1, the more the better i
    /// knows whom it hit, or the plainer it is whose land that is.
    pub(super) fn wrongs(&self, i: usize, j: usize) -> f32 {
        let took = usize::try_from(self.agents.took[j]).ok();
        let loss = match took.filter(|_| self.tick - self.agents.took_at[j] < OUTCRY) {
            Some(t) => self.loss_of(i, j, t),
            None => 0.0,
        };
        let hit = usize::try_from(self.agents.hits[j]).ok().filter(|&k| k != i);
        let blow = match hit.filter(|_| self.tick - self.agents.hits_at[j] < OUTCRY) {
            Some(k) if self.akin(i, k) => 1.0,
            Some(k) => 0.2 + 0.8 * self.knows(i, k),
            None => 0.0,
        };
        loss.max(blow)
    }
}
