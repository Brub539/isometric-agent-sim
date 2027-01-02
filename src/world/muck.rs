//! What goes back to the ground. People and their animals live on what grows, and most of what it took out of the soil comes
//! out of them again. By every home that lies on a heap, and whoever works a field can carry it there. Here is also how far
//! each tile is from water, for whoever would water a bed.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// What somebody has eaten goes onto the heap by its home, now and then, when it is there.
    pub(crate) fn heap_up_muck(&mut self) {
        if !self.dungs || self.tick % HEAPS_EVERY != 0 {
            return;
        }
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 || self.agents.waste[i] < A_SHOVELFUL {
                continue;
            }
            let Ok(home) = usize::try_from(self.agents.home[i]) else { continue };
            if self.home_on(home).is_none() || self.gap_to(i, home) > AT_HOME {
                continue;
            }
            if let Some(t) = self.heap_by(home) {
                let some = std::mem::take(&mut self.agents.waste[i]);
                self.tiles.dung[t] += some;
                self.ledger[16] += some;
            }
        }
    }

    /// The tile by home t for its heap: where the largest already lies, else the nearest that is free, and never by water
    /// that people drink.
    pub fn heap_by(&self, home: usize) -> Option<usize> {
        let free = |n: usize| {
            self.map.kind[n] > FRESH
                && self.home_on(n).is_none()
                && self.site_on(n).is_none()
                && self.work_on(n).is_none()
                && !self.is_field(n)
                && !self.in_lane(n)
                && !self.before_a_door(n)
                && self.water_from(n) > HEAP_FROM_WATER as u8
        };
        let lies = |n: usize| self.tiles.dung[n] >= A_SHOVELFUL && free(n);
        self.nearest_around(home, HEAP_WITHIN, lies).or_else(|| self.nearest_around(home, HEAP_WITHIN, free))
    }

    /// Tiles from t to fresh water, as far as anybody cares.
    #[inline]
    pub fn water_from(&self, t: usize) -> u8 {
        self.to_water.get(t).copied().unwrap_or(u8::MAX)
    }

    /// Finds out again how far each tile is from water.
    pub(crate) fn find_water(&mut self) {
        if !(self.dungs || self.waters_beds) || self.tick % FINDS_WATER_EVERY != 0 && !self.to_water.is_empty() {
            return;
        }
        let tiles = self.map.kind.len();
        self.to_water.clear();
        self.to_water.resize(tiles, u8::MAX);
        let wet = |&t: &usize| self.map.kind[t] == FRESH && self.tiles.wet[t];
        let mut edge: Vec<usize> = (0..tiles).filter(wet).collect();
        edge.iter().for_each(|&t| self.to_water[t] = 0);
        for far in 1..=WATER_FOR_BEDS {
            let mut next = vec![];
            for &t in &edge {
                self.map.grid.sides(t, |n| {
                    if self.to_water[n] == u8::MAX {
                        self.to_water[n] = far;
                        next.push(n);
                    }
                });
            }
            edge = next;
        }
    }

    /// Does the bed on tile t lack water more than anything, with some to be had?
    pub fn bed_thirsts(&self, t: usize) -> bool {
        self.waters_beds
            && self.tiles.moist[t] < DRY_BED
            && self.tiles.moist[t] + WATER_LACKS < self.tiles.rich[t]
            && self.water_from(t) <= WATER_FOR_BEDS
            && self.feeds_beds(self.places.village_at(t), WATER_WAY)
            && (self.tick % YEAR) as f64 <= RIPE_FROM * YEAR as f64
            && self.growing_warmth(t) > 0.1
    }

    /// Does this village, or people without one, do this for its fields? It is for villages that have opened it, and for everybody where
    /// nobody has to choose.
    pub fn feeds_beds(&self, village: Option<usize>, way: usize) -> bool {
        !self.has_planners || !self.locks || village.is_some_and(|v| self.villages.ways[v] >> way & 1 == 1)
    }

    /// The bed nearest to the store of village v that lacks care, water or dung, and where nobody is at work for it yet.
    pub(super) fn bed_in_need(&self, v: usize, board: &[usize]) -> Option<usize> {
        let covered = !self.tends_now();
        if covered && self.covers.is_empty() {
            return None;
        }
        let taken: Vec<usize> = board.iter().filter(|&&k| self.jobs.goal[k] == TEND).map(|&k| self.jobs.tile[k] as usize).collect();
        let free = |t: usize| !taken.iter().any(|&n| self.apart(n, t) <= 9);
        self.nearest_around(self.villages.tile[v] as usize, DITCH_AROUND, |t| self.is_field(t) && (!covered || self.tiles.shelter[t] >= 1.0) && self.wants_care(t) && self.home_on(t).is_none() && free(t))
    }

    /// Is way k there at all? Trials turn off what feeds a field one by one.
    pub(super) fn is_there(&self, k: usize) -> bool {
        match k {
            DUNG_WAY => self.dungs,
            WATER_WAY => self.waters_beds,
            DITCH_WAY => self.digs_ditches,
            POTS_WAY => self.pots,
            HEALER_WAY | HERBS_WAY => self.healers,
            COVER_WAY => self.covers_beds,
            _ => true,
        }
    }
}
