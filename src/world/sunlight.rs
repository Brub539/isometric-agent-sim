//! Day and night, and the shade of hills.

use std::sync::LazyLock;

use super::pits::knob;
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

/// Only for tests: 1 when the warmth of the day lags behind the light; C that the sun gives to
/// whoever stands in it; C that hard work gives; how much faster heat tires; and 1 when grazers live
/// by the hours.
pub static HOURS: LazyLock<bool> = LazyLock::new(|| knob("HOURS", 0.0) > 0.0);
pub static SUN: LazyLock<f64> = LazyLock::new(|| knob("SUN", 0.0));
pub static WORKS: LazyLock<f64> = LazyLock::new(|| knob("WORKS", 0.0));
pub static SAPS: LazyLock<f64> = LazyLock::new(|| knob("SAPS", 0.0));
/// And how much each C too hot slows hands and legs.
pub static SLOWS: LazyLock<f64> = LazyLock::new(|| knob("SLOWS", 0.0));
pub static LIEUP: LazyLock<bool> = LazyLock::new(|| knob("LIEUP", 0.0) > 0.0);

/// How warm the hour is, from 0 to 1. The air warms from dawn until the middle of the afternoon,
/// since the ground has to warm first, and cools through the night, coldest just before the next
/// dawn [real: a sine by day and a decay by night, Parton & Logan 1981].
pub fn hour_warmth(tick: i32) -> f64 {
    const LATE: f64 = 0.125;
    let d = (tick % DAY) as f64 / DAY as f64;
    let by_day = |d: f64| (std::f64::consts::PI * d / (DAYLIGHT + 2.0 * LATE)).sin();
    if d < DAYLIGHT {
        by_day(d)
    } else {
        by_day(DAYLIGHT) * (-2.2 * (d - DAYLIGHT) / (1.0 - DAYLIGHT)).exp()
    }
}

impl World {
    /// Whether the sun climbs, 1 at dawn and 0 at noon, or sinks, down to -1 at dusk.
    pub fn sun_side(&self) -> f64 {
        let u = (self.tick % DAY) as f64 / DAY as f64 / DAYLIGHT;
        if *HOURS && u < 1.0 {
            1.0 - 2.0 * u
        } else {
            0.0
        }
    }

    /// C that the sun adds on tile t: nothing in the shade of trees, of a roof or of a hill, or
    /// under clouds [real: full sun feels up to 8 C warmer than shade].
    pub fn sunshine(&self, t: usize) -> f64 {
        let shaded = self.map.kind[t] == FOREST || self.roof(t) > 0.0 || self.weather[0] > 0;
        if *SUN == 0.0 || shaded || !self.sunlit(t) {
            0.0
        } else {
            *SUN * brightness(self.tick)
        }
    }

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
