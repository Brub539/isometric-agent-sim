//! Fields that are protected against the winter: a wall of stone around six beds, covers of wood and straw over them, and dung in the
//! ground that rots and warms it. What grows there does not rest and does not freeze, and when the grain is in it bears greens until
//! spring. Few villages get that far: it takes more stone and wood than any other building, and dung all winter.

use super::mines::Ware;
use crate::constants::*;
use crate::simulation::World;
use crate::world::plants::SOWN;

/// A field that a village covers, or has covered.
#[derive(Clone, Debug)]
pub struct Cover {
    pub village: i32,
    pub beds: Vec<u32>,
    /// Loads of wood and of stone that are in it.
    pub has: [f64; 2],
    /// It is finished, and keeps the winter off.
    pub sound: bool,
}

impl Cover {
    /// What it lacks of each, in loads.
    pub fn lacks(&self) -> [f64; 2] {
        [0, 1].map(|k| (COVER_TAKES[k] - self.has[k]).max(0.0))
    }

    fn lacks_work(&self) -> bool {
        if self.sound { self.has[0] < COVERS_MENDED * COVER_TAKES[0] } else { self.lacks().iter().any(|&l| l > 1e-6) }
    }

    pub fn share(&self) -> f64 {
        self.has.iter().sum::<f64>() / COVER_TAKES.iter().sum::<f64>()
    }
}

impl World {
    /// Once a tick: villages choose which field to cover, and covers wear out.
    pub(crate) fn see_to_covers(&mut self) {
        if !self.covers_beds || self.tick % HEAPS_EVERY != 0 {
            return;
        }
        for k in 0..self.covers.len() {
            let c = &self.covers[k];
            // What nobody works any more is a field no longer, and its stones go elsewhere.
            let beds = c.beds.iter().filter(|&&t| self.is_field(t as usize) && self.home_on(t as usize).is_none()).count();
            let lives = usize::try_from(c.village).is_ok_and(|v| v < self.villages.len() && self.villages.number[v] >= 0);
            let c = &mut self.covers[k];
            c.has[0] *= 1.0 - HEAPS_EVERY as f64 / COVERS_LAST;
            if c.sound && c.has[0] < COVERS_TORN * COVER_TAKES[0] {
                c.sound = false;
            }
            if 2 * beds < c.beds.len() || !lives {
                c.village = -1;
            }
        }
        for c in self.covers.iter().filter(|c| c.village < 0) {
            c.beds.iter().for_each(|&t| self.tiles.shelter[t as usize] = 0.0);
        }
        self.covers.retain(|c| c.village >= 0);
        for k in 0..self.covers.len() {
            self.show_cover(k);
            self.sows_greens(k);
        }
        if self.tick % DITCHES_EVERY != 0 {
            return;
        }
        for v in 0..self.villages.len() {
            let own = |c: &&Cover| c.village == v as i32;
            let (all, open) = (self.covers.iter().filter(own).count(), self.covers.iter().filter(own).any(|c| !c.sound));
            if self.villages.number[v] < 0 || all >= COVERED_FIELDS || open || !self.has_way(v, COVER_WAY) {
                continue;
            }
            if let Some(beds) = self.best_to_cover(self.villages.tile[v] as usize) {
                self.covers.push(Cover { village: v as i32, beds, has: [0.0; 2], sound: false });
            }
        }
    }

    /// The field around tile `at` with the best soil that lies near.
    pub fn best_to_cover(&self, at: usize) -> Option<Vec<u32>> {
        let (x, y) = self.map.grid.place(at);
        let around = (-COVERS_WITHIN..=COVERS_WITHIN).flat_map(|b| (-COVERS_WITHIN..=COVERS_WITHIN).map(move |a| (a, b)));
        let mut best: Option<(f64, Vec<u32>)> = None;
        for (a, b) in around {
            let good = |t: usize| self.is_field(t) && self.keeps_bed(t) && self.tiles.plant_at[t] >= 0 && self.tiles.shelter[t] <= 0.0;
            let Some(t) = self.map.grid.tile(x + a, y + b).filter(|&t| good(t)) else { continue };
            let beds: Vec<u32> = self.block_of_field(t).filter(|&n| good(n)).map(|n| n as u32).collect();
            if beds.first() != Some(&(t as u32)) || beds.len() < 4 {
                continue;
            }
            let soil: f64 = beds.iter().map(|&n| self.tiles.rich[n as usize].min(self.tiles.moist[n as usize])).sum();
            let worth = soil - 0.1 * ((a * a + b * b) as f64).sqrt();
            if best.as_ref().is_none_or(|b| worth > b.0) {
                best = Some((worth, beds));
            }
        }
        best.map(|b| b.1)
    }

    /// The cover that tile t belongs to.
    pub fn cover_at(&self, t: usize) -> Option<usize> {
        self.covers.iter().position(|c| c.beds.contains(&(t as u32)))
    }

    /// The beds at which village v wants somebody to work on a cover now.
    pub(crate) fn cover_work(&self, v: usize) -> Vec<usize> {
        let open = self.covers.iter().filter(|c| c.village == v as i32 && c.lacks_work());
        open.flat_map(|c| c.beds.iter().take(3).map(|&t| t as usize)).collect()
    }

    /// Is tile t part of a cover that lacks work?
    pub fn to_be_covered(&self, t: usize) -> Option<usize> {
        self.cover_at(t).filter(|&k| self.covers[k].lacks_work())
    }

    /// How much of the load of i cover k takes: wood or stone.
    pub(crate) fn brings_to_cover(&self, i: usize, k: usize) -> f64 {
        let [wood, stone] = self.covers[k].lacks();
        let room = match self.ware_of(i) {
            Some(Ware::Wood) => wood,
            Some(Ware::Stone) => stone,
            _ => 0.0,
        };
        room.min(self.agents.load[i])
    }

    /// Sets some of the load of i into cover k. Returns the energy it took.
    pub(super) fn raise_cover(&mut self, i: usize, k: usize) -> f64 {
        let rock = self.agents.rock[i];
        let trade = if rock { STONEWORK } else { WOODWORK };
        let pace = (1.0 + self.edge(i)) * self.pace_at(i, trade);
        self.practise(i, trade);
        let some = (pace / COVER_SET_IN).min(self.brings_to_cover(i, k));
        self.covers[k].has[rock as usize] += some;
        self.agents.load[i] -= some;
        if self.agents.load[i] < 1e-6 {
            (self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0);
        }
        self.agents.worked[i] = true;
        if self.covers[k].lacks().iter().all(|&l| l <= 1e-6) {
            self.covers[k].sound = true;
        }
        self.show_cover(k);
        WORK_COST
    }

    /// Notes on its tiles how far it is: 1 once it keeps the winter off.
    fn show_cover(&mut self, k: usize) {
        let c = &self.covers[k];
        let up = if c.sound { 1.0 } else { (0.98 * c.share()).max(0.01) };
        for j in 0..c.beds.len() {
            self.tiles.shelter[self.covers[k].beds[j] as usize] = up;
        }
    }

    /// Greens are sown where a bed under a cover lies bare and its ground is worked, with seed of what grows beside it.
    fn sows_greens(&mut self, k: usize) {
        let beds: Vec<usize> = self.covers[k].beds.iter().map(|&t| t as usize).collect();
        let Some(f) = beds.iter().find_map(|&t| usize::try_from(self.tiles.plant_at[t]).ok()).filter(|_| self.bears_greens(beds[0])) else { return };
        let seed = self.seed_of(f);
        for t in beds {
            if self.tiles.plant_at[t] < 0 && self.is_field(t) && self.vacant(t) {
                self.sprout(t, seed, SPROUT, SOWN);
            }
        }
    }

    /// How much of the winter is kept off what grows on tile t, from 0 to 1: all of it where a cover stands and dung warms the ground.
    #[inline]
    pub fn winter_kept_off(&self, t: usize) -> f64 {
        if self.tiles.shelter[t] < 1.0 {
            0.0
        } else if self.tiles.rich[t] >= COVER_HEATS_FROM {
            1.0
        } else {
            COLD_COVER_KEEPS
        }
    }

    /// Do greens grow on tile t in these days and no grain: under a cover, from harvest to spring?
    #[inline]
    pub fn bears_greens(&self, t: usize) -> bool {
        self.tiles.shelter[t] >= 1.0 && self.harvests && self.tick % YEAR >= (RIPE_TO * YEAR as f64) as i32
    }
}
