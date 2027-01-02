//! Walking, climbing and swimming.

use crate::constants::*;
use crate::simulation::World;
use crate::world::passage::{Step, Who};

impl World {
    /// What is underfoot: a river that has run dry is sand, ice walks like snow, and a floor like rock.
    #[inline]
    pub fn ground_at(&self, t: usize) -> u8 {
        if self.map.floored(t) {
            ROCK
        } else if self.is_bare(t) {
            SAND
        } else if self.is_flooded(t) {
            FRESH
        } else if self.map.kind[t] == FRESH && !self.tiles.wet[t] {
            if self.tiles.ice[t] {
                SNOW
            } else {
                SAND
            }
        } else {
            self.map.kind[t]
        }
    }

    fn try_move(&mut self, i: usize, nx: f64, ny: f64) -> bool {
        let there = self.map.grid.tile(nx.floor() as i32, ny.floor() as i32);
        let free = there.is_some_and(|there| self.passes(self.ground(i), there, Who::Person(i)));
        if free {
            self.through_door(i, self.ground(i), there.unwrap());
            (self.agents.x[i], self.agents.y[i]) = (nx, ny);
        }
        free
    }

    /// Somebody at the edge of a tile who steps across its corner may come out on the tile beside the one they want. If it
    /// is too tall a step from there, they would turn back and come out there again, for ever. So they keep to their own
    /// tile and move along its edge first.
    fn comes_out_wrong(&self, i: usize, t: usize, a: usize, (nx, ny): (f64, f64)) -> bool {
        let here = self.ground(i);
        if !self.map.steep || STEP_X[a] == 0 || STEP_Y[a] == 0 || here != t {
            return false;
        }
        let ((x, y), grid) = (self.map.grid.place(t), self.map.grid);
        let Some(there) = grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { return false };
        let Some(on) = grid.tile(nx.floor() as i32, ny.floor() as i32) else { return false };
        // Most ground is level.
        let level = |n: usize| (self.map.lies(n) - self.map.lies(there)).abs() <= MAX_STEP;
        on != t && on != there && !level(on) && level(t) | matches!(self.step_into(t, there, Who::Person(i)), Step::Climb(_))
    }

    pub fn stride(&self, i: usize, kind: u8) -> f64 {
        let dung = 0.2 * self.agents.dung[i] / ARMFUL;
        let load = 1.0
            - 0.2 * self.agents.held[i] / HANDS / if self.keeps_grain { self.lightness(i) } else { 1.0 } / self.basket(i)
            - self.burden(i, LOAD_SLOWS)
            - dung
            + if matches!(self.agents.goal[i], BURY | BURY_IN_BEAST | CARRY_OFF) { HURRIES } else { 0.0 }
            - HAY_SLOWS * self.agents.hay[i] / HAY_LOAD
            - PAIL_SLOWS * self.agents.pail[i]
            - PACK_SLOWS * self.pack_laden(i)
            - CASK_SLOWS * self.agents.cask[i] as u8 as f64;
        let path = 1.0 + PATHS_HELP * self.tiles.worn[self.ground(i)];
        let fit = (1.0 - 0.4 * self.weary(i)) * (1.0 - 0.4 * self.agents.hurt[i]) * load;
        let legs = 0.7 + 0.3 * self.agents.mass[i];
        let v = BASE_SPEED * path * SPEED[kind as usize] * self.pace(i, kind) * legs * fit * self.unburdened(i) * self.vigour(i) * self.led_pace(i) * self.cart_pace(i);
        (self.brisk(i) * v).min(LONGEST_STRIDE)
    }

    /// How many times BASE_SPEED i walks at what it is at. Whoever hunts, fights, flees or leads an animal goes at the pace that
    /// animals are measured against, and nobody swims any faster, though they wade.
    fn brisk(&self, i: usize) -> f64 {
        let a = &self.agents;
        let beside_animals = matches!(a.goal[i], CHASE | ATTACK | RAID | DRIVE | BRING_ANIMAL | EXPLORE) || a.leads[i] >= 0 || self.has_on_rope(i);
        if beside_animals || self.is_deep(self.ground(i)) {
            1.0
        } else {
            self.walks_at
        }
    }

    /// What the slope ahead does to the cost of a step.
    fn slope(&self, i: usize, t: usize, a: usize) -> f64 {
        let (x, y) = self.map.grid.place(t);
        let Some(ahead) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { return 1.0 };
        crate::world::paths::slope(self.map.lies(ahead) - self.map.lies(t), 1.0 + (UPHILL - 1.0) * self.climbing(i))
    }

    /// Walks one step in direction a, or slides along what is in the way. Returns the energy it
    /// took.
    pub fn walk(&mut self, i: usize, t: usize, a: usize) -> f64 {
        let kind = self.ground_at(t);
        let v = self.stride(i, kind);
        let hill = self.slope(i, t, a);
        self.agents.facing[i] = a as u8;
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let (nx, ny) = (x + DX[a] * v, y + DY[a] * v);
        let mut far = v;
        if let Some(cost) = self.climb(i, t, a, (nx, ny)) {
            return cost;
        }
        let cuts = self.comes_out_wrong(i, t, a, (nx, ny));
        if cuts || !self.try_move(i, nx, ny) {
            let slides = STEP_X[a] != 0 && STEP_Y[a] != 0;
            far = v * D;
            let stays = |x: f64, y: f64| !cuts || self.map.grid.tile(x.floor() as i32, y.floor() as i32) == Some(t);
            let (along, down) = (slides && stays(nx, y), slides && stays(x, ny));
            if !(along && self.try_move(i, nx, y) || down && self.try_move(i, x, ny)) {
                self.agents.blocked[i] = true;
                return 0.0;
            }
        }
        self.agents.moved[i] = far;
        self.plow_behind(i, far);
        if self.ground(i) != t {
            self.tread(i, self.ground(i));
        }
        self.agents.worked[i] = true;
        self.agents.tired[i] = (self.agents.tired[i] + TIRING).min(1.0);
        let load = self.agents.mass[i]
            + 0.2 * self.agents.held[i] / self.basket(i)
            + self.burden(i, LOAD_WEIGHT)
            + self.bier(i, BIER_WEIGHS)
            + PAIL_WEIGHT * self.agents.pail[i]
            + self.cart_weighs(i)
            + PACK_WEIGHT * self.pack_laden(i);
        WALK_COST * far * load * EFFORT[kind as usize] * hill
    }

    /// A river or a current of the sea takes swimmers along.
    pub fn float(&mut self, i: usize, t: usize) {
        let (dx, dy) = self.map.carries(t);
        if (dx != 0.0 || dy != 0.0) && self.swims(t) {
            self.try_move(i, self.agents.x[i] + dx, self.agents.y[i] + dy);
        }
    }
}
