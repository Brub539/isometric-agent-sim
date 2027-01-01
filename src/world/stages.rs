//! What a village takes on at its stage of growth (constants/stages.rs): homes that stand close together are one place,
//! and as many grown people as live there make its stage. At its limit a place begins nothing more of that kind. Of
//! its beds it keeps up those nearest to its homes and lets the others go wild. What stands is finished and mended as
//! ever, ripe grain is cut wherever it stands, and nobody is told what to do instead.

use crate::constants::*;
use crate::simulation::World;
use std::collections::HashMap;

const NOWHERE: u16 = u16::MAX;

/// What stands in each place, and which place each tile belongs to.
#[derive(Clone, Default)]
pub struct Places {
    pub on: bool,
    pub most: [[u16; STAGE_KINDS]; N_STAGES],
    /// How many grown people live in each place, and how many of each kind it has. Beds are counted one by one.
    pub grown: Vec<usize>,
    pub has: Vec<[usize; STAGE_KINDS]>,
    of_tile: Vec<u16>,
    /// The village that most of those who live in a place belong to, and how many homes each village has.
    village: Vec<Option<usize>>,
    pub homes_of: Vec<usize>,
    /// Beds that a place keeps up.
    kept: Vec<bool>,
}

/// The table, for trials with so many times as much of a kind at every stage in TAKES="kind:times kind:times".
pub fn usual_most() -> [[u16; STAGE_KINDS]; N_STAGES] {
    let mut all = PLACE_STAGES.map(|s| s.most);
    let told = std::env::var("TAKES").unwrap_or_default();
    for (kind, times) in told.split(' ').filter_map(|v| v.split_once(':')) {
        if let (Ok(kind), Ok(times)) = (kind.parse::<usize>(), times.parse::<f64>()) {
            all.iter_mut().for_each(|most| most[kind] = (most[kind] as f64 * times).round() as u16);
        }
    }
    all
}

/// The stage of a place in which so many grown people live.
pub fn stage_of(grown: usize) -> usize {
    PLACE_STAGES.iter().rposition(|s| grown >= s.from).unwrap_or(0)
}

impl Places {
    pub fn new(on: bool) -> Self {
        Places { on, most: usual_most(), ..Places::default() }
    }

    /// The most of a kind that place p can have. Fields are counted in beds.
    fn most(&self, p: usize, kind: usize) -> usize {
        let most = self.most[stage_of(self.grown[p])][kind] as usize;
        most * if kind == OF_FIELDS { BEDS_OF_A_FIELD } else { 1 }
    }

    /// The place that tile t belongs to.
    pub fn at(&self, t: usize) -> Option<usize> {
        self.of_tile.get(t).filter(|&&p| p != NOWHERE).map(|&p| p as usize)
    }

    /// The village that most of those belong to who live around tile t.
    pub fn village_at(&self, t: usize) -> Option<usize> {
        self.at(t).and_then(|p| self.village[p])
    }
}

impl World {
    /// Has the place around tile t as many of this kind as it takes on at its stage?
    pub fn takes_no_more(&self, kind: usize, t: usize) -> bool {
        let full = |p: usize| self.places.has[p][kind] >= self.places.most(p, kind);
        // How many homes a village can have hangs on its center.
        let by_center = kind == OF_HOMES && self.has_centers && self.governed_by(t).is_some();
        let by_stage = kind < STAGE_KINDS && !by_center;
        by_stage && self.places.on && self.places.at(t).is_some_and(full)
    }

    /// Is tile t a bed that its place keeps up, or could it become one?
    pub fn keeps_bed(&self, t: usize) -> bool {
        !self.places.on
            || self.places.at(t).is_none()
            || if self.is_field(t) {
                self.places.kept[t]
            } else {
                !self.takes_no_more(OF_FIELDS, t)
            }
    }

    /// Is there anything left to do for whoever would look after the field on tile t? Where a place has all the beds that
    /// it takes on, and they are well looked after, there isn't.
    pub(crate) fn field_wants_hands(&self, t: usize) -> bool {
        if !self.takes_no_more(OF_FIELDS, t) {
            return true;
        }
        let bed = self.field_place(t);
        self.keeps_bed(bed)
            && self.fields_around(bed).into_iter().any(|n| self.is_field(n) && self.wants_care(n))
    }

    /// Something of this kind was begun on tile t.
    pub(crate) fn one_more(&mut self, kind: usize, t: usize) {
        if let Some(p) = self.places.at(t).filter(|_| self.places.on) {
            self.places.has[p][kind] += 1;
            if kind == OF_FIELDS {
                self.places.kept[t] = true;
            }
        }
    }

    /// Looks at what stands where.
    pub(crate) fn count_what_stands(&mut self) {
        if !(self.places.on || self.has_centers) || self.tick % COUNTED_EVERY != 0 && !self.places.of_tile.is_empty() {
            return;
        }
        let place = |h: usize| self.map.grid.place(self.homes.tile[h] as usize);
        let lived: Vec<usize> = (0..self.homes.len())
            .filter(|&h| self.homes.strength[h] > 0.0)
            .filter(|&h| self.homes.village[h] < 0 && self.core_kind(h).is_none())
            .collect();
        // Homes close to each other are one place.
        let mut of_home = vec![usize::MAX; lived.len()];
        let mut places = 0;
        for first in 0..lived.len() {
            if of_home[first] != usize::MAX {
                continue;
            }
            of_home[first] = places;
            let mut next = vec![first];
            while let Some(a) = next.pop() {
                let (x, y) = place(lived[a]);
                for b in 0..lived.len() {
                    let (u, v) = place(lived[b]);
                    if of_home[b] == usize::MAX && (x - u).abs().max((y - v).abs()) <= ONE_PLACE {
                        of_home[b] = places;
                        next.push(b);
                    }
                }
            }
            places += 1;
        }
        let tiles = self.map.kind.len();
        let (mut of_tile, mut far) = (vec![NOWHERE; tiles], vec![i32::MAX; tiles]);
        for (k, &h) in lived.iter().enumerate() {
            let (x, y) = place(h);
            for (a, b) in (-AROUND_HOMES..=AROUND_HOMES)
                .flat_map(|b| (-AROUND_HOMES..=AROUND_HOMES).map(move |a| (a, b)))
            {
                let Some(t) = self.map.grid.tile(x + a, y + b) else { continue };
                if a * a + b * b < far[t] {
                    (far[t], of_tile[t]) = (a * a + b * b, of_home[k] as u16);
                }
            }
        }
        let at = |t: usize| of_tile.get(t).filter(|&&p| p != NOWHERE).map(|&p| p as usize);
        let (mut grown, mut has) = (vec![0; places], vec![[0; STAGE_KINDS]; places]);
        let a = &self.agents;
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT) {
            if let Some(p) = usize::try_from(a.home[i]).ok().and_then(at) {
                grown[p] += 1;
            }
        }
        for h in 0..self.homes.len() {
            if self.homes.strength[h] <= 0.0 {
                continue;
            }
            let Some(p) = at(self.homes.tile[h] as usize) else { continue };
            if let Some(k) = self.core_kind(h) {
                if k >= ALONE {
                    continue;
                }
                has[p][OF_CORES + k] += 1;
            } else if self.homes.village[h] < 0 {
                has[p][OF_HOMES] += 1;
                has[p][OF_BEGUN_HOMES] += (self.homes.strength[h] < HUT) as usize;
            }
        }
        for k in (0..self.works.len())
            .filter(|&k| !self.works.gate[k] && self.works.wood[k] + self.works.stone[k] > 0.0)
        {
            if let Some(p) = at(self.works.tile[k] as usize) {
                has[p][OF_WALLS] += 1;
            }
        }
        for pen in self.pens.iter().filter(|p| p.house >= 0) {
            if let Some(p) = at(pen.gate) {
                has[p][OF_PENS] += 1;
            }
        }
        // Whole quarters of fields stay or go, so that what goes wild is land for something else: the nearest stay.
        let beds: Vec<usize> =
            (0..tiles).filter(|&t| of_tile[t] != NOWHERE && self.is_field(t)).collect();
        let mut nearest: HashMap<(u16, i32, i32), i32> = HashMap::new();
        let quarter = |t: usize| {
            let (x, y) = self.map.grid.place(t);
            (of_tile[t], x.div_euclid(BLOCK_WIDE), y.div_euclid(BLOCK_DEEP))
        };
        for &t in &beds {
            let least = nearest.entry(quarter(t)).or_insert(i32::MAX);
            *least = far[t].min(*least);
        }
        let mut beds: Vec<_> = beds
            .iter()
            .map(|&t| (of_tile[t], nearest[&quarter(t)], quarter(t), far[t], t))
            .collect();
        beds.sort_unstable();
        let mut kept = vec![false; tiles];
        (self.places.grown, self.places.of_tile) = (grown, of_tile);
        for (p, .., t) in beds {
            let n = &mut has[p as usize][OF_FIELDS];
            *n += 1;
            kept[t] = *n <= self.places.most(p as usize, OF_FIELDS);
        }
        (self.places.has, self.places.kept) = (has, kept);
        self.count_homes_of_villages(&lived);
    }

    /// Which village each place belongs to: that of most who live there.
    fn count_homes_of_villages(&mut self, lived: &[usize]) {
        if !self.has_centers {
            return;
        }
        let mut live = vec![vec![0; self.villages.len()]; self.places.grown.len()];
        let a = &self.agents;
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.village[i] >= 0) {
            if let Some(p) = usize::try_from(a.home[i]).ok().and_then(|t| self.places.at(t)) {
                if let Some(n) = live[p].get_mut(a.village[i] as usize) {
                    *n += 1;
                }
            }
        }
        let most = |n: &Vec<i32>| (0..n.len()).filter(|&v| n[v] > 0).max_by_key(|&v| (n[v], std::cmp::Reverse(v)));
        self.places.village = live.iter().map(most).collect();
        let mut homes = vec![0; self.villages.len()];
        for &h in lived {
            if let Some(v) = self.governed_by(self.homes.tile[h] as usize) {
                homes[v] += 1;
            }
        }
        self.places.homes_of = homes;
    }

    /// Changes the most of a kind at a stage on a running island. False if there is no such line.
    pub fn set_most(&mut self, stage: usize, kind: usize, most: u16) -> bool {
        if stage >= N_STAGES || kind >= STAGE_KINDS {
            return false;
        }
        self.places.most[stage][kind] = most;
        true
    }

    /// Switches these limits off or on again.
    pub fn set_stages(&mut self, on: bool) {
        self.places = Places { on, most: self.places.most, ..Places::default() };
    }
}
