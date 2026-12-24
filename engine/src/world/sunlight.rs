//! Port of isosim/world/sunlight.py.

use crate::settings::*;
use crate::simulation::World;

const HORIZON_REACH: i32 = 12;
pub const MEAN_LIGHT: f64 = 0.4;

#[inline]
pub fn brightness(tick: i32) -> f64 {
    let u = (tick % DAY) as f64 / DAY as f64 / DAYLIGHT;
    if u < 1.0 { 4.0 * u * (1.0 - u) } else { 0.0 }
}

pub fn horizon(w: usize, h: usize, level: &[i8]) -> Vec<f64> {
    let mut out = vec![0.0; 2 * w * h];
    for side in 0..2 {
        let s = if side == 0 { 1 } else { -1 };
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let here = level[(y * w as i32 + x) as usize] as i32;
                let mut top = 0.0;
                for k in 1..=HORIZON_REACH {
                    let (nx, ny) = (x + s * k, y - s * k);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        break;
                    }
                    let slope = (level[(ny * w as i32 + nx) as usize] as i32 - here) as f64 / k as f64;
                    if slope > top {
                        top = slope;
                    }
                }
                out[side * w * h + (y * w as i32 + x) as usize] = top;
            }
        }
    }
    out
}

impl World {
    pub fn light(&self) -> f64 {
        let b = if self.set.has(SUN) { brightness(self.tick) } else { MEAN_LIGHT };
        if self.weather[0] > 0 { 0.45 * b } else { b }
    }

    #[inline]
    pub fn sunlit(&self, t: usize) -> bool {
        if !self.set.has(SUN) {
            return true;
        }
        let side = if (self.tick % DAY) as f64 / (DAY as f64) < 0.5 * DAYLIGHT { 0 } else { 1 };
        SUN_SLOPE * brightness(self.tick) > self.map.horizon[side * self.set.w * self.set.h + t]
    }
}
