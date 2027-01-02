//! People and the animals within their reach: which one the hands touch, milk, and what a mind is
//! told of them.

use crate::constants::*;
use crate::simulation::World;

/// Animals that stand together and count as a full herd.
const HERD_OF: f32 = 6.0;

impl World {
    /// The nearest animal in reach that would let i milk it.
    pub fn milch(&self, i: usize) -> Option<usize> {
        if !self.set.has(HERDS) || self.agents.gut[i] >= GUT * self.agents.mass[i] {
            return None;
        }
        // What others keep is theirs.
        self.nearest_animal(i, REACH, |a| self.gives_milk(a) && (self.animals.owner[a] < 0 || self.is_our_animal(i, a)))
    }

    /// Drinks from her. What feeds i comes out of what she lives on.
    pub fn milk(&mut self, i: usize) -> f64 {
        let Some(a) = self.milch(i) else { return 0.0 };
        let drawn = MILKING.min(self.animals.food[a] - MILK_FLOOR);
        self.animals.food[a] -= drawn;
        let g = &mut self.agents;
        g.broth[i] += drawn * MILK_FEEDS;
        g.gut[i] += drawn * MILK_BULK;
        g.water[i] = (g.water[i] + drawn * MILK_WATER).min(WATER_FULL);
        g.sweet[i] = 0.5;
        g.worked[i] = true;
        g.milked[i] += drawn * MILK_FEEDS;
        WORK_COST
    }

    /// How much dung i can carry: an armful, or a basket full where people bring it to their fields.
    pub fn dung_load(&self, i: usize) -> f64 {
        ARMFUL * self.agents.mass[i] * if self.dungs { BASKET } else { 1.0 }
    }

    /// Is there dung here that i has room for?
    pub fn finds_dung(&self, i: usize, t: usize) -> bool {
        let room = self.dung_load(i) - self.agents.dung[i];
        self.set.has(HERDS) && self.tiles.dung[t] > A_PAT && room > 0.0
    }

    pub fn gather_dung(&mut self, i: usize, t: usize) -> f64 {
        if !self.finds_dung(i, t) {
            return 0.0;
        }
        let room = self.dung_load(i) - self.agents.dung[i];
        let fork = if self.dungs { BASKET * FORKFUL } else { FORKFUL };
        let some = fork.min(self.tiles.dung[t]).min(room);
        self.tiles.dung[t] -= some;
        self.agents.dung[i] += some;
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Whoever works a garden digs in the dung that lies there and what it carries.
    pub(super) fn dig_in(&mut self, i: usize, t: usize) {
        let most = if self.dungs { RICH_SOIL } else { 1.0 };
        let mut room = FORKFUL.min(most - self.tiles.rich[t]).max(0.0);
        let brought = (room - self.tiles.dung[t]).clamp(0.0, self.agents.dung[i]);
        self.ledger[15] += brought;
        if let Some(v) = self.village_of(i) {
            self.villages.dunged[v] += brought as f32;
        }
        for heap in [&mut self.tiles.dung[t], &mut self.agents.dung[i]] {
            let some = room.min(*heap);
            *heap -= some;
            room -= some;
            self.tiles.rich[t] += some;
        }
    }

    /// How many others stand within a few tiles of animal a, from 0 to 1.
    fn herd_around(&self, a: usize) -> f32 {
        let w = &self.animals;
        let mut count = 0;
        self.game_near.each(w.x[a], w.y[a], 3.0, |b| {
            let near = (w.x[b] - w.x[a]).abs().max((w.y[b] - w.y[a]).abs()) < 3.0;
            count += (b != a && near && w.food[b] > 0.0 && w.kind[b] == w.kind[a]) as usize;
        });
        (count as f32 / HERD_OF).min(1.0)
    }

    /// Grass and dung on tile t as a mind sees them from as near as that.
    pub(super) fn describe_ground(&self, t: usize, near: f32, place: &mut [f32; PLACE]) {
        self.see_bodies(t, near, place);
        if self.set.has(HERDS) {
            place[P_GRASS] = near * self.tiles.grass[t] as f32;
            place[P_DUNG] = near * (self.tiles.dung[t] / ARMFUL).min(1.0) as f32;
        }
        if self.set.has(STOCKS) {
            place[P_TREES] = near * self.tiles.trees[t] as f32;
            place[P_BLAZE] = near * self.heat_around(t) as f32;
            place[P_TILLED] = near * self.tiles.tilled[t] as f32;
            place[P_SOIL] = near * self.tiles.rich[t] as f32;
        }
    }

    /// What can be seen of animal a from as near as that.
    pub(super) fn describe_animal(&self, a: usize, near: f32, place: &mut [f32; PLACE]) {
        if self.animals.sick[a] > 0 {
            place[P_SICK] = near;
        }
        match self.animals.kind[a] {
            BOAR => place[P_BOAR] = near,
            SNAKE => place[P_SNAKE] = near,
            _ => {}
        }
        if !self.set.has(HERDS) || !self.is_livestock(a) {
            return;
        }
        place[P_CALM] = near * self.animals.calm[a] as f32;
        place[P_YOUNG] = near * (self.animals.age[a] < GROWN_AT) as u8 as f32;
        place[P_IN_MILK] = near * (self.animals.milk[a] > 0) as u8 as f32;
        place[P_HERD] = near * self.herd_around(a);
        place[P_BLEEDS] = near * self.bleeds(a);
    }

    /// What the next blow of i would land on.
    pub(super) fn feel_animals(&self, i: usize, me: &mut [f32; SELF]) {
        if !self.set.has(HERDS) {
            return;
        }
        if self.circle.on && self.agents.home[i] >= 0 {
            me[S_HERD] = (self.herd_at_home(i).len() as f32 / HERD_OF).min(2.0);
            me[S_PEN] = self.pen_of(i).map_or(0.0, |p| self.pen_stands(p)) as f32;
        }
        me[S_DUNG] = (self.agents.dung[i] / ARMFUL) as f32;
        let Some(a) = self.wild_neighbour(i).filter(|&a| self.is_livestock(a)) else {
            return;
        };
        me[S_PREY] = 1.0;
        me[S_PREY_CALM] = self.animals.calm[a] as f32;
        me[S_PREY_YOUNG] = (self.animals.age[a] < GROWN_AT) as u8 as f32;
        me[S_PREY_MILK] = (self.animals.milk[a] > 0) as u8 as f32;
        me[S_PREY_FAT] = (self.animals.food[a] / ANIMAL_FULL) as f32;
        me[S_PREY_HERD] = self.herd_around(a);
        me[S_PREY_BLEEDS] = self.bleeds(a);
    }

    /// How far a grazer's wounds are from bringing it down: 0 for unhurt, 1 for about to fall.
    fn bleeds(&self, a: usize) -> f32 {
        let falls = TOUGH[self.animals.kind[a] as usize] * self.grown(a);
        (self.animals.hurt[a] / falls).min(1.0) as f32
    }
}
