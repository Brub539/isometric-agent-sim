//! Day and night, and the shade of hills.

use super::terrain::Grid;
use crate::constants::*;
use crate::simulation::World;

const HORIZON_REACH: i32 = 12;
/// Brightness averaged over a whole day.
pub const MEAN_LIGHT: f64 = 0.4;

/// From 0 at night to 1 at noon.
#[inline]
pub fn brightness(tick: i32) -> f64 {
    let u = (tick % DAY) as f64 / DAY as f64 / DAYLIGHT;
    if u < 1.0 {
        4.0 * u * (1.0 - u)
    } else {
        0.0
    }
}

/// How steeply the land rises towards the morning sun, for every tile, and then towards the evening
/// sun.
pub fn horizon(g: Grid, level: &[i8]) -> Vec<f64> {
    let rise = |side: i32, t: usize| {
        let (x, y) = g.place(t);
        let mut top = 0.0f64;
        for k in 1..=HORIZON_REACH {
            let Some(there) = g.tile(x + side * k, y - side * k) else { break };
            top = top.max((level[there] as i32 - level[t] as i32) as f64 / k as f64);
        }
        top
    };
    [1, -1]
        .into_iter()
        .flat_map(|side| (0..level.len()).map(move |t| (side, t)))
        .map(|(s, t)| rise(s, t))
        .collect()
}

impl World {
    pub fn light(&self) -> f64 {
        let b = if self.set.has(NIGHT) { brightness(self.tick) } else { MEAN_LIGHT };
        if self.weather[0] > 0 {
            0.45 * b
        } else {
            b
        }
    }

    #[inline]
    pub fn sunlit(&self, t: usize) -> bool {
        if !self.set.has(NIGHT) {
            return true;
        }
        let morning = ((self.tick % DAY) as f64) < 0.5 * DAYLIGHT * DAY as f64;
        let side = if morning { 0 } else { self.map.level.len() };
        SUN_SLOPE * brightness(self.tick) > self.map.horizon[side + t]
    }
}
