//! Stone tools, fires and gardens.

use crate::constants::*;
use crate::simulation::World;
use crate::world::plants::{Seed, SOWN};

impl World {
    /// Are there stones to work with? Bare rock has them, and so have the banks of fresh water.
    pub fn stones_at(&self, t: usize) -> bool {
        self.map.stones_at(t)
    }

    pub fn make_tool(&mut self, i: usize, t: usize) -> f64 {
        if !self.stones_at(t) || self.agents.iron[i] > 0.0 && self.agents.tool[i] >= CARVES {
            return 0.0;
        }
        if self.agents.tool[i] >= 1.0 {
            self.add_points(i, KNAPPED, false);
            self.agents.worked[i] = true;
            return WORK_COST;
        }
        let some = SHARPEN * self.pace_at(i, STONEWORK);
        self.practise(i, STONEWORK);
        self.agents.tool[i] = (self.agents.tool[i] + some).min(1.0);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// A fire needs wood at hand or on the shoulder, or by the wall of a home. Rain puts out any fire without a roof.
    pub fn can_burn(&self, i: usize, t: usize) -> bool {
        let sheltered = self.sheltered(t);
        let stacked = self.home_on(t).is_some_and(|h| self.homes.what[h] == 0 && self.homes.wood[h] >= 1.0);
        let dry =
            !self.swims(t) && (self.weather[0] == 0 || sheltered);
        let brought = self.has_wood(i, 1.0 / LOGS);
        dry && (stacked || brought || self.map.wood_at(t) || self.wooden_beside(t).is_some())
    }

    /// The tile where wood would go on a fire: that of a fire within arm's reach, or else this one.
    pub fn hearth(&self, i: usize, t: usize) -> Option<usize> {
        let mut at = t;
        if self.tiles.fire[t] <= 0 {
            self.map.grid.sides(t, |n| {
                if self.tiles.fire[n] > self.tiles.fire[at] && !self.walled(t, n) {
                    at = n;
                }
            });
        }
        (self.can_burn(i, t) && self.tiles.fire[at] + FUEL <= FUEL_FULL).then_some(at)
    }

    pub fn kindle(&mut self, i: usize, t: usize) -> f64 {
        if self.may_light_pit(i, t) {
            return self.light_pit(i, t);
        }
        let Some(at) = self.hearth(i, t) else { return 0.0 };
        let brought = !self.map.wood_at(t) && self.has_wood(i, 1.0 / LOGS);
        let cuts = self.map.wood_at(t);
        if cuts {
            self.take_growth(i, t);
            if !self.saves_wood {
                self.fell_log(t);
            }
        } else if !brought {
            match self.home_on(t).filter(|&h| self.homes.what[h] == 0 && self.homes.wood[h] >= 1.0) {
                Some(h) => self.homes.wood[h] -= 1.0,
                None => self.burn_wall_beside(t),
            }
        }
        let (here, t) = (t, at);
        if self.tiles.fire[t] > 0 {
            self.tiles.fire[t] += FUEL;
            self.agents.worked[i] = true;
        } else if self.rng.unit() < CATCH {
            self.tiles.fire[t] = FUEL;
            self.fires.push(t as u32);
            self.mark(t);
            self.agents.worked[i] = true;
        }
        // What does not catch is not lost.
        if cuts && self.saves_wood && self.agents.worked[i] {
            self.fell_log(here);
        }
        if brought && self.agents.worked[i] {
            self.use_wood(i, 1.0 / LOGS);
        }
        WORK_COST
    }

    /// Plants a seed out of the hand, or weeds what grows here, and waters it where there is water at hand.
    pub fn farm(&mut self, i: usize, t: usize) -> f64 {
        if self.tiles.plant_at[t] >= 0 {
            self.till(t, self.edge(i));
            if let Some(pool) = self.drinks_from(i, t).filter(|_| self.tiles.moist[t] < 1.0) {
                self.tiles.moist[t] = (self.tiles.moist[t] + WATERED).min(1.0);
                self.draw(pool, BUCKET);
            }
            self.dig_in(i, t);
            let f = self.tiles.plant_at[t] as usize;
            self.plants.care[f] = (self.plants.care[f] + CARE).min(1.0);
            let pace = self.pace_at(i, FIELDWORK);
            self.practise(i, FIELDWORK);
            self.grow(f, pace * TENDED * self.growing_warmth(t) * self.tiles.rich[t]);
            self.show_pit(i, t);
        } else {
            let seeds = self.in_hands(i).filter(|f| f.look < MEAT && f.amount >= SEEDLING);
            let Some(food) = seeds.filter(|_| self.vacant(t) && self.carries_plant(t)) else {
                if !self.joins_field(t) {
                    return self.raise_trees(i, t);
                }
                self.till(t, self.edge(i));
                self.agents.worked[i] = true;
                return WORK_COST;
            };
            self.till(t, self.edge(i));
            self.ledger[14] += SEEDLING * self.agents.held_dry[i];
            self.use_held(i, SEEDLING);
            self.sprout(
                t,
                Seed { look: food.look, toxin: food.toxin, bitter: food.bitter },
                SPROUT,
                SOWN,
            );
        }
        self.agents.worked[i] = true;
        WORK_COST
    }
}
