//! Packs keep to an area of their own. Herds of people and people themselves would feed any number of wolves, so what holds
//! them is room and not only food: where enough of them live, no more are born, and whoever is the youngest there goes off to
//! look for a place. And so that they don't die out instead, a pack watches over its cubs, hungry wolves go where they smell
//! something to eat, and where hardly any live a wolf bears two cubs. Where prey runs short they starve, as before.

use crate::agent::senses::direction;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The other grown wolves whose area this is as well.
    fn packmates(&self, a: usize, mut f: impl FnMut(usize)) {
        let w = &self.animals;
        self.wild_around((w.x[a], w.y[a]), TERRITORY, false, |b| {
            let near = (w.x[b] - w.x[a]).hypot(w.y[b] - w.y[a]) < TERRITORY;
            if b != a && near && w.kind[b] == HUNTER && w.food[b] > 0.0 && w.age[b] >= GROWN_AT {
                f(b);
            }
        });
    }

    /// Is a a grown wolf that lives by these rules?
    fn is_in_a_pack(&self, a: usize) -> bool {
        self.pack_size > 0 && self.circle.on && self.animals.kind[a] == HUNTER && self.animals.age[a] >= GROWN_AT
    }

    fn others_here(&self, a: usize) -> usize {
        let mut others = 0;
        self.packmates(a, |_| others += 1);
        others
    }

    /// Is there room for cubs of a where it lives?
    pub(super) fn has_room_for_cubs(&self, a: usize) -> bool {
        !self.is_in_a_pack(a) || self.others_here(a) < self.pack_size
    }

    /// Where hardly any others live a wolf bears two at a time. So they come back after hard years.
    pub(super) fn has_much_room(&self, a: usize) -> bool {
        self.is_in_a_pack(a) && self.others_here(a) < TWINS_BELOW
    }

    /// Snakes take cubs, but not with a grown wolf beside them.
    pub(super) fn pack_watches(&self, b: usize) -> bool {
        let w = &self.animals;
        if self.pack_size == 0 || w.kind[b] != HUNTER || w.age[b] >= GROWN_AT {
            return false;
        }
        let mut there = false;
        self.wild_around((w.x[b], w.y[b]), WATCHES_CUBS, false, |c| {
            there |= w.kind[c] == HUNTER && w.food[c] > 0.0 && w.age[c] >= GROWN_AT && (w.x[c] - w.x[b]).hypot(w.y[c] - w.y[b]) <= WATCHES_CUBS;
        });
        there
    }

    /// A hungry wolf doesn't walk about at random: it goes where it smells something to eat, however far off.
    pub(super) fn follows_a_scent(&mut self, a: usize) {
        let w = &self.animals;
        if !self.is_in_a_pack(a) || w.food[a] > FOLLOWS_SCENT_AT || (self.tick + a as i32) % self.every(LOOKS_EVERY) != 0 {
            return;
        }
        let mut best: Option<(f64, usize)> = None;
        self.wild_around((w.x[a], w.y[a]), SMELLS_PREY, true, |b| {
            let far = (w.x[b] - w.x[a]).hypot(w.y[b] - w.y[a]);
            let prey = w.kind[b] == GRAZER || w.kind[b] == BOAR;
            if prey && w.food[b] > 0.0 && far < SMELLS_PREY && best.is_none_or(|p| (far, b) < p) && !self.is_guarded(b) {
                best = Some((far, b));
            }
        });
        if let Some((_, b)) = best {
            self.animals.heading[a] = direction(w.x[b] - w.x[a], w.y[b] - w.y[a]) as u8;
        }
    }

    /// The youngest of too many goes its way: on from where the older ones are.
    pub(super) fn leaves_its_pack(&mut self, a: usize) {
        let w = &self.animals;
        if !self.is_in_a_pack(a) || (self.tick + a as i32) % self.every(LOOKS_EVERY) != 0 {
            return;
        }
        let (mut older, mut from) = (0, (0.0, 0.0));
        self.packmates(a, |b| {
            if (w.age[b], w.uid[a]) > (w.age[a], w.uid[b]) {
                older += 1;
                from = (from.0 + w.x[a] - w.x[b], from.1 + w.y[a] - w.y[b]);
            }
        });
        if older >= self.pack_size && from != (0.0, 0.0) {
            self.animals.heading[a] = direction(from.0, from.1) as u8;
        }
    }
}
