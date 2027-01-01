//! Earthquakes. The earth breaks along the same line again and again. Walls of stone crack and come down, those of wood
//! sway and stand. Loose slopes slide, and where the ground beside the line is lifted, rivers have to find a new way.

use super::terrain::Land;
use super::Kind;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

impl Land {
    /// Lays the line along which the earth breaks across the land, nearly straight.
    pub(super) fn lay_fault(&mut self, rng: &mut Rng) {
        let (grid, n) = (self.grid, self.land.len());
        let mut best: Option<(usize, Vec<(f64, f64)>)> = None;
        for _ in 0..24 {
            let at = grid.centre(self.land[rng.below(n)] as usize);
            let (mut dx, mut dy) = (rng.unit() - 0.5, rng.unit() - 0.5);
            let long = (dx * dx + dy * dy).sqrt().max(1e-3);
            (dx, dy) = (dx / long, dy / long);
            let mut line = vec![];
            for way in [-1.0, 1.0] {
                let (mut x, mut y, mut bend) = (at.0, at.1, 0.0);
                let mut half = vec![];
                for _ in 0..70 {
                    bend = (bend + 0.1 * (rng.unit() - 0.5)).clamp(-0.35, 0.35);
                    (x, y) = (x + way * (dx - bend * dy), y + way * (dy + bend * dx));
                    if grid.tile(x as i32, y as i32).is_none() {
                        break;
                    }
                    half.push((x, y));
                }
                if way < 0.0 {
                    half.reverse();
                    half.push(at);
                }
                line.extend(half);
            }
            // The one that runs over the most land, and over a river if there is any.
            let over = |f: &dyn Fn(usize) -> bool| {
                line.iter().filter(|p| grid.tile(p.0 as i32, p.1 as i32).is_some_and(f)).count()
            };
            let runs = over(&|t| self.kind[t] == FRESH && (self.flowx[t] != 0.0 || self.flowy[t] != 0.0));
            let worth = over(&|t| self.kind[t] > FRESH) + 12 * runs.min(4);
            if best.as_ref().is_none_or(|(most, _)| worth > *most) {
                best = Some((worth, line));
            }
        }
        self.fault = best.map_or(vec![], |b| b.1);
    }
}

impl World {
    pub(crate) fn begin_quakes(&mut self) {
        if !self.map.fault.is_empty() {
            self.quakes_at = QUAKE_FIRST.0 + self.rng.below(QUAKE_FIRST.1 as usize) as i32;
        }
    }

    /// The earth may shake in this tick.
    pub(crate) fn quake(&mut self) {
        if self.map.fault.is_empty() || self.tick != self.quakes_at {
            return;
        }
        let strength = if self.aftershock { 0.35 } else { 0.6 + 0.4 * self.rng.unit() };
        let on = |good: &dyn Fn(usize) -> bool| -> Vec<usize> {
            let tile = |k: usize| self.map.grid.tile(self.map.fault[k].0 as i32, self.map.fault[k].1 as i32);
            (0..self.map.fault.len()).filter(|&k| tile(k).is_some_and(good)).collect()
        };
        let inland = |t: usize| {
            let (x, y) = self.map.grid.place(t);
            [(4, 0), (-4, 0), (0, 4), (0, -4), (0, 0)].iter().all(|&(dx, dy)| self.map.grid.tile(x + dx, y + dy).is_some_and(|n| self.map.kind[n] > SEA))
        };
        let mut land = on(&inland);
        // Water finds its way where the rock is broken, so more often than not there is some above the middle.
        let runs = on(&|t| self.map.kind[t] == FRESH && (self.map.flowx[t] != 0.0 || self.map.flowy[t] != 0.0) && inland(t));
        if !runs.is_empty() && self.rng.unit() < BY_RIVERS {
            land = runs;
        }
        if land.is_empty() {
            return;
        }
        let k = land[self.rng.below(land.len())];
        let at = self.map.fault[k];
        self.shakes = [self.tick as f64, at.0, at.1, strength];
        let cracked = self.shake(at, strength);
        if !self.aftershock {
            self.break_open(k, strength);
        }
        self.note(Kind::Shook, (100.0 * strength) as i32, cracked, self.map.grid.tile(at.0 as i32, at.1 as i32).unwrap());
        self.aftershock = !self.aftershock;
        let (least, more) = if self.aftershock { AFTERSHOCK } else { QUAKE_AGAIN };
        self.quakes_at = self.tick + least + self.rng.below(more as usize) as i32;
    }

    /// How much of a quake arrives on tile t, from 0 to 1.
    fn arrives(&self, (x, y): (f64, f64), strength: f64, t: usize) -> f64 {
        let (u, v) = self.map.grid.centre(t);
        strength * (1.0 - (u - x).hypot(v - y) / (FELT.0 + FELT.1 * strength)).max(0.0)
    }

    /// Shakes whatever stands around. Returns how many walls of stone it cracked.
    fn shake(&mut self, at: (f64, f64), strength: f64) -> i32 {
        let mut cracked = 0;
        for k in 0..self.works.len() {
            let (wood, stone) = (self.works.wood[k], self.works.stone[k]);
            let much = self.arrives(at, strength, self.works.tile[k] as usize);
            if wood + stone <= 0.0 || much <= 0.0 {
                continue;
            }
            let falls = CRACKS * much * (0.4 + 0.6 * self.rng.unit()) * stone;
            cracked += (falls > 0.15) as i32;
            self.wear_work(k, SWAYS * much * wood, falls, -1);
        }
        for h in 0..self.homes.len() {
            let (strength_of, t) = (self.homes.strength[h], self.homes.tile[h] as usize);
            let much = self.arrives(at, strength, t);
            if strength_of <= 0.0 || much <= 0.0 {
                continue;
            }
            let stone = self.homes.rock[h] / HOUSE_LOADS;
            let falls = much * (0.4 + 0.6 * self.rng.unit()) * strength_of * (SWAYS + (CRACKS - SWAYS) * stone.min(1.0));
            cracked += (stone > 0.0 && falls > 0.15) as i32;
            self.homes.strength[h] = (strength_of - falls).max(1e-9);
            if stone > 0.0 && falls > 0.5 {
                // Stones come down on whoever is at home.
                let inside: Vec<usize> = self.tiles_of(self.plot_of(h)).collect();
                self.strike_on(&inside, 0.45 * falls * stone, CRUSHED);
            }
        }
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && self.arrives(at, strength, self.ground(i)) > 0.15 {
                self.agents.asleep[i] = 0;
            }
        }
        if !self.slopes.is_empty() {
            let (grid, far) = (self.map.grid, FELT.0 + FELT.1 * strength);
            self.loosen(0.6, |t| {
                let (u, v) = grid.centre(t);
                strength * (1.0 - (u - at.0).hypot(v - at.1) / far).max(0.0)
            });
        }
        cracked
    }

    /// On one side of the line a strip of land is lifted by a level. Homes stay as level as they are.
    fn break_open(&mut self, k: usize, strength: f64) {
        let fault = &self.map.fault;
        let half = (SCARP * strength) as usize;
        let side = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let (grid, mut moves) = (self.map.grid, vec![]);
        for j in k.saturating_sub(half)..(k + half).min(fault.len() - 1) {
            let ((x, y), (u, v)) = (fault[j], fault[j + 1]);
            // Less wide towards its ends.
            let wide = SCARP_WIDE * (1.0 - (j as f64 - k as f64).abs() / (half as f64 + 1.0)).sqrt();
            let mut far = 0.0;
            while far < wide {
                if let Some(t) = grid.tile((x - side * far * (v - y)) as i32, (y + side * far * (u - x)) as i32) {
                    moves.push(t);
                }
                far += 0.5;
            }
        }
        moves.sort_unstable();
        moves.dedup();
        let basin = |t: usize| self.map.first.basin.get(t).is_some_and(|&b| b > 0);
        let stays = |t: usize| {
            self.map.kind[t] == SEA || basin(t) || self.tiles.home[t] >= 0 || self.tiles.site[t] >= 0 || self.map.props[t] > 0
                || self.map.level[t] as i32 >= LEVELS + 2
        };
        moves.retain(|&t| !stays(t));
        // Not where somebody would be shut in by it.
        moves.retain(|&t| !self.shuts_in(t, 1.0));
        let moves: Vec<(usize, i32)> = moves.into_iter().map(|t| (t, 1)).collect();
        if !moves.is_empty() {
            self.raise_land(&moves);
        }
    }
}
