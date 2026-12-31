//! Tall steps: what climbing and falling do to a body, and ladders, which lean between two blocks and get
//! anybody up and down who comes by.

use super::terrain::SIDES;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// A ladder leans on one side of the lower of two tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ladder {
    pub tile: u32,
    pub side: u8,
    /// How sound it is, from 0 to 1.
    pub sound: f32,
}

impl World {
    /// How long a climb takes i that takes a grown body with free hands so many ticks. Some are built for it.
    pub(super) fn climbing_ticks(&self, i: usize, from: usize, to: usize, ticks: f64) -> f64 {
        if !self.map.steep || self.map.ladder(from, to) {
            return ticks;
        }
        ticks * (0.4 + 0.6 * self.climbing(i))
    }

    /// Does i lose its hold in this tick of a climb? Tired, hurt, laden, young, in a storm or in the dark it does so
    /// more often. Then it falls as far as it had come up, or had still to go down.
    pub(super) fn loses_hold(&mut self, i: usize, from: usize, to: usize) -> bool {
        let rise = self.map.height(to) + self.rise(to) - self.map.height(from) - self.footing(from);
        if !self.map.steep || rise.abs() <= WALKED || self.map.ladder(from, to) {
            return false;
        }
        let a = &self.agents;
        let done = (a.climbed[i] / a.climbs_for[i].max(1.0)).min(1.0);
        let high = rise.abs() * if rise > 0.0 { done } else { 1.0 - done };
        let laden = a.load[i] + a.held[i] / (HANDS * a.mass[i]);
        let worse = 2.0 * a.tired[i] + 3.0 * a.hurt[i] + 2.0 * laden;
        let around = (self.weather[0] > 0) as u8 + (self.light() < 0.05) as u8 + (a.age[i] < ADULT / 2) as u8;
        let odds = SLIPS * self.climbing(i) * (1.0 + worse + 2.0 * around as f64);
        if high <= WALKED || self.rng.unit() >= odds {
            return false;
        }
        self.agents.climbed[i] = 0.0;
        self.falls(i, high);
        true
    }

    /// The share of a fatal wound that a fall over so many levels gives i where it lies now.
    pub fn harm_of_fall(&self, i: usize, high: f64) -> f64 {
        let t = self.ground(i);
        let wet = self.map.kind[t] == SEA || self.map.kind[t] == FRESH && self.tiles.wet[t];
        let high = if wet { high - WATER_BREAKS } else { high };
        let light = (0.5 + 0.5 * self.agents.mass[i]) * (0.7 + 0.3 * self.climbing(i));
        FALL_HURTS * (high - WALKED).max(0.0).powf(FALL_GROWS) * light
    }

    /// i comes down over so many levels at once. What it carries is lost to its hands.
    pub(super) fn falls(&mut self, i: usize, high: f64) {
        let harm = self.harm_of_fall(i, high);
        self.agents.fell[i] = high;
        self.agents.hurt[i] += harm;
        if harm > 0.0 {
            self.put_down(i);
        }
        self.note(Kind::Fell, self.agents.uid[i], (2.0 * high) as i32, self.ground(i));
    }

    /// The two tiles of place `at`, the lower first: four times a tile and the side of it that a ladder leans on.
    pub fn ends_of(&self, at: usize) -> Option<(usize, usize)> {
        let (t, (dx, dy)) = (at / 4, SIDES[at % 4]);
        let (x, y) = self.map.grid.place(t);
        self.map.grid.tile(x + dx, y + dy).map(|n| (t, n))
    }

    /// Could a ladder lean there?
    pub fn takes_ladder(&self, at: usize) -> bool {
        let Some((low, high)) = self.ends_of(at) else { return false };
        let free = |t: usize| {
            self.map.kind[t] > FRESH && self.tiles.home[t] < 0 && self.site_on(t).is_none() && self.work_on(t).is_none()
        };
        let rise = self.map.height(high) - self.map.height(low);
        self.map.steep && rise > WALKED && rise <= LADDER_REACHES && free(low) && free(high) && !self.map.ladder(low, high)
    }

    /// Is i at one end of the place that it has chosen for a ladder, with wood for it?
    pub fn can_ladder(&self, i: usize) -> bool {
        let Ok(at) = usize::try_from(self.agents.rungs_at[i]) else { return false };
        let ends = self.ends_of(at).filter(|_| self.takes_ladder(at));
        let here = self.ground(i);
        ends.is_some_and(|(low, high)| here == low || here == high) && self.has_wood(i, LADDER_WOOD - 1e-6)
    }

    /// Ties rungs between two poles. Returns the energy it took.
    pub fn work_on_ladder(&mut self, i: usize) -> f64 {
        let at = self.agents.rungs_at[i] as usize;
        let pace = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK);
        self.practise(i, WOODWORK);
        self.agents.worked[i] = true;
        self.agents.laid[i] += LADDER_WORK * pace;
        if self.agents.laid[i] >= 1.0 {
            self.agents.laid[i] = 0.0;
            self.use_wood(i, LADDER_WOOD);
            self.set_ladder(at);
            self.agents.rungs_at[i] = -1;
            self.note(Kind::Laddered, self.agents.uid[i], -1, at / 4);
        }
        WORK_COST
    }

    pub fn set_ladder(&mut self, at: usize) {
        self.ladders.push(Ladder { tile: (at / 4) as u32, side: (at % 4) as u8, sound: 1.0 });
        self.lean(at, true);
    }

    fn lean(&mut self, at: usize, there: bool) {
        let Some((low, high)) = self.ends_of(at) else { return };
        for (t, side) in [(low, at % 4), (high, (at + 2) % 4)] {
            let bit = 1u8 << side;
            let bits = &mut self.map.rungs[t];
            *bits = if there { *bits | bit } else { *bits & !bit };
        }
        for t in [low, high] {
            self.move_ways(t);
        }
        self.turns += 1;
    }

    /// The ground on tile t has moved, or something was built there. Ladders that no longer fit go.
    pub(super) fn check_ladders(&mut self, t: usize) {
        for k in (0..self.ladders.len()).rev() {
            let Ladder { tile, side, .. } = self.ladders[k];
            let at = 4 * tile as usize + side as usize;
            let Some((low, high)) = self.ends_of(at) else { continue };
            if low != t && high != t {
                continue;
            }
            let rise = self.map.height(high) - self.map.height(low);
            let free = |t: usize| self.tiles.home[t] < 0 && self.map.kind[t] > FRESH;
            if rise <= WALKED || rise > LADDER_REACHES || !free(low) || !free(high) {
                self.ladders.swap_remove(k);
                self.lean(at, false);
            }
        }
    }

    /// Weather takes ladders in the end.
    pub(crate) fn age_ladders(&mut self) {
        if self.ladders.is_empty() || self.tick % SOIL_EVERY != 0 {
            return;
        }
        let storm = if self.weather[0] > 0 { 4.0 } else { 1.0 };
        let worn = (storm * SOIL_EVERY as f64 / LADDER_LASTS) as f32;
        for k in (0..self.ladders.len()).rev() {
            self.ladders[k].sound -= worn;
            if self.ladders[k].sound <= 0.0 {
                let Ladder { tile, side, .. } = self.ladders.swap_remove(k);
                self.lean(4 * tile as usize + side as usize, false);
            }
        }
    }
}
