//! Islands where people have lived for a while: some families have a home, some of those a full
//! store, and the year has gone on. Only training begins on some of these, so that people and their
//! judge get to know what a winter is like with a home and food, and without. Nobody is told how to
//! come by them, and what each family has is chance.

use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

/// Odds that a family has a home, and that there is food in it, and the most there can be, in
/// units.
const HOMES_ODDS: f64 = 0.7;
const STORES_ODDS: f64 = 0.7;
const STORED: f64 = 6.0;
/// When it begins: from high summer to the first weeks of winter.
const FROM: i32 = YEAR / 4;
const TO: i32 = YEAR * 11 / 20;
/// Tiles from where a family stands to its home.
const NEARBY: i32 = 8;

impl World {
    /// Turns a landing into a place where people already live.
    pub fn begin_lived_in(&mut self) {
        self.tick = FROM + self.rng.below((TO - FROM) as usize) as i32;
        let a = &self.agents;
        let heads: Vec<usize> =
            (0..a.len()).filter(|&i| a.female[i] && a.age[i] >= ADULT && a.home[i] < 0).collect();
        for i in heads {
            if self.agents.home[i] >= 0 || self.rng.unit() >= HOMES_ODDS {
                continue;
            }
            let Some(t) = self.building_place(i) else { continue };
            let h = self.found_home(t);
            self.homes.strength[h] = HUT + (HOUSE - HUT) * self.rng.unit();
            self.homes.door[h] = self.sound_door(h);
            self.move_into(i, h);
            // Whoever landed in the same family lives there too.
            let here = (self.agents.x[i], self.agents.y[i]);
            for j in 0..self.agents.len() {
                if (self.agents.x[j], self.agents.y[j]) == here && self.agents.home[j] < 0 {
                    self.agents.home[j] = t as i32;
                }
            }
            if self.rng.unit() < STORES_ODDS {
                let amount = STORED * self.rng.unit();
                let look = self.common_food();
                self.lay(t, Food { look, amount, toxin: 0.0, bitter: 0.0 });
            }
            self.mark(t);
        }
        self.look_around();
    }

    /// The nearest tile where i could build.
    fn building_place(&self, i: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(self.tile(i));
        (0..=NEARBY)
            .flat_map(|far| {
                (-far..=far).flat_map(move |dy| (-far..=far).map(move |dx| (far, dx, dy)))
            })
            .filter(|&(far, dx, dy)| dx.abs().max(dy.abs()) == far)
            .filter_map(|(_, dx, dy)| self.map.grid.tile(x + dx, y + dy))
            .find(|&t| self.can_build(i, t))
    }

    /// The look of some plant that grows here.
    fn common_food(&mut self) -> u8 {
        let there: Vec<usize> =
            (0..self.plants.len()).filter(|&f| self.plants.biomass[f] > 0.0).collect();
        if there.is_empty() {
            return 0;
        }
        self.plants.look[there[self.rng.below(there.len())]]
    }
}
