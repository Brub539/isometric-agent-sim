//! How a village moves from one stage to the next (constants/rise.rs): with enough grown people, a hall with enough rooms, and enough
//! steps that it has taken. What it has reached it keeps, when people die and when its hall burns. Nobody is told to do anything
//! for it: a village that has the people for the next stage and lacks a room adds one sooner.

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
    /// Upgrades that it has to have yet: ways that run and rooms that stand.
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
        self.has_stages
    }

    /// May village v choose way k of OPENINGS at its stage?
    pub fn opens_way(&self, v: usize, k: usize) -> bool {
        !self.by_stages() || OPENINGS[k].free || OPENINGS[k].from as i32 <= self.villages.stage[v]
    }

    /// May it add this room to its center?
    pub fn opens_room(&self, v: usize, kind: u8) -> bool {
        (0..N_OPENINGS).find(|&k| OPENINGS[k].part == Some(kind)).is_none_or(|k| self.opens_way(v, k))
    }

    /// How many steps village v has taken: ways that run, and rooms that stand.
    pub fn steps_had(&self, v: usize) -> usize {
        let counts = |&k: &usize| {
            let way = &OPENINGS[k];
            match way.part {
                Some(part) => self.has_part(v, part),
                None => self.has_planners && self.locks && !way.free && way.makes.is_none() && self.has_upgrade(v, k),
            }
        };
        (0..N_OPENINGS).filter(counts).count()
    }

    /// What village v lacks for its next stage, or nothing where there is none.
    pub fn lacks_for_next(&self, v: usize) -> Option<Lacks> {
        let asks = self.stage_asks.get(self.villages.stage[v].max(0) as usize + 1)?;
        let (mut rooms, mut stone) = (0, 0);
        if let Some(c) = self.hall_of(v).and_then(|h| self.center_at(h)) {
            rooms = c.stands().count() as i32;
            stone = c.stands().filter(|p| p.made == OF_STONE).count() as i32;
        }
        let short = |of: f64, is: i32| (of.ceil() as i32 - is).max(0);
        Some(Lacks {
            grown: short(asks[ASKS_GROWN], self.villages.grown[v]),
            // Where there are no centers, nobody lacks a room.
            rooms: if self.has_centers { short(asks[ASKS_ROOMS], rooms) } else { 0 },
            stone: if self.has_centers { short(asks[ASKS_STONE], stone) } else { 0 },
            ways: short(asks[ASKS_STEPS], self.steps_had(v) as i32),
        })
    }

    /// Does village v have the people for its next stage, but not the rooms? Then it adds one sooner.
    pub(super) fn waits_for_rooms(&self, v: usize) -> bool {
        self.by_stages() && self.lacks_for_next(v).is_some_and(|l| l.grown == 0 && l.rooms > 0)
    }

    /// The same for what has to be opened: rooms count as that too.
    pub(super) fn waits_for_upgrades(&self, v: usize) -> bool {
        self.by_stages() && self.lacks_for_next(v).is_some_and(|l| l.grown == 0 && (l.rooms > 0 || l.ways > 0))
    }

    /// Once a tick: who has what the next stage takes moves on. What its center gives room for, it keeps too.
    pub(crate) fn move_on(&mut self) {
        if !self.by_stages() || self.tick % RISES_EVERY != 0 {
            return;
        }
        for v in (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).collect::<Vec<_>>() {
            self.grows_up(v);
        }
    }

    /// The same for village v.
    pub fn grows_up(&mut self, v: usize) {
        let stage = self.villages.stage[v].max(0);
        self.villages.stage[v] = stage;
        if self.by_stages() && self.lacks_for_next(v).is_some_and(|l| l.nothing()) {
            self.villages.stage[v] = stage + 1;
            let (at, by) = (self.villages.tile[v] as usize, self.villages.planner[v]);
            self.note(Kind::MovedOn, by, stage + 1, at);
        }
        if self.pays_for_steps() {
            self.villages.places[v] = self.villages.places[v].max(self.places_by_center(v) as i32);
        }
        let l = self.lacks_for_next(v).unwrap_or_default();
        self.villages.lacks[v] = [l.grown, l.rooms, l.stone, l.ways];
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
