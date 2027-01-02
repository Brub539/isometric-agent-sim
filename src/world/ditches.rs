//! Ditches that lead water from a river or a lake to the fields of a village. Where one goes follows from the ground: along tiles
//! that nobody needs, no higher than the water, past the beds that are driest. The water finds its way into it by itself, as it
//! does wherever somebody digs, and wets the ground on both sides.

use crate::constants::*;
use crate::simulation::World;
use crate::world::mines::NONE;
use std::collections::{HashMap, VecDeque};

/// A ditch that a village has begun: its tiles from the water on, and when each was last dug.
#[derive(Clone, Debug)]
pub struct Ditch {
    pub village: i32,
    pub tiles: Vec<u32>,
    pub dug_at: Vec<i32>,
    /// Water stands in it up to its end, or it came to nothing.
    pub ends: bool,
}

impl World {
    /// Once a tick: villages look where a ditch would do good, and whether the water has come.
    pub(crate) fn see_to_ditches(&mut self) {
        if !self.digs_ditches || self.tick % HEAPS_EVERY != 0 {
            return;
        }
        for k in 0..self.ditches.len() {
            if self.ditches[k].ends {
                continue;
            }
            // Where the water does not come in although it is deep enough, the ditch ends.
            let lost = (0..self.ditches[k].tiles.len()).find(|&j| {
                let t = self.ditches[k].tiles[j] as usize;
                self.map.kind[t] != FRESH && (!self.may_be_ditch(t) || self.tick - self.ditches[k].dug_at[j] > WATER_COMES && -(self.map.dug[t] as i32) >= DITCH_DEEP)
            });
            let d = &mut self.ditches[k];
            if let Some(j) = lost {
                d.tiles.truncate(j);
                d.dug_at.truncate(j);
            }
            d.ends = d.tiles.iter().all(|&t| self.map.kind[t as usize] == FRESH);
        }
        self.ditches.retain(|d| !d.tiles.is_empty());
        if self.tick % DITCHES_EVERY != 0 {
            return;
        }
        for v in 0..self.villages.len() {
            let own = |d: &&Ditch| d.village == v as i32;
            let (all, open) = (self.ditches.iter().filter(own).count(), self.ditches.iter().filter(own).any(|d| !d.ends));
            if self.villages.number[v] < 0 || all >= DITCHES || open || !self.has_way(v, DITCH_WAY) {
                continue;
            }
            if let Some(tiles) = self.best_ditch(self.villages.tile[v] as usize) {
                self.ditches.push(Ditch { village: v as i32, dug_at: vec![-WATER_COMES; tiles.len()], tiles, ends: false });
            }
        }
    }

    /// Loads of earth that have to come out of tile t, with what was taken out before, until water of this height runs in.
    fn loads_down_to(&self, t: usize, water: f64) -> f64 {
        let first = &self.map.first;
        // Nobody digs down to the sea, see `turn_rivers`: right at the mouth of a river no ditch fills.
        if water < first.sea + 0.1 * first.unit {
            return f64::INFINITY;
        }
        ((first.heights[t] - water) / first.unit * EARTH_LEVEL as f64).ceil()
    }

    /// Could a ditch go over tile t? Nobody lives, sows or builds there, and it is no rock.
    fn may_be_ditch(&self, t: usize) -> bool {
        let soft = !matches!(self.map.kind[t], SEA | FOREST | ROCK | SNOW) && self.map.mines[t] == NONE;
        soft && !self.is_field(t)
            && self.home_on(t).is_none()
            && self.site_on(t).is_none()
            && self.work_on(t).is_none()
            && self.map.props[t] == 0
            && !self.tiles.grave[t]
            && !self.tiles.rest[t]
            && !self.before_a_door(t)
            && self.pen_around(t).is_none()
            && self.tiles.trees[t] < CLEARED
    }

    /// The ditch that would bring most water to the fields around tile `at` for each tile of digging, from the water on.
    pub fn best_ditch(&self, at: usize) -> Option<Vec<u32>> {
        let grid = self.map.grid;
        let (x, y) = grid.place(at);
        let around = |t: usize, r: i32| {
            let (x, y) = grid.place(t);
            (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (a, b))).filter_map(move |(a, b)| grid.tile(x + a, y + b).map(|n| (n, a.abs() + b.abs())))
        };
        // What each tile would give to the beds beside it, if water stood there.
        let mut gives: HashMap<usize, f64> = HashMap::new();
        for (a, b) in (-DITCH_AROUND..=DITCH_AROUND).flat_map(|b| (-DITCH_AROUND..=DITCH_AROUND).map(move |a| (a, b))) {
            let Some(bed) = grid.tile(x + a, y + b).filter(|&t| self.is_field(t) && self.keeps_bed(t) && self.tiles.plant_at[t] >= 0) else { continue };
            let has = self.map.bank[bed].max(UPLAND * self.map.first.rain[bed]);
            for (n, far) in around(bed, DITCH_WETS).filter(|&(_, far)| (1..=DITCH_WETS).contains(&far)) {
                let more = BANKS[far as usize - 1] - has;
                if more > 0.0 {
                    *gives.entry(n).or_default() += more;
                }
            }
        }
        if gives.is_empty() {
            return None;
        }
        // From every shore as far as a ditch goes, over ground that is no higher than can be dug.
        let reach = DITCH_AROUND + DITCH_LONG as i32;
        let mut from: HashMap<usize, (usize, usize, f64, f64)> = HashMap::new(); // tile -> before, length, worth, height of the water
        let mut next: VecDeque<usize> = VecDeque::new();
        for (a, b) in (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (a, b))) {
            let Some(t) = grid.tile(x + a, y + b).filter(|&t| self.map.kind[t] == FRESH && self.tiles.wet[t]) else { continue };
            from.insert(t, (t, 0, 0.0, self.map.first.heights[t]));
            next.push_back(t);
        }
        let mut best: Option<(f64, usize)> = None;
        while let Some(t) = next.pop_front() {
            let (_, long, worth, water) = from[&t];
            if long == DITCH_LONG {
                continue;
            }
            grid.sides(t, |n| {
                if from.contains_key(&n) || self.map.kind[n] <= FRESH || !self.may_be_ditch(n) || self.loads_down_to(n, water) > DITCH_DEEP as f64 {
                    return;
                }
                // Beds beside two of its tiles gain only once.
                let here = gives.get(&n).copied().unwrap_or(0.0);
                let all = worth + if long > 0 { 0.5 } else { 1.0 } * here;
                from.insert(n, (t, long + 1, all, water));
                next.push_back(n);
                let each = all / (long + 1) as f64;
                if each >= WORTH_A_DITCH && best.is_none_or(|b| (all - WORTH_A_DITCH * (long + 1) as f64, n) > b) {
                    best = Some((all - WORTH_A_DITCH * (long + 1) as f64, n));
                }
            });
        }
        let mut tiles = vec![];
        let mut t = best?.1;
        while from[&t].1 > 0 {
            tiles.push(t as u32);
            t = from[&t].0;
        }
        tiles.reverse();
        Some(tiles)
    }

    /// The tiles of its ditch where village v wants somebody to dig now.
    pub(crate) fn ditch_work(&self, v: usize) -> Vec<usize> {
        if !self.digs_ditches {
            return vec![];
        }
        let open = self.ditches.iter().filter(|d| d.village == v as i32 && !d.ends);
        let dry = |d: &Ditch| -> Vec<usize> {
            let all = d.tiles.iter().zip(&d.dug_at);
            all.filter(|(&t, &at)| self.map.kind[t as usize] != FRESH && self.tick - at > WATER_COMES).map(|(&t, _)| t as usize).collect()
        };
        open.flat_map(dry).collect()
    }

    /// Is tile t part of a ditch that is not done yet?
    pub fn in_ditch(&self, t: usize) -> bool {
        self.ditches.iter().any(|d| !d.ends && d.tiles.contains(&(t as u32)))
    }

    /// Has somebody dug there so short a time ago that the water may still come?
    pub(crate) fn dug_just_now(&self, t: usize) -> bool {
        self.ditches.iter().any(|d| d.tiles.iter().zip(&d.dug_at).any(|(&n, &at)| n as usize == t && self.tick - at <= WATER_COMES))
    }

    /// Somebody took a load of earth out there.
    pub(crate) fn ditch_deeper(&mut self, t: usize) {
        let tick = self.tick;
        for d in &mut self.ditches {
            if let Some(j) = d.tiles.iter().position(|&n| n as usize == t) {
                d.dug_at[j] = tick;
            }
        }
    }
}
