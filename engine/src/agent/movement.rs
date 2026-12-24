//! Port of isosim/agent/movement.py.

use crate::settings::*;
use crate::simulation::World;
use crate::world::terrain::passable;

impl World {
    #[inline]
    fn try_move(&mut self, i: usize, nx: f64, ny: f64) -> i32 {
        let (w, h) = (self.set.w, self.set.h);
        if nx < 0.0 || ny < 0.0 || nx >= w as f64 || ny >= h as f64 {
            return -1;
        }
        let (x0, y0) = (self.tx[i], self.ty[i]);
        let (x1, y1) = (nx as i32, ny as i32);
        if !passable(w, h, &self.map.level, x0, y0, x1, y1) {
            return -1;
        }
        self.px[i] = nx;
        self.py[i] = ny;
        self.tx[i] = x1;
        self.ty[i] = y1;
        let level = &self.map.level;
        (level[y1 as usize * w + x1 as usize] as i32 - level[y0 as usize * w + x0 as usize] as i32).max(0)
    }

    pub fn walk(&mut self, i: usize, a: usize) -> f64 {
        let kind = self.map.ttype[self.tile(i)] as usize;
        let v = BASE_SPEED * SPEED[kind] * self.pace(i, kind);
        let nx = self.px[i] + DX[a] * v;
        let ny = self.py[i] + DY[a] * v;
        let mut up = self.try_move(i, nx, ny);
        if up < 0 && DX[a] != 0.0 && DY[a] != 0.0 {
            up = self.try_move(i, nx, self.py[i]);
            if up < 0 {
                up = self.try_move(i, self.px[i], ny);
            }
        }
        if up < 0 {
            self.blocked[i] = true;
            return 0.0;
        }
        MOVE_COST * EFFORT[kind] + CLIMB_COST * self.climbing(i) * up as f64
    }

    pub fn drift(&mut self, i: usize) {
        let here = self.tile(i);
        let (fx, fy) = (self.map.flowx[here], self.map.flowy[here]);
        if self.map.ttype[here] == WATER && (fx != 0.0 || fy != 0.0) {
            self.try_move(i, self.px[i] + fx * CURRENT, self.py[i] + fy * CURRENT);
        }
    }
}
