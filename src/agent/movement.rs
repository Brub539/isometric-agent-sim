//! Walking, climbing and swimming.

use crate::constants::*;
use crate::simulation::World;
use crate::world::passage::Who;

impl World {
    /// What is underfoot: a river that has run dry is sand, ice walks like snow, and a floor like rock.
    #[inline]
    pub fn ground_at(&self, t: usize) -> u8 {
        if self.map.floored(t) {
            ROCK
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

    pub fn stride(&self, i: usize, kind: u8) -> f64 {
        let dung = 0.2 * self.agents.dung[i] / ARMFUL;
        let load = 1.0
            - 0.2 * self.agents.held[i] / HANDS
            - self.burden(i, LOAD_SLOWS)
            - dung
            - PAIL_SLOWS * self.agents.pail[i];
        let path = 1.0 + PATHS_HELP * self.tiles.worn[self.ground(i)];
        let fit = (1.0 - 0.4 * self.weary(i)) * (1.0 - 0.4 * self.agents.hurt[i]) * load;
        let legs = 0.7 + 0.3 * self.agents.mass[i];
        BASE_SPEED * path * SPEED[kind as usize] * self.pace(i, kind) * legs * fit * self.unburdened(i) * self.vigour(i)
    }

    /// What the slope ahead does to the cost of a step.
    fn slope(&self, i: usize, t: usize, a: usize) -> f64 {
        let (x, y) = self.map.grid.place(t);
        let Some(ahead) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { return 1.0 };
        match self.map.level[ahead] as i32 - self.map.level[t] as i32 {
            1 => 1.0 + (UPHILL - 1.0) * self.climbing(i),
            -1 => DOWNHILL,
            _ => 1.0,
        }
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
        if !self.try_move(i, nx, ny) {
            let slides = STEP_X[a] != 0 && STEP_Y[a] != 0;
            far = v * D;
            if !(slides && (self.try_move(i, nx, y) || self.try_move(i, x, ny))) {
                self.agents.blocked[i] = true;
                return 0.0;
            }
        }
        self.agents.moved[i] = far;
        if self.ground(i) != t {
            self.tread(i, self.ground(i));
        }
        self.agents.worked[i] = true;
        self.agents.tired[i] = (self.agents.tired[i] + TIRING).min(1.0);
        let load = self.agents.mass[i]
            + 0.2 * self.agents.held[i]
            + self.burden(i, LOAD_WEIGHT)
            + PAIL_WEIGHT * self.agents.pail[i];
        WALK_COST * far * load * EFFORT[kind as usize] * hill
    }

    /// A river takes swimmers along.
    pub fn float(&mut self, i: usize, t: usize) {
        let (fx, fy) = (self.map.flowx[t], self.map.flowy[t]);
        if (fx != 0.0 || fy != 0.0) && self.tiles.wet[t] && !self.map.floored(t) {
            self.try_move(i, self.agents.x[i] + fx * CURRENT, self.agents.y[i] + fy * CURRENT);
        }
    }
}
