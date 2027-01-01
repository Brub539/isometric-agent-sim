//! What a mind is told of walls, and of the ground near by when it has something to put down.

use super::places::{BUILD_AT, IRON_AT, STONES_AT};
use super::senses::Senses;
use super::views::{shown, NOTHING};
use crate::constants::*;
use crate::simulation::World;
use crate::world::mines::IRON;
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
        let (sx, sy) = SIDES[self.air.side];
        let along = (tx - x) * sx + (ty - y) * sy;
        let aside = (tx - x) * sy - (ty - y) * sx;
        if aside == 0 {
            along.signum() as f32
        } else {
            0.0
        }
    }

    /// Where the nearest wood, stones and iron are.
    pub(super) fn offer_materials(&self, i: usize, here: usize, out: &mut Senses) {
        if !self.set.has(WALLS) {
            return;
        }
        let at = |list: &[i32]| usize::try_from(list[here]).ok().filter(|&t| t != here);
        if let Some(t) = at(&self.map.wood).filter(|_| out.goals[BUILD_AT] < 0) {
            let near = self.offer(out, BUILD_AT, (i, here), t, true);
            out.places[BUILD_AT][P_WOOD] = near;
        }
        // Whoever has a sharp tool looks for stone to build with, and others for stones to make one.
        let sharp = self.agents.tool[i] >= PICK;
        let quarry = at(&self.map.quarry).filter(|_| sharp);
        if let Some(t) = quarry.or(at(&self.map.stones)).or(at(&self.map.quarry)) {
            self.offer(out, STONES_AT, (i, here), t, true);
        }
        if let Some(t) = at(&self.map.vein) {
            self.offer(out, IRON_AT, (i, here), t, true);
        }
    }

    /// Ore in the rock of a tile, how bare it is trodden, and barrels in the home there.
    pub(super) fn see_mine(&self, t: usize, near: f32, place: &mut [f32; PLACE]) {
        place[P_ORE] = near * (self.map.mines[t] == IRON) as u8 as f32;
        place[P_WORN] = near * self.tiles.worn[t] as f32;
        if let Some(h) = self.home_on(t) {
            place[P_BARRELS] = near * (self.homes.barrels[h] / BARRELS) as f32;
        }
    }

    /// One tile near by, in the same words as any place.
    pub(crate) fn see_near(&self, i: usize, here: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        let thing = self.things[t];
        place[P_NEAR] = near;
        if self.boating {
            place[P_TAIL] = self.tail_wind(here, t).clamp(-1.5, 1.5) as f32;
        }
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
        self.see_ground(i, here, t, near, place);
        self.see_bodies(t, near, place);
        self.see_grain(t, near, place);
    }
}
