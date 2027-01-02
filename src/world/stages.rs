//! What a village takes on: homes that stand close together are one place, and the places whose people belong to one village share its
//! limits. Those grow with what the village has unlocked (constants/earned.rs). At its limit it begins nothing more of that kind. What
//! stands is finished and mended as ever, ripe grain is cut wherever it stands, and nobody is told what to do instead. Only fields
//! beyond the ceiling go wild, those furthest from the homes first.

use crate::constants::*;
use crate::simulation::World;
use std::collections::HashMap;

const NOWHERE: u16 = u16::MAX;

/// The limits of constants/earned.rs: for each kind what it starts with, what each upgrade adds, and its ceiling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Earned {
    pub start: u16,
    pub adds: [u16; N_UPGRADES],
    pub most: u16,
}

/// The table as it is proposed. Trials change it with EARNS="kind:upgrade:number ...", where N_UPGRADES stands for the start and one
/// more for the ceiling.
pub fn usual_limits() -> [Earned; STAGE_KINDS] {
    limits_with(std::env::var("FIELDS").map_or(true, |v| v != "0"))
}

/// The same for an island that farms better, or as before.
pub fn limits_with(better_farming: bool) -> [Earned; STAGE_KINDS] {
    let mut all: [Earned; STAGE_KINDS] = std::array::from_fn(|kind| {
        let before = kind == OF_FIELDS && !better_farming;
        let limit = if before { &FIELDS_BEFORE } else { &EARNED_LIMITS[kind] };
        let mut e = Earned { start: limit.start, most: limit.most, ..Earned::default() };
        limit.by.iter().for_each(|&(upgrade, more)| e.adds[upgrade] = more);
        e
    });
    for told in std::env::var("EARNS").unwrap_or_default().split(' ') {
        let n: Vec<usize> = told.split(':').filter_map(|v| v.parse().ok()).collect();
        if let [kind, what, much] = n[..] {
            change(&mut all, kind, what, much as u16);
        }
    }
    all
}

fn change(all: &mut [Earned; STAGE_KINDS], kind: usize, what: usize, much: u16) -> bool {
    let Some(limit) = all.get_mut(kind) else { return false };
    match what {
        N_UPGRADES => limit.start = much,
        what if what == N_UPGRADES + 1 => limit.most = much,
        what if what < N_UPGRADES => limit.adds[what] = much,
        _ => return false,
    }
    true
}

/// What stands in each place, and which place each tile belongs to.
#[derive(Clone, Default)]
pub struct Places {
    pub on: bool,
    pub most: [[u16; STAGE_KINDS]; N_STAGES],
    /// Limits grow by upgrades (constants/earned.rs), and no more by how many people there are.
    pub earned: bool,
    pub limits: [Earned; STAGE_KINDS],
    /// How many of each kind a village has in all its places.
    pub of_village: Vec<[usize; STAGE_KINDS]>,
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

/// Fields are counted in beds.
fn times(kind: usize) -> usize {
    if kind == OF_FIELDS {
        BEDS_OF_A_FIELD
    } else {
        1
    }
}

impl Places {
    pub fn new(on: bool) -> Self {
        let earned = std::env::var("EARNED").map_or(true, |v| v != "0");
        Places { on, most: usual_most(), earned, limits: usual_limits(), ..Places::default() }
    }

    /// The most of a kind that place p can have. Fields are counted in beds.
    fn most(&self, p: usize, kind: usize) -> usize {
        self.most[stage_of(self.grown[p])][kind] as usize * times(kind)
    }

    /// The place that tile t belongs to.
    pub fn at(&self, t: usize) -> Option<usize> {
        self.of_tile.get(t).filter(|&&p| p != NOWHERE).map(|&p| p as usize)
    }

    /// The village that most of those who live in place p belong to.
    pub fn village_of(&self, p: usize) -> Option<usize> {
        self.village.get(p).copied().flatten()
    }

    /// The village that most of those belong to who live around tile t.
    pub fn village_at(&self, t: usize) -> Option<usize> {
        self.at(t).and_then(|p| self.village[p])
    }
}

impl World {
    /// How many of this kind a village may have by what it has unlocked, or people who have none. Homes hang on the center, see
    /// `homes_allowed`.
    pub fn limit_of(&self, village: Option<usize>, kind: usize) -> usize {
        let limit = &self.places.limits[kind];
        let more: usize = village.map_or(0, |v| {
            let adds = limit.adds.iter().enumerate().filter(|a| *a.1 > 0);
            // A core building is begun with the way itself, and everything else waits until that runs.
            let has = |k: usize| self.has_upgrade(v, k) || kind >= OF_CORES && k < N_OPENINGS && self.has_way(v, k);
            adds.filter(|&(k, _)| has(k)).map(|a| *a.1 as usize).sum()
        });
        (limit.start as usize + more).min(limit.most as usize)
    }

    /// Does village v have this upgrade? A way counts from when it runs, and still does when its building falls. Without planners all of
    /// them are free.
    pub fn has_upgrade(&self, v: usize, k: usize) -> bool {
        if k < N_OPENINGS {
            return self.has_way(v, k) && self.villages.plan[v] != k as i32;
        }
        self.has_part(v, (k - N_OPENINGS) as u8)
    }

    /// Has the place around tile t as many of this kind as it takes on at its stage?
    pub fn takes_no_more(&self, kind: usize, t: usize) -> bool {
        let full = |p: usize| {
            if !self.places.earned {
                return self.places.has[p][kind] >= self.places.most(p, kind);
            }
            let village = self.places.village_of(p).filter(|&v| self.villages.number[v] >= 0);
            let has = village.map_or(&self.places.has[p], |v| &self.places.of_village[v]);
            has[kind] >= self.limit_of(village, kind) * times(kind)
        };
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
            if let Some(of) = self.places.village_of(p).and_then(|v| self.places.of_village.get_mut(v)) {
                of[kind] += 1;
            }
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
            .filter(|&k| !self.works.gate[k] && self.works.wood[k] + self.works.stone[k] > 0.0 && self.ring_on(self.works.tile[k] as usize) == NO_RING)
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
            // Progress lowers no limit, so what stands is kept, but for what passes the ceiling.
            let most = if self.places.earned {
                self.places.limits[OF_FIELDS].most as usize * times(OF_FIELDS)
            } else {
                self.places.most(p as usize, OF_FIELDS)
            };
            kept[t] = *n <= most;
        }
        (self.places.has, self.places.kept) = (has, kept);
        self.count_homes_of_villages(&lived);
    }

    /// Which village each place belongs to: that of most who live there.
    fn count_homes_of_villages(&mut self, lived: &[usize]) {
        if !(self.has_centers || self.places.earned) {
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
        let mut all = vec![[0; STAGE_KINDS]; self.villages.len()];
        for (p, has) in self.places.has.iter().enumerate() {
            if let Some(v) = self.places.village[p] {
                (0..STAGE_KINDS).for_each(|kind| all[v][kind] += has[kind]);
            }
        }
        self.places.of_village = all;
        let mut homes = vec![0; self.villages.len()];
        for &h in lived {
            if let Some(v) = self.governed_by(self.homes.tile[h] as usize) {
                homes[v] += 1;
            }
        }
        self.places.homes_of = homes;
        for v in 0..self.villages.len() {
            self.villages.has[v] = self.places.of_village[v].map(|n| n as i32);
            self.villages.may_have[v] = std::array::from_fn(|kind| match kind {
                OF_HOMES if self.has_centers => self.homes_allowed(v) as i32,
                _ => self.limit_of(Some(v), kind) as i32,
            });
            if self.has_centers {
                self.villages.has[v][OF_HOMES] = self.places.homes_of[v] as i32;
            }
        }
    }

    /// Changes the most of a kind at a stage on a running island. False if there is no such line.
    pub fn set_most(&mut self, stage: usize, kind: usize, most: u16) -> bool {
        if stage >= N_STAGES || kind >= STAGE_KINDS {
            return false;
        }
        self.places.most[stage][kind] = most;
        true
    }

    /// Changes a number of constants/earned.rs on a running island: what an upgrade adds to this kind, the start (N_UPGRADES) or the
    /// ceiling (one more). False if there is no such line.
    pub fn set_earned(&mut self, kind: usize, what: usize, much: u16) -> bool {
        change(&mut self.places.limits, kind, what, much)
    }

    /// Switches these limits off or on again.
    pub fn set_stages(&mut self, on: bool) {
        let p = &self.places;
        self.places = Places { on, most: p.most, earned: p.earned, limits: p.limits, ..Places::default() };
    }
}
