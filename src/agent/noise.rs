//! What can be heard: everything people do makes a sound, which fades with distance and through walls.
//! It may wake whoever sleeps near, and whoever is awake knows who made it. Whoever goes about a theft
//! softly is slower, but is hardly heard.

use crate::constants::*;
use crate::simulation::World;
use crate::world::pits::knob;
use crate::world::Kind;

/// Only for tests: 1 when things can be heard.
pub static NOISE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| knob("NOISE", 0.0) > 0.0);
/// Odds a tick that a sleeper wakes from the loudest noise right beside it.
static WAKES: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("WAKES", 0.3));
/// How well a latch gives way to soft hands, next to a blow.
static LATCH: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("LATCH", 0.2));

/// Tiles from which the loudest noise can just be heard.
const CARRIES: f64 = 16.0;
/// How much of a noise is left behind a wall.
const THROUGH_WALLS: f64 = 0.5;
/// How loud something has to be so that one looks up from what one does.
const NOTICED: f64 = 0.15;

impl World {
    /// How loud i was in this tick, from 0 to 1.
    fn loudness(&self, i: usize) -> f64 {
        let a = &self.agents;
        if a.asleep[i] > 0 || a.carried[i] {
            return 0.0;
        }
        let struck = a.harmed[i] >= 0;
        let does = match a.last_action[i] {
            _ if !a.worked[i] => 0.02,
            HIT | BREAK => 1.0,
            HUNT | HEW | BUILD | LAY | MAKE => 0.5,
            1..=8 => 0.1 + 0.2 * a.load[i],
            _ => 0.1,
        };
        if struck {
            1.0
        } else {
            does
        }
    }

    /// Everyone hears what was done around them in this tick.
    pub(crate) fn listen(&mut self) {
        if !*NOISE {
            return;
        }
        let mut heard = std::mem::take(&mut self.heard_now);
        heard.clear();
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 {
                continue;
            }
            let loud = self.loudness(i);
            let reach = CARRIES * loud;
            if reach < 1.0 {
                continue;
            }
            self.each_near(i, reach, |j| {
                let level = loud * (1.0 - self.apart2(i, j).sqrt() / reach);
                let wall = self.walled(self.tile(i), self.tile(j));
                heard.push((j as u32, i as u32, level * if wall { THROUGH_WALLS } else { 1.0 }));
            });
        }
        for &(j, i, level) in &heard {
            let (j, i) = (j as usize, i as usize);
            if self.agents.asleep[j] > 0 && self.rng.unit() < *WAKES * level * level {
                self.agents.asleep[j] = 0;
            }
            let old = self.tick - self.agents.heard_at[j] > ALARM;
            let looks_up = self.agents.asleep[j] <= 0 && level > NOTICED;
            if looks_up && (old || level as f32 >= self.agents.heard_level[j]) {
                let a = &mut self.agents;
                (a.hears[j], a.heard_at[j]) = (a.uid[i], self.tick);
                (a.hears_row[j], a.heard_level[j]) = (i as i32, level as f32);
            }
        }
        self.heard_now = heard;
    }

    /// Whom i heard just now, if it is still about, and how loud that was.
    pub(super) fn heard(&self, i: usize) -> Option<(usize, f32)> {
        let a = &self.agents;
        if !*NOISE || self.tick - a.heard_at[i] > ALARM {
            return None;
        }
        let j = usize::try_from(a.hears_row[i]).ok()?;
        (a.uid[j] == a.hears[i] && a.energy[j] > 0.0).then_some((j, a.heard_level[i]))
    }

    /// The sleeper beside i whose hands hold food that i could take.
    fn sleeper(&self, i: usize) -> Option<usize> {
        let a = &self.agents;
        let j = self.neighbour(i)?;
        let same = a.held_look[i] < 0 || a.held_look[i] == a.held_look[j];
        let room = a.held[i] < self.arms_full(i);
        (a.asleep[j] > 0 && a.held_look[j] >= 0 && same && room && !self.walled(self.tile(i), self.tile(j)))
            .then_some(j)
    }

    /// Is there something that i could get at softly: what a sleeper holds, or a door that is shut?
    pub fn could_sneak(&self, i: usize) -> bool {
        *NOISE && (self.sleeper(i).is_some() || self.strange_home(i).is_some())
    }

    /// Takes the food out of the hands of a sleeper, or works at the latch of a door.
    pub fn sneak(&mut self, i: usize) {
        if let Some(j) = self.sleeper(i) {
            let Some(food) = self.in_hands(j) else { return };
            let some = food.portion(food.amount.min(self.arms_full(i) - self.agents.held[i]));
            self.use_held(j, some.amount);
            self.hold(i, self.in_hands(i).map_or(some, |held| held.with(some)));
            self.note(Kind::Lifted, self.agents.uid[i], self.agents.uid[j], self.tile(i));
            self.agents.worked[i] = true;
        } else if let Some(h) = self.strange_home(i) {
            let t = self.homes.tile[h] as usize;
            self.homes.door[h] = (self.homes.door[h] - *LATCH * BREAKS * self.pounds(i)).max(0.0);
            self.note(Kind::Sneaked, self.agents.uid[i], self.homes.owner[h], t);
            if self.homes.door[h] <= 0.0 {
                self.note(Kind::BrokenIn, self.agents.uid[i], self.homes.owner[h], t);
            }
            self.mark(t);
            self.agents.worked[i] = true;
        }
    }
}
