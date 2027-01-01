//! Fish: shoals that go about in the open water, grow, and thin out where people fish them. Which kinds there are is
//! in constants/fish.rs, and how they are caught in agent/fishing.rs.

use crate::columns::table;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

table! {
    /// One row for every shoal. One without a full number of fish is an empty row.
    Shoals {
        x: f64 = 0.0,
        y: f64 = 0.0,
        /// The tile that it goes to.
        to: i32 = -1,
        /// The row of its kind in FISH_KINDS, and whether it is in fresh water.
        kind: u8 = 0,
        fresh: bool = false,
        /// How many fish there are, and how many it can be.
        fish: f64 = 0.0,
        full: f64 = 0.0,
    }
}

#[derive(Clone)]
pub struct Fishery {
    pub on: bool,
    pub shoals: Shoals,
    /// May people fish through the ice?
    pub through_ice: bool,
    /// Are there any under ice?
    pub iced: bool,
    /// Which water each tile belongs to and how far out it lies when nothing is frozen: fish stay where they are when
    /// ice comes over them.
    water: Vec<i32>,
    out: Vec<u8>,
    /// Chance of its own, so that an island without fish goes on as it always did.
    pub(crate) dice: Rng,
}

impl Fishery {
    pub fn new(on: bool, seed: u64) -> Self {
        Fishery { on, shoals: Shoals::new(0), through_ice: !std::env::var("ICEFISH").is_ok_and(|v| v == "0"), iced: false, water: vec![], out: vec![], dice: Rng::from_seed(seed ^ 0xF154_0000_7EA5) }
    }
}

impl World {
    pub fn shoal_tile(&self, s: usize) -> usize {
        let v = &self.fishery.shoals;
        v.y[s] as usize * self.set.w + v.x[s] as usize
    }

    /// Does a kind of fish keep on tile t?
    fn suits_fish(&self, kind: usize, t: usize) -> bool {
        let [near, far] = FISH_KINDS[kind].out;
        self.fishery.water[t] >= 0 && (near..=far).contains(&self.fishery.out[t]) && self.holds_fish(t)
    }

    /// Is there water on tile t, open or under ice?
    fn holds_fish(&self, t: usize) -> bool {
        self.shores.basin[t] >= 0 || self.tiles.ice[t]
    }

    /// Puts shoals into all waters that are broad enough.
    pub fn begin_shoals(&mut self) {
        if !self.fishery.on || !self.boating {
            return;
        }
        (self.fishery.water, self.fishery.out) = (self.shores.basin.clone(), self.shores.out.clone());
        for (kind, fish) in FISH_KINDS.iter().enumerate() {
            let mut waters: Vec<Vec<usize>> = vec![vec![]; self.shores.size.len()];
            for t in (0..self.map.kind.len()).filter(|&t| self.suits_fish(kind, t)) {
                waters[self.shores.basin[t] as usize].push(t);
            }
            for all in waters {
                let n = (all.len() + fish.water / 2) / fish.water;
                for _ in 0..n {
                    let t = all[self.fishery.dice.below(all.len())];
                    let share = 0.6 + 0.4 * self.fishery.dice.unit();
                    let (x, y) = self.map.grid.centre(t);
                    let fresh = self.map.kind[t] != SEA;
                    let v = &mut self.fishery.shoals;
                    let s = v.push();
                    (v.x[s], v.y[s], v.to[s]) = (x, y, t as i32);
                    (v.kind[s], v.fresh[s]) = (kind as u8, fresh);
                    (v.full[s], v.fish[s]) = (fish.shoal, share * fish.shoal);
                }
            }
        }
    }

    /// Shoals go about and grow.
    pub fn move_shoals(&mut self) {
        if !self.fishery.on {
            return;
        }
        let year = 1.0 / YEAR as f64;
        let mut iced = false;
        for s in 0..self.fishery.shoals.len() {
            let v = &self.fishery.shoals;
            if v.full[s] <= 0.0 {
                continue;
            }
            let (kind, t) = (v.kind[s] as usize, self.shoal_tile(s));
            let share = v.fish[s] / v.full[s];
            let more = v.full[s] * year * (FISH_GROW * share * (1.0 - share) + FISH_DRIFT_IN * (1.0 - share));
            let (x, y, to) = (v.x[s], v.y[s], v.to[s] as usize);
            iced |= self.tiles.ice[t];
            if !self.holds_fish(t) {
                // Its water has gone back, or gone.
                match self.still_wet(t) {
                    Some(n) => {
                        let (x, y) = self.map.grid.centre(n);
                        let v = &mut self.fishery.shoals;
                        (v.x[s], v.y[s], v.to[s]) = (x, y, n as i32);
                    }
                    None => self.fishery.shoals.clear(s),
                }
                continue;
            }
            let (cx, cy) = self.map.grid.centre(to);
            let far = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt();
            let step = SHOAL_PACE.min(far);
            let (nx, ny) = if far > 1e-6 { (x + step * (cx - x) / far, y + step * (cy - y) / far) } else { (x, y) };
            let next = ny as usize * self.set.w + nx as usize;
            let (water, out) = (&self.fishery.water, &self.fishery.out);
            let stays = water[next] == water[t] && out[next] >= FISH_KINDS[SMALL].out[0].min(out[t]) && self.holds_fish(next);
            let to = if far < 0.05 || !stays { self.roams(kind, t) } else { to };
            let v = &mut self.fishery.shoals;
            v.fish[s] += more;
            v.to[s] = to as i32;
            if stays {
                (v.x[s], v.y[s]) = (nx, ny);
            }
        }
        self.fishery.iced = iced;
    }

    /// The nearest tile of the same water that still has some.
    fn still_wet(&self, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let r = SHOAL_ROAMS;
        let all = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)));
        let of_it = |n: &usize| self.fishery.water[*n] == self.fishery.water[t] && self.holds_fish(*n);
        let all = all.filter_map(|(dx, dy)| self.map.grid.tile(x + dx, y + dy).filter(of_it).map(|n| (dx * dx + dy * dy, n)));
        all.min().map(|k| k.1)
    }

    /// Somewhere near tile t that suits it, or where it is.
    fn roams(&mut self, kind: usize, t: usize) -> usize {
        let (x, y) = self.map.grid.place(t);
        let side = 2 * SHOAL_ROAMS as usize + 1;
        for _ in 0..4 {
            let (dx, dy) = (self.fishery.dice.below(side) as i32, self.fishery.dice.below(side) as i32);
            let n = self.map.grid.tile(x + dx - SHOAL_ROAMS, y + dy - SHOAL_ROAMS);
            if let Some(n) = n.filter(|&n| self.fishery.water[n] == self.fishery.water[t] && self.suits_fish(kind, n)) {
                return n;
            }
        }
        t
    }

    /// Biomass that one rod brings in from shoal s in a tick, with so many aboard, and with a piece of fish for the hook or none.
    pub fn yields(&self, s: usize, crew: i32, piece: bool) -> f64 {
        let v = &self.fishery.shoals;
        let fish = &FISH_KINDS[v.kind[s] as usize];
        let lure = if piece || (v.kind[s] as usize) < LARGE { 1.0 } else { WORM_FOR_LARGE };
        lure * fish.food * fish.bites * (v.fish[s] / v.full[s]).max(0.0).sqrt() * (1.0 - fish.breaks / crew.max(1) as f64)
    }

    /// The shoal that boat b would do best to go to from where it is.
    pub fn shoal_for(&self, b: usize) -> Option<(usize, f64)> {
        self.best_shoal(self.boat_tile(b), self.boats.crew[b], self.has_piece(b))
    }

    /// The shoal that a boat on water tile t would do best to go to, and what that is worth, from 0 to about 1.
    pub fn best_shoal(&self, t: usize, crew: i32, piece: bool) -> Option<(usize, f64)> {
        if !self.fishery.on || !self.boating || self.shores.basin[t] < 0 {
            return None;
        }
        let v = &self.fishery.shoals;
        let (x, y) = self.map.grid.centre(t);
        let mut best: Option<(usize, f64)> = None;
        for s in (0..v.len()).filter(|&s| v.full[s] > 0.0 && v.fish[s] > FEW_LEFT * v.full[s] && v.fish[s] >= 1.0) {
            let far = ((v.x[s] - x).powi(2) + (v.y[s] - y).powi(2)).sqrt();
            if far > KNOWS_SHOALS || self.shores.basin[self.shoal_tile(s)] != self.shores.basin[t] {
                continue;
            }
            // There and back, next to the time that they fish.
            let worth = self.yields(s, crew, piece) / 0.06 * 12.0 / (12.0 + far);
            if best.is_none_or(|k| worth > k.1) {
                best = Some((s, worth));
            }
        }
        best
    }
}
