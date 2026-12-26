//! Food buried in the ground. It rots slowly, no passer-by sees it and no blow gets at it. But
//! whoever watched somebody bury it or dig it up knows the place as well, and so does whoever comes
//! by while the earth is still loose.

use super::Kind;
use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

fn knob(name: &str, d: f64) -> f64 {
    std::env::var(name).map_or(d, |v| v.parse().unwrap())
}
static SEEN: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("SEEN", PIT_SEEN));
static EARTH: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("EARTH", LOOSE_EARTH as f64));

impl World {
    /// Can i bury here what it holds? Not in a home, not in water or rock, and not on top of
    /// something else that it knows of. Feed for an animal beside it is laid out in the open.
    pub fn may_bury(&self, i: usize, t: usize) -> bool {
        self.set.has(PITS)
            && self.agents.held[i] > 0.0
            && self.home_on(t).is_none()
            && self.map.kind[t] > FRESH
            && self.map.kind[t] != ROCK
            && (self.tiles.pit_look[t] < 0 || self.tiles.pit_look[t] == self.agents.held_look[i])
            && self.tiles.pit[t] < PIT_HOLDS
            && self.wild_neighbour(i).is_none()
    }

    /// Digs in as much as goes in a tick.
    pub(crate) fn bury(&mut self, i: usize, t: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let food = food.portion(DIGS.min(food.amount));
        self.use_held(i, food.amount);
        let all = if self.tiles.pit_look[t] < 0 { food } else { self.pit_on(t).with(food) };
        self.tiles.pit_look[t] = all.look as i8;
        self.tiles.pit[t] = all.amount;
        self.tiles.pit_toxin[t] = all.toxin;
        self.tiles.pit_bitter[t] = all.bitter;
        self.tiles.pit_by[t] = self.agents.uid[i];
        self.agents.worked[i] = true;
        self.note(Kind::Buried, self.agents.uid[i], -1, t);
        self.show_pit(i, t);
    }

    pub fn pit_on(&self, t: usize) -> Food {
        Food {
            look: self.tiles.pit_look[t] as u8,
            amount: self.tiles.pit[t],
            toxin: self.tiles.pit_toxin[t],
            bitter: self.tiles.pit_bitter[t],
        }
    }

    /// Takes some out of the ground.
    pub(crate) fn dig_up(&mut self, i: usize, t: usize, amount: f64) {
        let by = self.tiles.pit_by[t];
        self.note(Kind::DugUp, self.agents.uid[i], by, t);
        self.show_pit(i, t);
        self.shrink_pit(t, amount);
    }

    pub(super) fn shrink_pit(&mut self, t: usize, amount: f64) {
        self.tiles.pit[t] -= amount;
        if self.tiles.pit[t] < WITHERED {
            self.tiles.pit[t] = 0.0;
            self.tiles.pit_look[t] = -1;
        }
    }

    /// The earth on t is loose now, and all who see i at work there know the place from then on.
    /// Among trees and reeds one has to be nearer.
    fn show_pit(&mut self, i: usize, t: usize) {
        self.tiles.pit_loose[t] = self.tick + *EARTH as i32;
        let near = if self.in_cover(t) { *SEEN / 2.0 } else { *SEEN };
        let near = near.min(self.sight());
        let mut saw = vec![];
        self.crowd.each(self.agents.x[i], self.agents.y[i], near, |j| {
            let awake = self.agents.energy[j] > 0.0 && self.agents.asleep[j] <= 0;
            if awake && self.apart2(i, j) <= near * near {
                saw.push(j);
            }
        });
        for j in saw {
            self.learn_pit(j, t);
        }
        self.learn_pit(i, t);
    }

    pub fn knows_pit(&self, i: usize, t: usize) -> bool {
        self.tiles.pit_look[t] >= 0 && self.agents.pits[i].contains(&(t as i32))
    }

    /// The places i knows, with how much is there, as far as it can tell: what others have taken it
    /// finds out when it comes there.
    pub fn pits_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.agents.pits[i].iter().filter_map(|&t| usize::try_from(t).ok())
    }

    fn learn_pit(&mut self, i: usize, t: usize) {
        let known = &mut self.agents.pits[i];
        if known.contains(&(t as i32)) {
            return;
        }
        match known.iter().position(|&old| old < 0) {
            Some(free) => known[free] = t as i32,
            None => {
                // The oldest is forgotten.
                known.rotate_left(1);
                known[KNOWN_PITS - 1] = t as i32;
            }
        }
    }

    /// Whoever stands on loose earth finds what is in it, and whoever stands on a place it knew and
    /// finds nothing there forgets it.
    pub(crate) fn feel_ground(&mut self, i: usize, t: usize) {
        if !self.set.has(PITS) {
            return;
        }
        if self.tiles.pit_look[t] < 0 {
            for known in self.agents.pits[i].iter_mut().filter(|known| **known == t as i32) {
                *known = -1;
            }
        } else if self.tiles.pit_loose[t] > self.tick {
            self.learn_pit(i, t);
        }
    }

    pub(crate) fn rot_pits(&mut self) {
        let every = self.every(PILE_EVERY) as usize;
        for t in (self.tick as usize % every..self.tiles.pit.len()).step_by(every) {
            if self.tiles.pit_look[t] >= 0 {
                self.shrink_pit(t, every as f64 * ROT * self.spoils(t) * (1.0 - PIT_KEEPS));
            }
        }
    }
}
