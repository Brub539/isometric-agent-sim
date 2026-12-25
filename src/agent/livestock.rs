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
        let away = |a: usize| {
            let (dx, dy) =
                (self.animals.x[a] - self.agents.x[i], self.animals.y[a] - self.agents.y[i]);
            dx * dx + dy * dy
        };
        let near = (0..self.animals.len())
            .filter(|&a| self.animals.food[a] > 0.0 && away(a) < REACH * REACH)
            .filter(|&a| self.gives_milk(a));
        near.min_by(|&a, &b| away(a).total_cmp(&away(b)))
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

    /// How many others stand within a few tiles of animal a, from 0 to 1.
    fn herd_around(&self, a: usize) -> f32 {
        let w = &self.animals;
        let beside = |&b: &usize| {
            let near = (w.x[b] - w.x[a]).abs().max((w.y[b] - w.y[a]).abs()) < 3.0;
            b != a && near && w.food[b] > 0.0 && w.kind[b] == GRAZER
        };
        ((0..w.len()).filter(beside).count() as f32 / HERD_OF).min(1.0)
    }

    /// Grass on tile t as a mind sees it, from 0 to 1.
    pub(super) fn shown_grass(&self, t: usize) -> f32 {
        if self.set.has(HERDS) {
            self.tiles.grass[t] as f32
        } else {
            0.0
        }
    }

    /// What can be seen of animal a from as near as that.
    pub(super) fn describe_animal(&self, a: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.set.has(HERDS) || self.animals.kind[a] != GRAZER {
            return;
        }
        place[P_CALM] = near * self.animals.calm[a] as f32;
        place[P_YOUNG] = near * (self.animals.age[a] < GROWN_AT) as u8 as f32;
        place[P_IN_MILK] = near * (self.animals.milk[a] > 0) as u8 as f32;
        place[P_HERD] = near * self.herd_around(a);
    }

    /// What the next blow of i would land on, and what grows underfoot.
    pub(super) fn feel_animals(&self, i: usize, me: &mut [f32; SELF], here: usize) {
        if !self.set.has(HERDS) {
            return;
        }
        me[S_SOIL] = self.tiles.rich[here] as f32;
        let Some(a) = self.wild_neighbour(i).filter(|&a| self.animals.kind[a] == GRAZER) else {
            return;
        };
        me[S_PREY] = 1.0;
        me[S_PREY_CALM] = self.animals.calm[a] as f32;
        me[S_PREY_YOUNG] = (self.animals.age[a] < GROWN_AT) as u8 as f32;
        me[S_PREY_MILK] = (self.animals.milk[a] > 0) as u8 as f32;
        me[S_PREY_FAT] = (self.animals.food[a] / ANIMAL_FULL) as f32;
        me[S_PREY_HERD] = self.herd_around(a);
    }
}
