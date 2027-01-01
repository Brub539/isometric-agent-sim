//! Slopes that come down. What keeps steep ground where it is are the roots of the trees on it. Where people have cut
//! those, the roots rot, and in a storm the edge slides over whatever lies below: huts, fields, sleepers. It leaves good
//! earth, and often a way up where there was none.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// A steep edge: its tile, and how much wood held it when nobody had been there yet.
pub type Slope = (u32, f32);

impl World {
    pub(crate) fn begin_slopes(&mut self) {
        if self.wonders & LANDSLIDES == 0 {
            return;
        }
        self.roots = self.tiles.trees.iter().map(|&v| v as f32).collect();
        for t in 0..self.map.kind.len() {
            let held = self.held_by_roots(t);
            if held >= HELD_BY as f32 && self.foot_of(t).is_some() && matches!(self.map.kind[t], GRASS | FOREST) {
                self.slopes.push((t as u32, held));
            }
        }
    }

    /// How much wood is rooted on tile t and around it, from 0 to 1.
    fn held_by_roots(&self, t: usize) -> f32 {
        let (x, y) = self.map.grid.place(t);
        let near = (0..AROUND).filter_map(|a| self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]));
        let (mut sum, mut n) = (0.0, 0);
        near.for_each(|t| (sum, n) = (sum + self.roots[t].min(1.0), n + 1));
        sum / n as f32
    }

    /// The lowest of the tiles beside tile t, if it lies so much lower that the edge is steep.
    fn foot_of(&self, t: usize) -> Option<usize> {
        let mut low = None;
        self.map.grid.sides(t, |n| {
            let deep = self.map.lies(t) - self.map.lies(n);
            if deep >= STEEP && low.is_none_or(|(most, _)| deep > most) {
                low = Some((deep, n));
            }
        });
        low.map(|(_, n)| n)
    }

    /// Roots rot where nothing stands any more, and a soaked slope may slide. Call it as often as the soil is looked
    /// after.
    pub(super) fn slopes_give_way(&mut self) {
        if self.slopes.is_empty() {
            return;
        }
        let rots = self.every(SOIL_EVERY) as f32 / ROOTS_ROT as f32;
        for (root, &trees) in self.roots.iter_mut().zip(&self.tiles.trees) {
            *root = (*root - rots).max(trees as f32).max(0.0);
        }
        if self.weather[0] > 0 {
            self.loosen(SLIDES * self.every(SOIL_EVERY) as f64 / SOIL_EVERY as f64, |_| 1.0);
        }
    }

    /// Every slope that has lost its hold slides with these odds, times what `near` says of its tile.
    pub(super) fn loosen(&mut self, odds: f64, near: impl Fn(usize) -> f64) {
        for k in 0..self.slopes.len() {
            let (t, held) = (self.slopes[k].0 as usize, self.slopes[k].1);
            let gone = 1.0 - (self.held_by_roots(t) / held) as f64;
            if gone < LET_GO || self.tiles.moist[t] < SOGGY {
                continue;
            }
            if self.rng.unit() < odds * gone * near(t) {
                self.comes_down(t);
            }
        }
    }

    /// The edge at tile t comes down, and with it as much of it as is loose on both sides.
    fn comes_down(&mut self, t: usize) {
        let Some(foot) = self.foot_of(t) else { return };
        let (grid, (x, y), (fx, fy)) = (self.map.grid, self.map.grid.place(t), self.map.grid.place(foot));
        let (dx, dy) = (fx - x, fy - y);
        let (mut moves, mut under) = (vec![], vec![]);
        for side in -SLIDE_WIDE..=SLIDE_WIDE {
            let at = |far: i32| grid.tile(x + far * dx - side * dy, y + far * dy + side * dx);
            let (Some(top), Some(low)) = (at(0), at(1)) else { continue };
            let steep = self.map.lies(top) - self.map.lies(low) >= STEEP;
            let soft = !matches!(self.map.kind[top], SEA | FRESH | ROCK) && self.map.kind[low] > FRESH;
            let built = self.tiles.home[top] >= 0 || self.tiles.work[top] >= 0 || self.tiles.site[top] >= 0 || self.map.props[top] > 0;
            let whole = (self.tiles.home[low] >= 0 || self.tiles.site[low] >= 0) as i32;
            if !steep || !soft || built || self.held_by_roots(top) as f64 > 0.5 {
                continue;
            }
            moves.push((top, -1));
            // Where a home is buried the ground under it stays level: what came down lies on top.
            if whole == 0 {
                moves.push((low, 1));
            }
            for far in 1..=SLIDE_RUNS as i32 - side.abs() {
                match at(far) {
                    Some(n) if self.map.kind[n] > FRESH && self.map.lies(n) <= self.map.lies(low) => under.push(n),
                    _ => break,
                }
            }
            under.push(top);
        }
        if moves.is_empty() {
            return;
        }
        under.iter().for_each(|&n| self.bury_under(n));
        self.strike_on(&under, BURIES, CRUSHED);
        self.raise_land(&moves);
        for &n in &under {
            self.tiles.rich[n] = 1.0;
        }
        self.note(Kind::Slid, -1, under.len() as i32, foot);
    }
}
