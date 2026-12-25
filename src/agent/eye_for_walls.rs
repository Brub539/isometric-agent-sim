//! What a mind is told of walls, and of the ground near by when it has something to put down.

use super::places::{BUILD_AT, STONES_AT};
use super::senses::{Near, Senses};
use super::views::{shown, NOTHING};
use crate::constants::*;
use crate::simulation::World;
use crate::world::terrain::SIDES;

/// Height that is told as 1, in levels, and warmth, C.
const TOP: f64 = 2.0;
const SNUG: f64 = LEE + 3.0 * LEE_ASIDE;

impl World {
    /// What people raised on tile `there` and around it, as seen from tile `here`.
    pub(super) fn see_walls(&self, here: usize, there: usize, near: f32, place: &mut [f32; PLACE]) {
        if self.works.tile.is_empty() {
            return;
        }
        if let Some(k) = self.work_on(there) {
            let (wood, stone) = (self.works.wood[k], self.works.stone[k]);
            place[P_RISE] = near * (self.rise(there) / TOP).min(1.0) as f32;
            place[P_MASONRY] = near * (stone / (wood + stone)) as f32;
            place[P_GATE] = near * self.works.door[k] as f32;
        }
        let shut = self.closed_sides(there);
        place[P_SIDES] = near * shut.iter().filter(|&&s| s).count() as f32 / 4.0;
        place[P_BETWEEN] = near * (shut[0] && shut[2] || shut[1] && shut[3]) as u8 as f32;
        place[P_YARD] = near * self.yard(there) as f32;
        place[P_LEE] = near * (self.lee(there) / SNUG) as f32;
        place[P_WIND] = near * self.downwind(there, here);
    }

    /// 1 if the wind blows from one tile straight to the other, -1 if it blows the other way.
    fn downwind(&self, from: usize, to: usize) -> f32 {
        let ((x, y), (tx, ty)) = (self.map.grid.place(from), self.map.grid.place(to));
        let (sx, sy) = SIDES[self.map.wind];
        let along = (tx - x) * sx + (ty - y) * sy;
        let aside = (tx - x) * sy - (ty - y) * sx;
        if aside == 0 {
            along.signum() as f32
        } else {
            0.0
        }
    }

    /// Where the nearest wood and the nearest stones are, for whoever has free hands.
    pub(super) fn offer_materials(&self, i: usize, here: usize, out: &mut Senses) {
        if !self.set.has(WALLS) || self.agents.load[i] > 0.0 || self.agents.held[i] > 0.0 {
            return;
        }
        let at = |list: &[i32]| usize::try_from(list[here]).ok().filter(|&t| t != here);
        if let Some(t) = at(&self.map.wood).filter(|_| out.goals[BUILD_AT] < 0) {
            let near = self.offer(out, BUILD_AT, (i, here), t, true);
            out.places[BUILD_AT][P_WOOD] = near;
        }
        if let Some(t) = at(&self.map.stones) {
            self.offer(out, STONES_AT, (i, here), t, true);
        }
    }

    /// The ground near by. With a load in hand every tile up to two steps away is on offer, and
    /// without one only the walls within reach, which could be taken down.
    pub(super) fn look_near(&self, i: usize, here: usize, out: &mut Senses) {
        let laden = self.agents.load[i] >= 1.0;
        if !laden && !self.beside_wall(here) {
            return;
        }
        let reach = if laden { 2 } else { 1 };
        let (x, y) = self.map.grid.place(here);
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let Some(t) = self.map.grid.tile(x + dx, y + dy) else { continue };
                let steps = dx.abs().max(dy.abs());
                // Whether there is a way is found out by going: working it out for every tile is dear.
                if steps > 1 && !self.clear_view(here, t) {
                    continue;
                }
                let can = std::array::from_fn(|j| self.job_fits(i, LAY + j as u8, t));
                if can == [false; JOBS] || steps < 2 && !self.at_hand(here, t) {
                    continue;
                }
                let mut place = [0.0; PLACE];
                self.see_near(i, here, t, 6.0 / (6.0 + steps as f32), &mut place);
                out.near.push(Near { tile: t as u32, place, can });
            }
        }
    }

    /// One tile near by, in the same words as any place.
    fn see_near(&self, i: usize, here: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        let thing = self.things[t];
        place[P_NEAR] = near;
        place[P_UNDERFOOT] = (t == here) as u8 as f32;
        for (look, amount) in [(thing.plant, thing.leaves), (thing.pile, thing.heap)] {
            if look != NOTHING {
                place[P_PLANT + look as usize] = near * shown(amount);
            }
        }
        place[P_WATER] = near * thing.water;
        place[P_FIRE] = near * thing.fire as u8 as f32;
        place[P_HOME] = near * thing.home;
        place[P_MINE] = near * (self.agents.home[i] == t as i32) as u8 as f32;
        place[P_SLOW] = (1.0 - SPEED[self.ground_at(t) as usize] / 1.05) as f32;
        place[P_COVER] = self.in_cover(t) as u8 as f32;
        self.see_walls(here, t, near, place);
    }
}
