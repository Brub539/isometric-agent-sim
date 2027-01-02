//! How a village moves from one stage to the next (constants/rise.rs): with enough grown people, a hall with enough rooms, and a share
//! of its places for upgrades filled. What it has reached it keeps when a few people die or its hall burns, and what it has opened it keeps for
//! good. Nobody is told to do anything for it: a village that has the people for the next stage and lacks a room adds one sooner.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// What a village still lacks for its next stage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lacks {
    pub grown: i32,
    /// Rooms of its center, the hall counted as one, and how many of them have to be of stone yet.
    pub rooms: i32,
    pub stone: i32,
    /// Upgrades that it has to have yet: ways that run or rooms that stand.
    pub ways: i32,
}

impl Lacks {
    pub fn nothing(&self) -> bool {
        *self == Lacks::default()
    }
}

/// The table as it is proposed.
pub fn usual_asks() -> [[f64; N_ASKS]; N_STAGES] {
    std::array::from_fn(|s| GROWTH_STAGES[s].asks)
}

impl World {
    /// Do villages rise by what they have done? Without that everything is open at every size.
    pub fn by_stages(&self) -> bool {
        self.has_stages && self.has_centers
    }

    /// May village v choose way k of OPENINGS at its stage?
    pub fn opens_way(&self, v: usize, k: usize) -> bool {
        !self.by_stages() || OPENINGS[k].free || self.opened_by(v).any(|s| s.ways.contains(&k))
    }

    /// May it add this room to its center?
    pub fn opens_room(&self, v: usize, kind: u8) -> bool {
        !self.by_stages() || kind == HALL || self.opened_by(v).any(|s| s.rooms.contains(&kind))
    }

    fn opened_by(&self, v: usize) -> impl Iterator<Item = &'static Rise> {
        GROWTH_STAGES.iter().take(self.villages.stage[v] as usize + 1)
    }

    /// How many of all that is open to village v it could have, and how many of those it has: a way that runs and a room that stands.
    /// What needs ore, caves, cattle or stone that nobody there knows of counts for nothing, so no village waits for it in vain.
    pub fn has_of_open(&self, v: usize) -> (i32, i32) {
        let center = self.hall_of(v).and_then(|h| self.center_at(h).map(|c| (h, c)));
        let (mut all, mut has) = (0, 0);
        for stage in self.opened_by(v) {
            for &kind in stage.rooms {
                let stands = center.is_some_and(|(_, c)| c.has(kind));
                let could = stands
                    || center.is_none()
                    || center.is_some_and(|(h, _)| self.part_fits(h, kind).is_some())
                    || self.begun_kind(v) == Some(kind);
                (all, has) = (all + could as i32, has + stands as i32);
            }
            if !(self.has_planners && self.locks) {
                continue;
            }
            let there = |k: usize| self.is_there(k) && (k != HERBS_WAY || self.has_way(v, HEALER_WAY));
            for &k in stage.ways.iter().filter(|&&k| there(k)) {
                let open = self.villages.ways[v] >> k & 1 == 1;
                let runs = open && self.villages.plan[v] != k as i32;
                let could = open || self.knows_of_place(v, k);
                (all, has) = (all + could as i32, has + runs as i32);
            }
        }
        (all, has)
    }

    fn begun_kind(&self, v: usize) -> Option<u8> {
        self.hall_of(v).and_then(|h| self.begun_part(h)).map(|p| p.kind)
    }

    /// Does one of those who plan for village v know of what way k needs?
    fn knows_of_place(&self, v: usize, k: usize) -> bool {
        self.villages.seats[v]
            .iter()
            .filter_map(|&uid| self.row_of(uid))
            .any(|i| self.knows_a_place(i, v, k) > 0.0)
    }

    /// What village v lacks for its next stage, or nothing where there is none.
    pub fn lacks_for_next(&self, v: usize) -> Option<Lacks> {
        let asks = self.stage_asks.get(self.villages.stage[v] as usize + 1)?;
        let (mut rooms, mut stone) = (0, 0);
        if let Some(c) = self.hall_of(v).and_then(|h| self.center_at(h)) {
            rooms = c.stands().count() as i32;
            stone = c.stands().filter(|p| p.made == OF_STONE).count() as i32;
        }
        let (all, has) = self.has_of_open(v);
        let short = |of: f64, is: i32| (of.ceil() as i32 - is).max(0);
        let places = GROWTH_STAGES[self.villages.stage[v] as usize].places;
        Some(Lacks {
            grown: short(asks[ASKS_GROWN], self.villages.grown[v]),
            rooms: short(asks[ASKS_ROOMS], rooms),
            stone: short(asks[ASKS_STONE], stone),
            // Never more than it can have at all.
            ways: short(asks[ASKS_SHARE] / 100.0 * places.min(all) as f64, has),
        })
    }

    /// Does village v have the people for its next stage, but not the rooms? Then it adds one sooner.
    pub(super) fn waits_for_rooms(&self, v: usize) -> bool {
        self.by_stages() && self.lacks_for_next(v).is_some_and(|l| l.grown == 0 && l.rooms > 0)
    }

    /// The same for what has to be opened: rooms count as that too.
    pub(super) fn waits_for_upgrades(&self, v: usize) -> bool {
        self.by_stages()
            && self.lacks_for_next(v).is_some_and(|l| l.grown == 0 && (l.rooms > 0 || l.ways > 0))
    }

    /// Once a tick: who has what the next stage takes moves on, and who has far too few people left for its own falls back.
    pub(crate) fn move_on_or_fall_back(&mut self) {
        if !self.by_stages() || self.tick % RISES_EVERY != 0 {
            return;
        }
        for v in 0..self.villages.len() {
            if self.villages.number[v] < 0 {
                continue;
            }
            let stage = self.villages.stage[v];
            let (at, by) = (self.villages.tile[v] as usize, self.villages.planner[v]);
            if (self.villages.grown[v] as f64) < STAGE_KEPT_WITH * self.stage_asks[stage as usize][ASKS_GROWN] {
                if self.villages.few_since[v] < 0 {
                    self.villages.few_since[v] = self.tick;
                } else if self.tick - self.villages.few_since[v] >= STAGE_KEPT_FOR {
                    (self.villages.stage[v], self.villages.few_since[v]) = (stage - 1, self.tick);
                    self.note(Kind::FellBack, by, stage - 1, at);
                }
                continue;
            }
            self.villages.few_since[v] = -1;
            if self.lacks_for_next(v).is_some_and(|l| l.nothing()) {
                self.villages.stage[v] = stage + 1;
                self.note(Kind::MovedOn, by, stage + 1, at);
            }
            let l = self.lacks_for_next(v).unwrap_or_default();
            self.villages.lacks[v] = [l.grown, l.rooms, l.stone, l.ways];
        }
    }

    /// Changes what a stage asks for on a running island. False if there is no such line.
    pub fn set_ask(&mut self, stage: usize, what: usize, much: f64) -> bool {
        if stage == 0 || stage >= N_STAGES || what >= N_ASKS || !(0.0..=999.0).contains(&much) {
            return false;
        }
        self.stage_asks[stage][what] = much;
        true
    }
}
