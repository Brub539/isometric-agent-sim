//! What a volcano does. It sleeps for years, smokes for half a day, and then breaks out: stones fly, lava runs down its
//! sides and takes all that stands in its way, and ash falls far around and smothers the leaves. What the ash leaves is
//! the best soil there is, and in the end the lava crumbles to soil as well. So people who live near one live well,
//! for as long as it sleeps.

use super::layout::{Draft, Made};
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

#[derive(Clone, Debug)]
pub struct Volcano {
    pub at: (f64, f64),
    /// Tiles from its middle to its foot.
    pub reach: f64,
    /// The tick in which it breaks out next.
    pub wakes: i32,
    /// The same for whoever watches: x, y, reach and the tick.
    pub told: [f64; 4],
    /// The ends of its streams of lava, and how many tiles each may still run.
    streams: Vec<(usize, usize)>,
    /// What its lava has covered: the tile, and the tick in which it came.
    covered: Vec<(u32, i32)>,
}

impl World {
    pub(crate) fn begin_volcano(&mut self) {
        let Some(&Made { at, reach, .. }) = self.map.first.made.iter().find(|m| m.wonder == VOLCANO) else { return };
        let wakes = WAKES_FIRST.0 + self.rng.below(WAKES_FIRST.1 as usize) as i32;
        // It has broken out before, and where the ash fell then things still grow better.
        self.ash = vec![0.0; self.map.kind.len()];
        Draft::around(self.map.grid, at, 2.2 * reach, |t, far| self.ash[t] = 0.6 * (1.0 - far / (2.2 * reach)));
        self.volcano = Some(Volcano { at, reach, wakes, told: [at.0, at.1, reach, wakes as f64], streams: vec![], covered: vec![] });
    }

    /// Ticks since it broke out, or, below 0, until it will, if that is so near that it smokes.
    pub fn erupts(&self) -> Option<i32> {
        let since = self.tick - self.volcano.as_ref()?.wakes;
        (-SMOKES..ERUPTS).contains(&since).then_some(since)
    }

    /// Whatever the volcano does in this tick.
    pub(crate) fn rumble(&mut self) {
        let Some(mut v) = self.volcano.take() else { return };
        let since = self.tick - v.wakes;
        if since == 0 {
            self.break_out(&mut v);
        }
        if (0..ERUPTS).contains(&since) {
            self.throw_stones(&v);
            if since % LAVA_EVERY == 0 {
                self.run_on(&mut v);
            }
            if since % 20 == 0 {
                self.rain_ash(&v, 20.0 / ERUPTS as f64);
            }
        }
        if since == ERUPTS {
            v.streams.clear();
            v.wakes = self.tick + WAKES_AGAIN.0 + self.rng.below(WAKES_AGAIN.1 as usize) as i32;
            v.told[3] = v.wakes as f64;
        }
        if !self.map.molten.is_empty() {
            self.burn_on_lava();
        }
        if self.tick % SOIL_EVERY == 0 && !v.covered.is_empty() {
            self.cool(&mut v);
        }
        if self.tick % DAY == 0 {
            let fades = 1.0 - (1.0 - ASH_KEEPS) * DAY as f64 / YEAR as f64;
            self.ash.iter_mut().for_each(|ash| *ash *= fades);
        }
        self.volcano = Some(v);
    }

    /// Two or three streams set out from the rim of the crater, each its own way.
    fn break_out(&mut self, v: &mut Volcano) {
        let some = 2 + self.rng.below(2);
        let first = self.rng.below(8);
        for k in 0..some {
            let a = 1 + (first + k * 8 / some + self.rng.below(2)) % 8;
            let (x, y) = (v.at.0 + 2.0 * DX[a], v.at.1 + 2.0 * DY[a]);
            if let Some(t) = self.map.grid.tile(x as i32, y as i32) {
                v.streams.push((t, LAVA_RUNS.0 + self.rng.below(LAVA_RUNS.1)));
            }
        }
        let mut crater = vec![];
        Draft::around(self.map.grid, v.at, 2.0, |t, _| crater.push(t));
        crater.into_iter().for_each(|t| self.cover_in_lava(v, t));
        let middle = self.map.grid.tile(v.at.0 as i32, v.at.1 as i32).unwrap();
        self.note(Kind::Erupted, -1, v.reach as i32, middle);
    }

    /// Each stream gets one tile further, the lowest beside its end. In water it ends.
    fn run_on(&mut self, v: &mut Volcano) {
        for k in 0..v.streams.len() {
            let (t, left) = v.streams[k];
            if left == 0 {
                continue;
            }
            let mut next: Option<(i32, usize)> = None;
            let mut beside = vec![];
            self.map.grid.sides(t, |n| {
                let lies = self.map.lies(n);
                if !self.map.glows(n) && lies <= self.map.lies(t) {
                    beside.push(n);
                    if next.is_none_or(|(low, _)| lies < low) {
                        next = Some((lies, n));
                    }
                }
            });
            self.cover_in_lava(v, t);
            let Some((_, n)) = next else {
                v.streams[k].1 = 0;
                continue;
            };
            // Broader where the ground is level.
            for b in beside {
                if b != n && self.map.kind[b] > FRESH && self.rng.unit() < 0.3 {
                    self.cover_in_lava(v, b);
                }
            }
            v.streams[k] = if self.map.kind[n] <= FRESH || self.tiles.wet[n] { (t, 0) } else { (n, left - 1) };
            if v.streams[k].1 > 0 {
                self.cover_in_lava(v, n);
            }
        }
    }

    fn cover_in_lava(&mut self, v: &mut Volcano, t: usize) {
        if self.map.kind[t] <= FRESH {
            return;
        }
        let Err(k) = self.map.molten.binary_search(&(t as u32)) else { return };
        self.map.molten.insert(k, t as u32);
        self.bury_under(t);
        self.map.woodland[t] = false;
        if let Err(k) = self.map.bare.binary_search(&(t as u32)) {
            self.map.bare.insert(k, t as u32);
        }
        v.covered.retain(|c| c.0 as usize != t);
        v.covered.push((t as u32, self.tick));
        self.map.kind[t] = ROCK;
        self.tiles.rich[t] = 0.0;
        self.soften_ways(t);
        self.mark(t);
        let mut beside = vec![];
        self.map.grid.sides(t, |n| beside.push(n));
        beside.into_iter().for_each(|n| self.set_ablaze(n));
    }

    /// Lava that has glowed for long enough is rock, and rock that has lain for long enough is soil.
    fn cool(&mut self, v: &mut Volcano) {
        let now = self.tick;
        let cold: Vec<usize> = (v.covered.iter())
            .filter(|&&(t, came)| now - came > LAVA_GLOWS && self.map.glows(t as usize))
            .map(|c| c.0 as usize)
            .collect();
        for &t in &cold {
            let k = self.map.molten.binary_search(&(t as u32)).unwrap();
            self.map.molten.remove(k);
            self.soften_ways(t);
        }
        // Each tile in its own time, and the crater never.
        let crumbles = |t: u32| CRUMBLES.0 + (t as i32).wrapping_mul(7919).rem_euclid(CRUMBLES.1);
        let (map, ash, tiles) = (&mut self.map, &mut self.ash, &mut self.tiles);
        v.covered.retain(|&(t, came)| {
            let (x, y) = map.grid.centre(t as usize);
            if now - came < crumbles(t) || (x - v.at.0).hypot(y - v.at.1) < 3.0 {
                return true;
            }
            if let Ok(k) = map.bare.binary_search(&t) {
                map.bare.remove(k);
            }
            (ash[t as usize], tiles.rich[t as usize]) = (1.0, 1.0);
            false
        });
    }

    /// Whoever is caught on it burns, and gets off it if they can.
    fn burn_on_lava(&mut self) {
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && self.map.glows(self.ground(i)) {
                self.agents.hurt[i] += LAVA_BURNS;
                self.agents.asleep[i] = 0;
                if self.agents.hurt[i] >= 1.0 {
                    self.die(i, BURNT);
                }
            }
        }
    }

    fn throw_stones(&mut self, v: &Volcano) {
        if self.rng.unit() >= SPEWS {
            return;
        }
        let far = THROWN * v.reach;
        let (x, y) = (v.at.0 + far * (2.0 * self.rng.unit() - 1.0), v.at.1 + far * (2.0 * self.rng.unit() - 1.0));
        let Some(t) = self.map.grid.tile(x as i32, y as i32).filter(|&t| self.map.kind[t] > FRESH) else { return };
        self.strike_on(&[t], STONE_HITS, CRUSHED);
        if let Some(h) = self.home_on(t) {
            self.homes.strength[h] = (self.homes.strength[h] - 0.5).max(1e-9);
        }
        self.set_ablaze(t);
    }

    /// Ash falls, most of it near by and where the wind blows. It lies on the leaves, and then it feeds the roots.
    fn rain_ash(&mut self, v: &Volcano, share: f64) {
        let (sx, sy) = super::terrain::SIDES[self.map.wind];
        let reach = ASH_FALLS * v.reach;
        let middle = (v.at.0 + 0.3 * reach * sx as f64, v.at.1 + 0.3 * reach * sy as f64);
        let mut falls = vec![];
        Draft::around(self.map.grid, middle, reach, |t, far| falls.push((t, 1.3 * (1.0 - far / reach))));
        for (t, thick) in falls {
            if self.map.kind[t] <= FRESH {
                continue;
            }
            let some = share * thick.min(1.0);
            self.ash[t] = (self.ash[t] + some).min(1.0);
            self.tiles.grass[t] *= 1.0 - ASH_SMOTHERS * some;
            if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
                self.plants.biomass[f] *= 1.0 - ASH_SMOTHERS * some;
                self.mark(t);
            }
        }
    }
}
