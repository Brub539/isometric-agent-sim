//! What somebody who looks after a field does before it weeds a bed: it brings dung to poor ground and water to dry ground.
//! Nobody sets out for that alone, and nobody is told to. Whoever has chosen to look after a field sees what a bed lacks.

use super::*;
use crate::world::mines::Ware;

impl World {
    /// The next step to have dung for the bed on tile `at`, or None if it needs none, there is none near, or i has it in its arms.
    pub(super) fn brings_dung(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.dungs || !self.feeds_beds(self.village_of(i), DUNG_WAY) {
            return None;
        }
        let load = self.dung_load(i);
        let has = self.agents.dung[i];
        let Ok(heap) = usize::try_from(self.agents.dung_at[i]) else {
            let poor = self.is_field(at) && self.tiles.plant_at[at] >= 0 && self.tiles.rich[at] + self.tiles.dung[at] < if self.tiles.shelter[at] >= 1.0 { COVER_SOIL } else { POOR_SOIL };
            if !poor || self.agents.goal_did[i] > 0 || has >= FORKFUL || self.tick < self.agents.no_dung[i] {
                return None;
            }
            let worth = |n: usize| self.tiles.dung[n] >= WORTH_A_LOAD && !self.is_field(n) && self.grows_for_others(i, n) <= 0.0;
            let Some(n) = self.nearest_around(at, DUNG_WITHIN, worth).filter(|&n| self.way(i, self.ground(i), n).is_some()) else {
                self.agents.no_dung[i] = self.tick + LOOKS_LATER;
                return None;
            };
            self.agents.dung_at[i] = n as i32;
            return self.brings_dung(i, at);
        };
        if has < A_GOOD_LOAD * load && self.finds_dung(i, heap) {
            self.now_does(i, CARRIES);
            return match self.go(i, heap) {
                None => {
                    // What it does for the bed is counted from when it is there.
                    self.agents.goal_did[i] = -1;
                    self.now_does(i, WORKS);
                    Some(Do::Act(TAKE))
                }
                Some(Do::Stuck) => self.has_dung(i),
                next => next,
            };
        }
        self.has_dung(i)
    }

    /// i has what it came for, or there is no more.
    fn has_dung(&mut self, i: usize) -> Option<Do> {
        self.agents.dung_at[i] = -1;
        self.agents.no_dung[i] = if self.agents.dung[i] < FORKFUL { self.tick + LOOKS_LATER } else { 0 };
        None
    }

    /// The next step to water the bed on tile `at`, or None if it is wet enough or there is no water or bucket to be had.
    pub(super) fn waters_bed(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.waters_beds || !self.has_buckets || self.tick < self.agents.no_water[i] || !self.bed_thirsts(at) {
            return None;
        }
        // By the water a handful is at hand all the time.
        if self.drinks_from(i, at).is_some() {
            return None;
        }
        let gives_up = |w: &mut Self| {
            w.agents.no_water[i] = w.tick + LOOKS_LATER;
            None
        };
        if self.agents.bucket[i] <= 0.0 && !self.could_have_bucket(i) {
            return gives_up(self);
        }
        for next in [self.fetch_bucket(i), self.fill_bucket(i, at, false)] {
            match next {
                Some(Do::Stuck) => return gives_up(self),
                Some(next) => return Some(next),
                None => {}
            }
        }
        self.now_does(i, CARRIES);
        if !self.can_throw_to(i, at) {
            match self.go(i, at) {
                Some(Do::Stuck) => return gives_up(self),
                Some(next) => return Some(next),
                None => {}
            }
        }
        self.now_does(i, WORKS);
        self.agents.goal_did[i] = -1;
        self.agents.pail_to[i] = at as i32;
        self.ledger[17] += self.agents.pail[i];
        if let Some(v) = self.village_of(i) {
            self.villages.watered[v] += 1.0;
        }
        Some(self.work(i, POUR))
    }
}

impl World {
    /// Digs on tile `at` of a ditch: a load of earth at a time, which goes beside it.
    pub(super) fn digs_ditch(&mut self, i: usize, at: usize) -> Do {
        if self.ware_of(i) == Some(Ware::Earth) && self.agents.load[i] >= 1.0 {
            self.ditch_deeper(at);
            let ditch: Vec<usize> = self.ditches.iter().flat_map(|d| d.tiles.iter().map(|&t| t as usize)).collect();
            return self.dump(i, &ditch);
        }
        if self.agents.goal_did[i] > 0 && self.agents.load[i] <= 0.0 && self.dug_just_now(at) || self.map.kind[at] == FRESH {
            return Do::Done;
        }
        self.dig_there(i, at).unwrap_or(Do::Stuck)
    }
}

impl World {
    /// Load after load for a cover against winter, wood before stone, until it stands.
    pub(super) fn raises_cover(&mut self, i: usize, at: usize, k: usize) -> Do {
        if self.to_be_covered(at).is_none() {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        // Whoever is paid for it is paid for each load.
        if self.agents.goal_did[i] > 0 && self.agents.job[i] >= 0 && self.ware_of(i).is_none() {
            return Do::Done;
        }
        let lacks = self.covers[k].lacks();
        let ware = match self.ware_of(i) {
            Some(Ware::Wood) if lacks[0] > 1e-6 => Ware::Wood,
            Some(Ware::Stone) if lacks[1] > 1e-6 => Ware::Stone,
            _ if lacks[0] > 1e-6 => Ware::Wood,
            _ => Ware::Stone,
        };
        let some = lacks[(ware == Ware::Stone) as usize];
        let brings = self.ware_of(i) == Some(ware) && (self.tile(i) == at || self.agents.load[i] >= some.min(1.0) - 1e-6);
        if !brings {
            return self.fetch(i, ware, some.clamp(0.02, 1.0)).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.work(i, BUILD)
    }
}
