//! TODO

use crate::settings::*;
use crate::simulation::World;
use crate::world::terrain::passable;

impl World {
    #[inline]
    pub fn ground_at(&self, t: usize) -> u8 {
        if self.map.kind[t] == FRESH && !self.tiles.wet[t] { SAND } else { self.map.kind[t] }
    }

    #[inline]
    fn try_move(&mut self, i: usize, nx: f64, ny: f64) -> bool {
        let (w, h) = (self.set.w, self.set.h);
        if nx < 0.0 || ny < 0.0 || nx >= w as f64 || ny >= h as f64 {
            return false;
        }
        if !passable(w, h, &self.map.level, self.agents.x[i] as i32, self.agents.y[i] as i32, nx as i32, ny as i32) {
            return false;
        }
        (self.agents.x[i], self.agents.y[i]) = (nx, ny);
        true
    }

    fn stride(&self, i: usize, kind: u8) -> f64 {
        let fit = (1.0 - 0.4 * self.agents.tired[i]) * (1.0 - 0.4 * self.agents.hurt[i]) * (1.0 - 0.2 * self.agents.held[i] / HANDS);
        BASE_SPEED * SPEED[kind as usize] * self.pace(i, kind) * (0.7 + 0.3 * self.agents.mass[i]) * fit
    }

    fn slope_factor(&self, i: usize, t: usize, a: usize) -> f64 {
        if !self.set.has(SLOPES) {
            return 1.0;
        }
        let (w, h) = (self.set.w, self.set.h);
        let (x, y) = ((t % w) as i32, (t / w) as i32);
        let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
        if !passable(w, h, &self.map.level, x, y, nx, ny) {
            return 1.0;
        }
        let d = self.map.level[ny as usize * w + nx as usize] - self.map.level[t];
        if d > 0 {
            1.0 + (UPHILL - 1.0) * self.climbing(i)
        } else if d < 0 {
            DOWNHILL
        } else {
            1.0
        }
    }

    pub fn walk(&mut self, i: usize, t: usize, a: usize) -> f64 {
        let kind = self.ground_at(t);
        let v = self.stride(i, kind);
        let hill = self.slope_factor(i, t, a);
        let (nx, ny) = (self.agents.x[i] + DX[a] * v, self.agents.y[i] + DY[a] * v);
        let mut far = v;
        if !self.try_move(i, nx, ny) {
            let slide = STEP_X[a] != 0 && STEP_Y[a] != 0;
            far = v * D;
            if !(slide && (self.try_move(i, nx, self.agents.y[i]) || self.try_move(i, self.agents.x[i], ny))) {
                self.agents.blocked[i] = true;
                return 0.0;
            }
        }
        self.agents.moved[i] = far;
        let more = self.agents.tired[i] + TIRING;
        self.agents.tired[i] = if more < 1.0 { more } else { 1.0 };
        WALK_COST * far * (self.agents.mass[i] + 0.2 * self.agents.held[i]) * EFFORT[kind as usize] * hill
    }

    pub fn drift(&mut self, i: usize, t: usize) {
        let (fx, fy) = (self.map.flowx[t], self.map.flowy[t]);
        if (fx != 0.0 || fy != 0.0) && self.tiles.wet[t] {
            self.try_move(i, self.agents.x[i] + fx * CURRENT, self.agents.y[i] + fy * CURRENT);
        }
    }
}
