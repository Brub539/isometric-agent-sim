//! How the underground comes to be: belts of rock, veins of ore, and caves that begin in the cliffs.

use super::*;
use crate::rng::Rng;

/// Smooth hills and hollows between 0 and 1, so many tiles across.
fn belts(g: Grid, rng: &mut Rng, across: f64) -> Vec<f64> {
    let wide = (g.w as f64 / across) as usize + 2;
    let deep = (g.h as f64 / across) as usize + 2;
    let knots: Vec<f64> = (0..wide * deep).map(|_| rng.unit()).collect();
    let smooth = |v: f64| v * v * (3.0 - 2.0 * v);
    (0..g.w * g.h)
        .map(|t| {
            let (x, y) = ((t % g.w) as f64 / across, (t / g.w) as f64 / across);
            let (kx, ky) = (x as usize, y as usize);
            let (a, b) = (smooth(x - kx as f64), smooth(y - ky as f64));
            let k = ky * wide + kx;
            let row = |k: usize| knots[k] + (knots[k + 1] - knots[k]) * a;
            row(k) + (row(k + wide) - row(k)) * b
        })
        .collect()
}

struct Maker<'a> {
    land: &'a Land,
    b: Below,
    rock: Vec<u8>,
    left: Vec<u8>,
    water: Vec<u8>,
    limy: Vec<f64>,
    rng: Rng,
}

impl Below {
    pub fn generate(land: &Land, seed: u64) -> Below {
        let (grid, n) = (land.grid, land.level.len());
        let mut rng = Rng::from_seed(seed ^ 0x00CA_7E5B_E10F);
        let limy = belts(grid, &mut rng, BELTS[0]);
        let hard = belts(grid, &mut rng, BELTS[1]);
        let mut rock = vec![0; n * STOREYS];
        for (k, storey) in rock.chunks_exact_mut(n).enumerate() {
            let z = k as i32 + DEEPEST;
            let granitic = GRANITIC - HARDER_BELOW * (-z).max(0) as f64;
            for t in 0..n {
                let depth = land.level[t] as i32 - z;
                storey[t] = if depth <= 1 && !matches!(land.kind[t], ROCK | SNOW) {
                    LOAM
                } else if hard[t] > granitic {
                    GRANITE
                } else if limy[t] > LIMY {
                    LIMESTONE
                } else {
                    SANDSTONE
                };
            }
        }
        let b = Below { on: true, grid, ..Below::default() };
        let mut m = Maker { land, b, left: vec![0; rock.len()], water: vec![0; rock.len()], rock, limy, rng };
        m.lay_veins();
        m.wear_caves();
        m.finish()
    }
}

impl Maker<'_> {
    fn cell(&self, t: usize, z: i32) -> Option<usize> {
        self.b.cell(t, z)
    }

    /// Could rock turn into ore there?
    fn takes_ore(&self, c: usize) -> bool {
        let (t, z) = self.b.place(c);
        z <= self.land.level[t] as i32 - 2 && (SANDSTONE..=GRANITE).contains(&self.rock[c])
    }

    fn vein(&mut self, lode: &Lode, from: usize, most: usize) {
        let mut c = from;
        let mut some = 0;
        for _ in 0..3 * most {
            if some < most && self.takes_ore(c) {
                self.rock[c] = lode.what;
                self.left[c] = lode.loads;
                some += 1;
            }
            // It spreads as a plate, and seldom to the next block up or down.
            let ((t, z), (x, y)) = (self.b.place(c), self.b.grid.place(c % self.b.tiles()));
            let (sx, sy) = SIDES[self.rng.below(4)];
            let rise = if self.rng.unit() < 0.15 { 2 * self.rng.below(2) as i32 - 1 } else { 0 };
            let next = self.b.grid.tile(x + sx, y + sy).filter(|&n| self.land.level[n] as i32 - 2 >= z + rise);
            if let Some(d) = next.or(Some(t)).and_then(|n| self.cell(n, z + rise)) {
                c = d;
            }
        }
    }

    fn lay_veins(&mut self) {
        let land = &self.land.land;
        if land.is_empty() {
            return;
        }
        for lode in &LODES {
            for _ in 0..land.len().div_ceil(lode.each) {
                // Where there is no such depth it is tried elsewhere.
                for _ in 0..12 {
                    let t = land[self.rng.below(land.len())] as usize;
                    let [least, most] = lode.depth;
                    let z = self.land.level[t] as i32 - least - self.rng.below((most - least + 1) as usize) as i32;
                    let Some(c) = self.cell(t, z).filter(|&c| self.takes_ore(c)) else { continue };
                    // Gold comes with granite.
                    if lode.what == GOLD && self.rock[c] != GRANITE && self.rng.unit() < 0.7 {
                        continue;
                    }
                    self.vein(lode, c, lode.spread);
                    break;
                }
            }
        }
    }

    /// Is there water on the surface so near above that it would come in?
    fn wet_above(&self, t: usize, z: i32) -> bool {
        let wet = |n: usize| self.land.kind[n] <= FRESH && z > self.land.level[n] as i32 - UNDER_WATER;
        let mut near = wet(t);
        self.b.grid.sides(t, |n| near |= wet(n));
        near
    }

    /// Water has worn its way through here, unless the rock is too hard, the grass too near or a river above.
    fn wears(&mut self, t: usize, z: i32, roof: i32) -> Option<usize> {
        let c = self.cell(t, z)?;
        let hard = self.rock[c] == GRANITE && self.rng.unit() < 0.85;
        if z > self.land.level[t] as i32 - roof || hard || self.wet_above(t, z) {
            return None;
        }
        if self.rock[c] != HOLLOW {
            self.rock[c] = HOLLOW;
            self.left[c] = 0;
            self.b.hollows.push(c as u32);
        }
        Some(c)
    }

    /// Places at the foot of a step in the land where a cave could open, the best first: limestone, a real cliff, and a
    /// stream near by.
    fn entrances(&mut self) -> Vec<(usize, usize)> {
        let mut all = vec![];
        for t in self.land.land.clone() {
            let t = t as usize;
            let mut best = None;
            self.b.grid.sides(t, |n| {
                let step = self.land.level[t] - self.land.level[n];
                let lived = self.land.kind[n] > FRESH && self.land.isle[n] >= 0;
                if step >= 1 && lived && best.is_none_or(|(s, _)| step > s) {
                    best = Some((step, n));
                }
            });
            let Some((step, n)) = best else { continue };
            let worth = 2.0 * self.limy[t] + 0.8 * (step > 1) as u8 as f64 + 0.4 * (self.land.bank[n] > 0.0) as u8 as f64
                + 0.05 * self.land.level[t] as f64
                + 0.6 * self.rng.unit();
            all.push((worth, t, n));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut chosen: Vec<(usize, usize)> = vec![];
        for (_, t, n) in all {
            let (x, y) = self.b.grid.place(t);
            let near = chosen.iter().any(|&(o, _)| {
                let (ox, oy) = self.b.grid.place(o);
                (ox - x).abs().max((oy - y).abs()) < CAVES_APART
            });
            if !near {
                chosen.push((t, n));
            }
            // Some to spare, where the rock turns out not to hold a cave.
            if chosen.len() >= 2 * self.land.land.len().div_ceil(CAVE_EACH) {
                break;
            }
        }
        chosen
    }

    fn wear_caves(&mut self) {
        let mut wanted = self.land.land.len().div_ceil(CAVE_EACH);
        for (t, n) in self.entrances() {
            if wanted == 0 {
                break;
            }
            let z = self.land.level[n] as i32;
            // The first block may have nothing above it but grass: that is a hole in the bank.
            let Some(first) = self.wears(t, z, 1) else { continue };
            wanted -= 1;
            let ((x, y), (nx, ny)) = (self.b.grid.place(t), self.b.grid.place(n));
            let inward = SIDES.iter().position(|&s| s == (x - nx, y - ny)).unwrap();
            let long = CAVE_LONG[0] + self.rng.below(CAVE_LONG[1] - CAVE_LONG[0]);
            let mut lowest = first;
            self.wind(first, inward, long, 3, &mut lowest);
            if self.rng.unit() < SINKHOLES {
                self.fall_in(lowest);
            }
        }
    }

    /// One arm of a cave, block after block.
    fn wind(&mut self, from: usize, mut way: usize, long: usize, arms: usize, lowest: &mut usize) {
        let mut c = from;
        for k in 0..long {
            let ((t, z), (x, y)) = (self.b.place(c), self.b.grid.place(c % self.b.tiles()));
            let luck = self.rng.unit();
            if k > 1 && self.rng.unit() < CAVE_TURNS {
                way = (way + if self.rng.unit() < 0.5 { 1 } else { 3 }) % 4;
            }
            let rise = if k == 0 || luck < CAVE_FALLS { -1 } else if luck > 1.0 - CAVE_RISES { 1 } else { 0 };
            // Ahead if it can, else down, else to the side.
            let mut next = None;
            for (turn, rise) in [(0, rise), (0, -1), (1, 0), (3, 0), (1, -1), (3, -1)] {
                let (sx, sy) = SIDES[(way + turn) % 4];
                let Some(n) = self.b.grid.tile(x + sx, y + sy) else { continue };
                if let Some(d) = self.wears(n, z + rise, 2) {
                    (next, way) = (Some(d), (way + turn) % 4);
                    break;
                }
            }
            let Some(d) = next.or_else(|| self.wears(t, z - 1, 2)) else { return };
            c = d;
            if self.b.place(c).1 < self.b.place(*lowest).1 {
                *lowest = c;
            }
            if self.rng.unit() < CAVE_WIDENS && k > 2 {
                self.widen(c);
            }
            if arms > 0 && self.rng.unit() < CAVE_PARTS {
                let aside = (way + if self.rng.unit() < 0.5 { 1 } else { 3 }) % 4;
                self.wind(c, aside, (long - k) / 2, arms - 1, lowest);
            }
        }
        self.widen(c);
    }

    /// A chamber. Low ones hold a lake, and many show some ore in their walls.
    fn widen(&mut self, c: usize) {
        let ((t, z), (x, y)) = (self.b.place(c), self.b.grid.place(c % self.b.tiles()));
        let far = 1 + self.rng.below(2) as i32;
        let mut floor = vec![];
        for (dx, dy) in (-far..=far).flat_map(|b| (-far..=far).map(move |a| (a, b))) {
            if dx * dx + dy * dy > far * far + 1 || self.rng.unit() < 0.12 {
                continue;
            }
            let Some(n) = self.b.grid.tile(x + dx, y + dy) else { continue };
            floor.extend(self.wears(n, z, 2));
        }
        if z <= LAKES_BELOW && z > DEEPEST {
            // The middle of the floor lies a block deeper, under water.
            self.b.grid.sides(t, |n| floor.push(self.b.cell(n, z).unwrap()));
            for n in [Some(t), self.b.grid.tile(x + 1, y), self.b.grid.tile(x, y + 1)].into_iter().flatten() {
                let open = self.cell(n, z).is_some_and(|c| self.rock[c] == HOLLOW);
                if let Some(d) = open.then(|| self.wears(n, z - 1, 2)).flatten() {
                    self.water[d] = 1;
                }
            }
        }
        if self.rng.unit() < SHOWS_ORE {
            self.show_ore(&floor);
        }
    }

    /// Ore of a kind that belongs at this depth comes to light in the wall of a chamber.
    fn show_ore(&mut self, floor: &[usize]) {
        let mut walls = vec![];
        for &c in floor.iter().filter(|&&c| self.rock[c] == HOLLOW) {
            let (t, z) = self.b.place(c);
            self.b.grid.sides(t, |n| {
                let d = self.b.cell(n, z).unwrap();
                if self.takes_ore(d) {
                    walls.push(d);
                }
            });
        }
        if walls.is_empty() {
            return;
        }
        let at = walls[self.rng.below(walls.len())];
        let (t, z) = self.b.place(at);
        let depth = self.land.level[t] as i32 - z;
        let fit: Vec<&Lode> = LODES.iter().filter(|l| (l.depth[0]..=l.depth[1]).contains(&depth)).collect();
        if fit.is_empty() {
            return;
        }
        let lode = fit[self.rng.below(fit.len())];
        self.vein(lode, at, lode.spread / 2 + 1);
    }

    /// The roof has come down over a chamber, up to the grass, if it lies no deeper than some blocks.
    fn fall_in(&mut self, c: usize) {
        let near = |b: &Below, land: &Land, c: usize| {
            let (t, z) = b.place(c);
            let depth = land.level[t] as i32 - z;
            (land.kind[t] > FRESH && (2..=4).contains(&depth)).then_some((depth, c))
        };
        let (cx, cy) = self.b.grid.place(c % self.b.tiles());
        let beside = |b: &Below, d: usize| {
            let (x, y) = b.grid.place(d % b.tiles());
            (x - cx).abs().max((y - cy).abs()) < 12
        };
        let all = self.b.hollows.iter().map(|&c| c as usize).filter(|&d| beside(&self.b, d));
        let Some((_, at)) = all.filter_map(|d| near(&self.b, self.land, d)).max() else { return };
        let (t, z) = self.b.place(at);
        for up in z + 1..self.land.level[t] as i32 {
            let Some(d) = self.cell(t, up) else { return };
            if self.rock[d] != HOLLOW {
                (self.rock[d], self.left[d]) = (HOLLOW, 0);
                self.b.hollows.push(d as u32);
            }
        }
    }

    fn finish(self) -> Below {
        let Maker { land, mut b, rock, left, water, .. } = self;
        let mut stains = vec![0; b.tiles()];
        for (t, stain) in stains.iter_mut().enumerate() {
            let top = land.level[t] as i32 - 1;
            *stain = (0..STAINS)
                .filter_map(|d| b.cell(t, top - d))
                .map(|c| rock[c])
                .find(|&r| r >= FIRST_LODE)
                .unwrap_or(0);
        }
        (b.rock, b.left, b.water, b.stains) = (rock.into(), left.into(), water.into(), stains.into());
        (b.done, b.trod) = (vec![0; b.rock.len()].into(), vec![0; b.rock.len()].into());
        b.prospects = prospects(land, &b).into();
        b.natural = b.hollows.len();
        b.find_ways_out(land);
        b
    }
}

/// One tile in the middle of each stain on the grass, not too many of them.
fn prospects(land: &Land, b: &Below) -> Vec<u32> {
    let most = land.land.len().div_ceil(PROSPECTS);
    let mut all: Vec<(usize, u32)> = vec![];
    for &t in &land.land {
        let (x, y) = b.grid.place(t as usize);
        let kind = b.stains[t as usize];
        if kind == 0 || land.kind[t as usize] <= FRESH {
            continue;
        }
        let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)));
        let same = around.filter(|&(dx, dy)| b.grid.tile(x + dx, y + dy).is_some_and(|n| b.stains[n] == kind)).count();
        all.push((same, t));
    }
    all.sort_by_key(|&(same, t)| (std::cmp::Reverse(same), t));
    let mut some: Vec<u32> = vec![];
    for (_, t) in all {
        let (x, y) = b.grid.place(t as usize);
        let near = some.iter().any(|&o| {
            let (u, v) = b.grid.place(o as usize);
            (x - u).abs().max((y - v).abs()) < 5
        });
        if !near && some.len() < most {
            some.push(t);
        }
    }
    some
}
