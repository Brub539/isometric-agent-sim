//! The parts of an island that only the climate can change, and only slowly.

use super::climate::rainfall;
use super::passage::Step;
use super::relief::{break_into_cliffs, heights, SEA_SHARE};
use super::rivers::{enough_for, erode, fill_new_hollows, waterside, pools, rivers, Course, Pool, Rivers};
use super::sunlight::horizon;
use crate::constants::*;
use crate::rng::Rng;

pub const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The size of a map. A tile is `y * w + x`; x runs right and down on screen, y left and down.
#[derive(Clone, Copy, Default)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
}

impl Grid {
    #[inline]
    pub fn tile(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32;
        inside.then(|| y as usize * self.w + x as usize)
    }

    #[inline]
    pub fn place(&self, t: usize) -> (i32, i32) {
        ((t % self.w) as i32, (t / self.w) as i32)
    }

    /// The middle of a tile.
    #[inline]
    pub fn centre(&self, t: usize) -> (f64, f64) {
        ((t % self.w) as f64 + 0.5, (t / self.w) as f64 + 0.5)
    }

    /// Calls `f` with each of the four neighbours of tile t that is on the map.
    #[inline]
    pub fn sides(&self, t: usize, mut f: impl FnMut(usize)) {
        let (x, y) = self.place(t);
        SIDES.iter().filter_map(|(sx, sy)| self.tile(x + sx, y + sy)).for_each(&mut f);
    }
}

/// The island as it was before anybody lived on it.
#[derive(Default)]
pub struct First {
    /// The lie of the land, how high the sea stands, and how much of it makes one level.
    pub heights: Vec<f64>,
    pub sea: f64,
    pub unit: f64,
    /// The level of each tile, before rivers cut into it.
    pub level: Vec<i8>,
    /// Rain on every tile, how much of it makes a river, and where there were lakes.
    pub rain: Vec<f64>,
    pub enough: f64,
    pub lakes: Vec<bool>,
}

#[derive(Clone, Default)]
pub struct Land {
    pub grid: Grid,
    pub first: std::sync::Arc<First>,
    pub level: Vec<i8>,
    /// Ladders: a bit for each of the four sides (see SIDES) on which one leans between a tile and the next, on both.
    pub rungs: Vec<u8>,
    /// Tall steps are what steps.rs says. Without that, for trials, nothing gets over more than one level.
    pub steep: bool,
    /// Loads of earth that people have brought to each tile, or taken away if below 0: two make a level. And
    /// the tiles where there is any such change.
    pub dug: Vec<i8>,
    pub shaped: Vec<u32>,
    /// Loads of wood or stone set into the ground of each tile as pillars. PILLARS of them carry a floor,
    /// and one more is a bed of earth on it.
    pub props: Vec<u8>,
    pub kind: Vec<u8>,
    pub flowx: Vec<f64>,
    pub flowy: Vec<f64>,
    /// Every tile of dry land where life can be, in order, and which isle each tile belongs to, or
    /// -1.
    pub land: Vec<u32>,
    pub isle: Vec<i8>,
    /// Water that reaches the roots in a usual year, from 0 to 1.
    pub rain: Vec<f64>,
    /// The part of that which seeps in from the nearest fresh water, and the tile it comes from, or -1.
    pub bank: Vec<f64>,
    pub spring: Vec<i32>,
    pub warmth: Vec<f64>,
    /// Steepness of the skyline towards the rising and the setting sun.
    pub horizon: Vec<f64>,
    pub wind: usize,
    /// Fresh water, and which pool each tile belongs to, or -1.
    pub pools: Vec<Pool>,
    pub pool: Vec<i32>,
    /// The nearest tile with wood or reeds beside it, within sight of each, or -1.
    pub wood: Vec<i32>,
    /// Tiles that wood or reeds can be cut on now, and those where the climate lets trees come up by
    /// themselves.
    pub woody: Vec<bool>,
    pub woodland: Vec<bool>,
    /// The same for stones to break: rock, and the banks of fresh water.
    pub stones: Vec<i32>,
    /// What can be broken out of the rock on each tile, see mines.rs, and the nearest place for each kind.
    pub mines: Vec<u8>,
    pub quarry: Vec<i32>,
    pub vein: Vec<i32>,
    /// Next to the sea; next to fresh water on the same level.
    coast: Vec<bool>,
    shore: Vec<bool>,
}

/// Steps to every tile within sight, the nearest first.
fn nearest_first() -> &'static [(i32, i32)] {
    static AROUND: std::sync::OnceLock<Vec<(i32, i32)>> = std::sync::OnceLock::new();
    AROUND.get_or_init(|| {
        let square = -SIGHT..=SIGHT;
        let across = |dy| square.clone().map(move |dx| (dx, dy));
        let mut all: Vec<(i32, i32)> = square.clone().flat_map(across).collect();
        all.sort_by_key(|&(dx, dy)| dx * dx + dy * dy);
        all
    })
}

impl Land {
    /// How high tile t lies, in half levels: every block has one flat top.
    #[inline(always)]
    pub fn lies(&self, t: usize) -> i32 {
        2 * self.level[t] as i32 + (self.dug[t] % EARTH_LEVEL) as i32
    }

    /// The same in levels.
    #[inline(always)]
    pub fn height(&self, t: usize) -> f64 {
        0.5 * self.lies(t) as f64
    }

    /// Does a ladder lean between these two, which have a side in common?
    pub fn ladder(&self, from: usize, to: usize) -> bool {
        let ((x, y), (nx, ny)) = (self.grid.place(from), self.grid.place(to));
        let bits = self.rungs[from];
        bits != 0 && SIDES.iter().enumerate().any(|(k, &s)| s == (nx - x, ny - y) && bits >> k & 1 == 1)
    }

    /// What it takes a grown body with free hands to get from one tile to one of the eight around it, as far as the
    /// ground goes. A tall step is climbed straight on, never across a corner, and nobody squeezes through where two
    /// tall blocks touch.
    pub fn step(&self, from: usize, to: usize) -> Step {
        let rise = self.lies(to) - self.lies(from);
        let ((x, y), (nx, ny)) = (self.grid.place(from), self.grid.place(to));
        let across = x != nx && y != ny;
        if rise.abs() <= MAX_STEP {
            let near = |t: usize| (self.lies(t) - self.lies(from)).abs() <= MAX_STEP;
            let shut = across && self.steep && [(x, ny), (nx, y)].iter().all(|&(x, y)| !near(self.grid.tile(x, y).unwrap()));
            return if shut { Step::Shut } else { Step::Open };
        }
        if across || !self.steep {
            return Step::Shut;
        }
        let high = 0.5 * rise.abs() as f64;
        if high <= LADDER_REACHES && self.ladder(from, to) {
            return Step::Climb(ON_RUNGS * high);
        }
        let over = high - WALKED;
        match rise > 0 {
            true if high <= CLIMBED => Step::Climb(CLIMB * over * over),
            false if high <= CLIMBED => Step::Climb(CLIMBS_DOWN * CLIMB * over * over),
            false if high <= JUMPED || self.kind[to] <= FRESH => Step::Drop(high),
            _ => Step::Shut,
        }
    }

    /// Can one walk between two neighbouring tiles? Not over a tall step or the edge of the map.
    #[inline]
    pub fn passable(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let Some(there) = self.grid.tile(x1, y1) else { return false };
        let here = y0 as usize * self.grid.w + x0 as usize;
        (self.lies(there) - self.lies(here)).abs() <= MAX_STEP
    }

    pub fn generate(grid: Grid, steep: bool, rng: &mut Rng) -> Land {
        let mut f = heights(grid, rng);
        let mut ranked = f.clone();
        ranked.sort_by(f64::total_cmp);
        let sea = ranked[(f.len() as f64 * SEA_SHARE) as usize];
        let wind = rng.below(4);
        let rain = rainfall(grid, &f, sea, wind);
        for _ in 0..2 {
            f = erode(grid, &f, sea, &rain);
        }
        let mut enough = None;
        if steep {
            let before = f.clone();
            let (keep, tiles) = waterside(grid, &f, sea, &rain);
            break_into_cliffs(grid, &mut f, sea, &keep, &mut Rng::from_seed(rng.clone().below(1 << 30) as u64));
            fill_new_hollows(grid, &before, &mut f, sea);
            enough = enough_for(tiles, grid, &f, sea, &rain);
        }
        let mut level = terraces(&f, sea);
        let plain = level.clone();
        let course = Course { enough, lakes: &[], dams: &[], ditches: &[] };
        let water = rivers(grid, &f, sea, &rain, &mut level, course);
        let still = |t: usize| water.fresh[t] && water.flowx[t] == 0.0 && water.flowy[t] == 0.0;
        let first = First {
            sea,
            unit: (ranked[ranked.len() - 1] - sea) / LEVELS as f64,
            level: plain,
            enough: water.enough,
            lakes: (0..f.len()).map(still).collect(),
            rain,
            heights: f,
        };
        let n = first.heights.len();
        let mut map = Land {
            dug: vec![0; n],
            rungs: vec![0; n],
            steep,
            props: vec![0; n],
            grid,
            wind,
            first: first.into(),
            ..Land::default()
        };
        map.warmth = level.iter().map(|&k| SEA_TEMPERATURE - LAPSE * k as f64).collect();
        map.horizon = horizon(grid, &level);
        map.level = level;
        map.run(&water, &[]);
        let ground = |t: usize| if water.fresh[t] { FRESH } else { map.ground(t, 0.0, 1.0) };
        map.kind = (0..n).map(ground).collect();
        map.woody = map.kind.iter().map(|&k| matches!(k, FOREST | MARSH)).collect();
        map.woodland = map.kind.iter().map(|&k| k == FOREST).collect();
        map.find_isles();
        map.find_wood();
        map.strew_mines(rng);
        map
    }

    /// Water runs like that from now on. `left`: where some still stands in an old bed.
    pub(super) fn run(&mut self, water: &Rivers, left: &[bool]) {
        let grid = self.grid;
        (self.flowx, self.flowy) = (water.flowx.clone(), water.flowy.clone());
        (self.bank, self.spring) = seep(grid, &water.fresh);
        let rain = self.first.rain.iter().zip(&self.bank);
        self.rain = rain.map(|(rain, &bank)| (UPLAND * rain).max(bank)).collect();
        self.look_beside(&water.fresh);
        (self.pools, self.pool) = pools(grid, water, left);
    }

    /// Is there a floor on pillars over tile t?
    #[inline]
    pub fn floored(&self, t: usize) -> bool {
        self.props[t] >= PILLARS
    }

    /// What one walks on there, whatever is under it.
    #[inline]
    pub fn footing_kind(&self, t: usize) -> u8 {
        if self.floored(t) {
            ROCK
        } else {
            self.kind[t]
        }
    }

    /// Is there wood or reeds on a tile or beside it?
    pub fn wood_at(&self, t: usize) -> bool {
        self.around(t).any(|n| self.woody[n])
    }

    /// A tile and the eight beside it, as far as there are any.
    fn around(&self, t: usize) -> impl Iterator<Item = usize> + use<> {
        let (grid, (x, y)) = (self.grid, self.grid.place(t));
        (0..AROUND).filter_map(move |a| grid.tile(x + STEP_X[a], y + STEP_Y[a]))
    }

    fn grows(&self, t: usize, kind: u8) -> bool {
        self.around(t).any(|n| self.woody[n] && self.kind[n] == kind)
    }

    /// Do reeds grow on this very tile?
    pub fn reeds_at(&self, t: usize) -> bool {
        self.woody[t] && self.kind[t] == MARSH
    }

    /// Do trees stand on a tile or beside it?
    pub fn trees_at(&self, t: usize) -> bool {
        self.grows(t, FOREST)
    }

    /// Are there stones on a tile, or fresh water beside it that laid them bare?
    pub fn stones_at(&self, t: usize) -> bool {
        let boulders = self.mines.get(t) == Some(&super::mines::BOULDERS);
        let mut found = self.kind[t] == ROCK || self.kind[t] == FRESH || boulders;
        self.grid.sides(t, |n| found |= self.kind[n] == FRESH);
        found
    }

    pub fn find_wood(&mut self) {
        self.wood = self.nearest_with(|t| self.wood_at(t));
        self.stones = self.nearest_with(|t| self.stones_at(t));
    }

    /// The nearest dry tile within sight of each where something is found, or -1.
    fn nearest_with(&self, there: impl Fn(usize) -> bool) -> Vec<i32> {
        let all = 0..self.kind.len();
        let good: Vec<bool> = all.clone().map(|t| self.kind[t] > FRESH && there(t)).collect();
        // How many there are above and to the left of each corner, so that nobody searches where there
        // is nothing to be found.
        let (w, h) = (self.grid.w, self.grid.h);
        let mut before = vec![0u32; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0;
            for x in 0..w {
                row += good[y * w + x] as u32;
                before[(y + 1) * (w + 1) + x + 1] = before[y * (w + 1) + x + 1] + row;
            }
        }
        let far =
            nearest_first().iter().map(|p| p.0.abs().max(p.1.abs())).max().unwrap_or(0) as usize;
        let any = |t: usize| {
            let (x, y) = (t % w, t / w);
            let (left, right) = (x.saturating_sub(far), (x + far + 1).min(w));
            let (top, end) = (y.saturating_sub(far) * (w + 1), (y + far + 1).min(h) * (w + 1));
            before[end + right] + before[top + left] > before[end + left] + before[top + right]
        };
        all.map(|t| if any(t) { self.nearest_of(t, |n| good[n]) } else { -1 }).collect()
    }

    /// The nearest tile within sight of t that is good, or -1.
    fn nearest_of(&self, t: usize, good: impl Fn(usize) -> bool) -> i32 {
        let (x, y) = self.grid.place(t);
        let there = |&(dx, dy): &(i32, i32)| self.grid.tile(x + dx, y + dy).filter(|&n| good(n));
        nearest_first().iter().find_map(there).map_or(-1, |n| n as i32)
    }

    /// Wood ran out on tile t, or there is some again. It changes something only for whoever is within sight
    /// of a tile that has wood beside it for the first time, or no longer.
    pub fn wood_changed(&mut self, t: usize, woody: bool) {
        self.woody[t] = false;
        let mut changed: Vec<usize> = self.around(t).collect();
        changed.retain(|&n| self.kind[n] > FRESH && !self.wood_at(n));
        self.woody[t] = woody;
        if changed.is_empty() {
            return;
        }
        let ((x, y), reach) = (self.grid.place(t), SIGHT + 1);
        let square =
            (y - reach..=y + reach).flat_map(|ny| (x - reach..=x + reach).map(move |nx| (nx, ny)));
        for (nx, ny) in square {
            let Some(n) = self.grid.tile(nx, ny) else { continue };
            let had = usize::try_from(self.wood[n]).ok();
            if woody {
                let all = changed.iter().copied().chain(had);
                let near = all.filter_map(|m| Some((self.rank(n, m)?, m))).min();
                self.wood[n] = near.map_or(-1, |(_, m)| m as i32);
            } else if had.is_some_and(|m| changed.contains(&m)) {
                self.wood[n] = self.nearest_of(n, |m| self.kind[m] > FRESH && self.wood_at(m));
            }
        }
    }

    /// How early tile m comes in the search from tile t, as nearest_first has it. None beyond sight.
    fn rank(&self, t: usize, m: usize) -> Option<(i32, i32, i32)> {
        let ((x, y), (to_x, to_y)) = (self.grid.place(t), self.grid.place(m));
        let (dx, dy) = (to_x - x, to_y - y);
        (dx.abs().max(dy.abs()) <= SIGHT).then_some((dx * dx + dy * dy, dy, dx))
    }

    fn look_beside(&mut self, fresh: &[bool]) {
        let g = self.grid;
        let n = self.level.len();
        let coast = |t: usize| {
            let (x, y) = g.place(t);
            (0..9).filter_map(|a| g.tile(x + STEP_X[a], y + STEP_Y[a])).any(|n| self.level[n] == 0)
        };
        let shore = |t: usize| {
            let mut beside = false;
            g.sides(t, |n| beside |= fresh[n] && self.level[n] == self.level[t]);
            beside
        };
        (self.coast, self.shore) = ((0..n).map(coast).collect(), (0..n).map(shore).collect());
    }

    /// What covers a dry tile when it is so much warmer than usual and has so much of its usual
    /// rain.
    pub fn ground(&self, t: usize, warmer: f64, wetter: f64) -> u8 {
        let (level, rain) = (self.level[t] as i32, self.rain[t] * wetter);
        if level == 0 {
            SEA
        } else if self.warmth[t] + warmer < 9.5 {
            SNOW
        } else if level >= LEVELS - 2 || (level >= LEVELS - 4 && rain < 0.45) {
            ROCK
        } else if self.coast[t] && level == 1 {
            SAND
        } else if self.shore[t] && rain > 0.62 {
            MARSH
        } else if rain < 0.26 {
            SAND
        } else if rain > 0.58 {
            FOREST
        } else {
            GRASS
        }
    }

    /// The pieces of land that are large enough and have water.
    fn find_isles(&mut self) {
        let dry = self.kind.iter().filter(|&&k| k > FRESH).count();
        let mut pieces = self.pieces();
        pieces.sort_by_key(|(tiles, _)| std::cmp::Reverse(tiles.len()));
        let fit =
            |(tiles, wet): &(Vec<u32>, bool)| *wet && tiles.len() as f64 >= ISLE_SHARE * dry as f64;
        let mut lived: Vec<Vec<u32>> =
            pieces.iter().filter(|p| fit(p)).map(|p| p.0.clone()).take(9).collect();
        if lived.is_empty() {
            lived = pieces.into_iter().take(1).map(|p| p.0).collect();
        }
        self.isle = vec![-1; self.kind.len()];
        for (k, tiles) in lived.iter().enumerate() {
            tiles.iter().for_each(|&t| self.isle[t as usize] = k as i8);
        }
        self.land = lived.concat();
        self.land.sort_unstable();
    }

    /// Every piece of dry land one can walk across, and whether there is fresh water on it.
    fn pieces(&self) -> Vec<(Vec<u32>, bool)> {
        let mut seen = vec![false; self.kind.len()];
        let mut out = vec![];
        for s in 0..self.kind.len() {
            if seen[s] || self.kind[s] <= FRESH {
                continue;
            }
            seen[s] = true;
            let (mut stack, mut dry, mut wet) = (vec![s], vec![], false);
            while let Some(t) = stack.pop() {
                if self.kind[t] == FRESH {
                    wet = true;
                } else {
                    dry.push(t as u32);
                }
                self.grid.sides(t, |k| {
                    let gentle = (self.lies(k) - self.lies(t)).abs() <= MAX_STEP;
                    if gentle && !seen[k] && self.kind[k] != SEA {
                        seen[k] = true;
                        stack.push(k);
                    }
                });
            }
            out.push((dry, wet));
        }
        out
    }
}

/// What seeps into the ground from rivers and lakes, and the tile of water that it comes from. So every
/// valley is green, on the dry side of an island too, and the land between is poor.
fn seep(g: Grid, fresh: &[bool]) -> (Vec<f64>, Vec<i32>) {
    let mut wet = vec![0.0; fresh.len()];
    let mut from: Vec<i32> =
        (0..fresh.len()).map(|t| if fresh[t] { t as i32 } else { -1 }).collect();
    let mut edge: Vec<usize> = (0..fresh.len()).filter(|&t| fresh[t]).collect();
    let mut seen = fresh.to_vec();
    for bank in BANKS {
        let mut next = vec![];
        for t in edge {
            g.sides(t, |n| {
                if !seen[n] {
                    (seen[n], wet[n], from[n]) = (true, bank, from[t]);
                    next.push(n);
                }
            });
        }
        edge = next;
    }
    (wet, from)
}

/// Cuts the slopes above the sea into steps, narrower the higher they are.
fn terraces(f: &[f64], sea: f64) -> Vec<i8> {
    let top = f.iter().cloned().fold(f64::MIN, f64::max);
    let step = |&v: &f64| {
        if v <= sea {
            return 0;
        }
        let t = (v - sea) / (top - sea);
        LEVELS.min(1 + (t * (0.80 + 0.20 * t) * LEVELS as f64) as i32) as i8
    };
    f.iter().map(step).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nearest wood, kept up to date one tile at a time, is what a search of the whole island finds.
    #[test]
    fn wood_that_comes_and_goes_is_found_as_if_looked_for_anew() {
        let mut rng = Rng::from_seed(5);
        let mut land = Land::generate(Grid { w: 40, h: 48 }, true, &mut rng);
        for k in 0..600 {
            let t = rng.below(land.kind.len());
            // First it is all cut down, then it grows back.
            let woody = k % 7 == 0 || k > 400;
            if land.woody[t] != woody {
                land.wood_changed(t, woody);
            }
            if k % 60 == 59 {
                let wood = land.wood.clone();
                land.find_wood();
                assert!(wood == land.wood, "after {k} changes");
            }
        }
    }
}
