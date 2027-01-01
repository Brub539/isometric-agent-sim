//! How people and animals fall ill, and what the ground does to them. An illness goes from one to the next on
//! contact, as it always did. It begins with the dead that lie about, with ground that a plain grave has
//! fouled, with what grows there, and now and then in the wild.

use super::Kind;
use crate::agent::genes::likeness;
use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Who falls ill in this tick.
    pub(crate) fn fall_ill(&mut self) {
        let from_beasts = self.sick_beasts_near();
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 {
                continue;
            }
            let t = self.ground(i);
            let ground = if self.is_below(i) && !self.vaults.is_empty() { self.foul_below(self.agents.below[i] as usize) } else { self.tiles.foul[t] };
            let steeped = self.agents.steeped[i] + if ground > 0.0 { ground / STEEPS_IN } else { -1.0 / DRAINS_IN };
            let steeped = steeped.clamp(0.0, 1.0);
            self.agents.steeped[i] = steeped;
            if self.agents.sick[i] > 0 || self.agents.immune[i] > 0 {
                continue;
            }
            // From those with the illness that has always gone round, and from those who have that of the dead.
            let (mut spared, mut foul) = (1.0, 1.0f64);
            self.crowd.each(self.agents.x[i], self.agents.y[i], CONTACT_REACH, |j| {
                let near = self.apart2(i, j) <= CONTACT_REACH * CONTACT_REACH;
                if j != i && self.agents.sick[j] > 0 && self.agents.energy[j] > 0.0 && near {
                    let rare = self.set.has(RARITY);
                    let (a, b) = (&self.agents.genes[i], &self.agents.genes[j]);
                    let odds = INFECTION * if rare { likeness(a, b) } else { 0.5 };
                    if self.agents.fever[j] > 1.0 {
                        foul *= 1.0 - DEAD_PASSES * odds;
                    } else {
                        spared *= 1.0 - odds;
                    }
                }
            });
            let beasts = from_beasts.get(i).copied().unwrap_or(0.0);
            let odds = [
                0.0,
                SPILLOVER,
                1.0 - spared * foul,
                beasts,
                REEK_INFECTS * self.tiles.reek[self.tile(i)].powi(2),
                GROUND_INFECTS * steeped * ground,
            ];
            let all = 1.0 - odds.iter().map(|p| 1.0 - p).product::<f64>();
            if self.rng.unit() >= all * self.catches(i) {
                continue;
            }
            // Which of them it was.
            let mut mark = self.rng.unit() * odds.iter().sum::<f64>();
            let from = odds.iter().position(|p| {
                mark -= p;
                mark < 0.0
            });
            let from = from.unwrap_or(FROM_WILD as usize) as u8;
            let dead = from == FROM_PEOPLE && self.rng.unit() * (2.0 - spared - foul) >= 1.0 - spared;
            self.catch(i, from, if dead { DEAD_FEVER } else { fever_from(from) });
        }
    }

    /// How easily an illness takes hold of i, 1 for no resistance.
    fn catches(&self, i: usize) -> f64 {
        1.0 - 0.8 * self.agents.genes[i][RESISTANCE]
    }

    /// i has caught it.
    pub fn catch(&mut self, i: usize, from: u8, fever: f64) {
        let a = &mut self.agents;
        (a.sick[i], a.fever[i], a.caught[i]) = (SICK_FOR, fever, from);
        self.ills[from as usize] += 1;
        self.note(Kind::FellIll, self.agents.uid[i], from as i32, self.tile(i));
    }

    /// i swallows something that grew on fouled ground or came from a sick animal.
    pub(crate) fn eat_foul(&mut self, i: usize, food: Food, cooked: bool) {
        if !self.decays || self.agents.sick[i] > 0 || self.agents.immune[i] > 0 {
            return;
        }
        let left = if cooked { 1.0 - COOKED_CLEAN } else { 1.0 };
        let odds = (FOOD_INFECTS * food.foul * food.amount * left).min(0.9);
        if self.rng.unit() < odds * self.catches(i) {
            self.catch(i, FROM_FOOD, fever_from(FROM_FOOD));
        }
    }

    /// For each row of people, the odds of catching it from the sick animals beside them.
    fn sick_beasts_near(&self) -> Vec<f64> {
        let mut odds = vec![];
        let w = &self.animals;
        for a in (0..w.len()).filter(|&a| w.sick[a] > 0 && w.food[a] > 0.0) {
            odds.resize(self.agents.len(), 0.0);
            self.crowd.each(w.x[a], w.y[a], CONTACT_REACH, |i| {
                if self.gap2(i, a) <= CONTACT_REACH * CONTACT_REACH {
                    odds[i] = 1.0 - (1.0 - odds[i]) * (1.0 - ACROSS_KINDS * INFECTION);
                }
            });
        }
        odds
    }

    /// Animal a lives a tick with its illness. False if that killed it.
    pub(super) fn ail(&mut self, a: usize) -> bool {
        self.animals.immune[a] = (self.animals.immune[a] - 1).max(0);
        if self.animals.sick[a] <= 0 {
            return true;
        }
        self.animals.sick[a] -= 1;
        if self.rng.unit() < BEAST_DIES[self.animals.kind[a] as usize] / BEAST_SICK_FOR as f64 {
            return false;
        }
        if self.animals.sick[a] == 0 {
            self.animals.immune[a] = BEAST_IMMUNE_FOR;
        }
        true
    }

    /// The pace that a sick animal keeps.
    #[inline]
    pub(super) fn drags(&self, a: usize) -> f64 {
        if self.animals.sick[a] > 0 { BEAST_DRAGS } else { 1.0 }
    }

    /// Hunter a has torn b.
    pub(super) fn eats_sick(&mut self, a: usize, b: usize) {
        let open = self.animals.sick[a] == 0 && self.animals.immune[a] == 0;
        if self.decays && self.animals.sick[b] > 0 && open && self.rng.unit() < FOOD_INFECTS * BEAST_YIELDS[HUNTER as usize] {
            self.sicken(a, FROM_FOOD);
        }
    }

    pub fn sicken(&mut self, a: usize, from: u8) {
        self.animals.sick[a] = BEAST_SICK_FOR;
        self.beast_ills[from as usize] += 1;
    }

    /// Which animals fall ill: from each other, from sick people, from the dead and from the grass on their graves.
    pub(crate) fn fall_ill_among_beasts(&mut self) {
        let every = self.every(BEASTS_EVERY);
        if self.tick % every != 0 || self.animals.len() == 0 {
            return;
        }
        let ticks = every as f64;
        let mut touch = vec![[0.0f64; 2]; self.animals.len()];
        let w = &self.animals;
        let reach2 = BEAST_REACH * BEAST_REACH;
        for a in (0..w.len()).filter(|&a| w.sick[a] > 0 && w.food[a] > 0.0) {
            self.game_near.each(w.x[a], w.y[a], BEAST_REACH, |b| {
                if a != b && (w.x[a] - w.x[b]).powi(2) + (w.y[a] - w.y[b]).powi(2) <= reach2 {
                    touch[b][0] += BEAST_INFECTION;
                }
            });
        }
        for i in (0..self.agents.len()).filter(|&i| self.agents.sick[i] > 0 && self.agents.energy[i] > 0.0) {
            self.game_near.each(self.agents.x[i], self.agents.y[i], BEAST_REACH, |b| {
                if self.gap2(i, b) <= reach2 {
                    touch[b][1] += ACROSS_KINDS * BEAST_INFECTION;
                }
            });
        }
        for a in 0..self.animals.len() {
            if self.animals.food[a] <= 0.0 || self.animals.sick[a] > 0 || self.animals.immune[a] > 0 {
                continue;
            }
            let t = self.animal_tile(a);
            let grazes = (self.animals.kind[a] == GRAZER) as u8 as f64;
            let ground = GRASS_INFECTS * self.tiles.foul[t] * (0.3 + 0.7 * grazes);
            let odds = [touch[a][0], touch[a][1], BEAST_SHUNS * REEK_INFECTS * self.tiles.reek[t].powi(2), ground];
            let all = ticks * odds.iter().sum::<f64>() * BEAST_YIELDS[self.animals.kind[a] as usize];
            if all > 0.0 && self.rng.unit() < all {
                let most = (0..4).max_by(|&p, &q| odds[p].total_cmp(&odds[q])).unwrap();
                self.sicken(a, [FROM_BEASTS, FROM_PEOPLE, FROM_BODIES, FROM_GROUND][most]);
            }
        }
    }

    /// Plain graves give off into the ground around them, and the ground heals.
    pub(crate) fn foul_ground(&mut self) {
        let every = self.every(SOIL_EVERY);
        if !self.decays || self.tick % every != 0 {
            return;
        }
        let ticks = every as f64;
        for k in (0..self.fouled.len()).rev() {
            let t = self.fouled[k] as usize;
            let left = self.tiles.foul[t] * (1.0 - ticks / GROUND_HEALS);
            self.tiles.foul[t] = if left < 0.01 { 0.0 } else { left };
            if left < 0.01 {
                self.fouled.swap_remove(k);
            }
        }
        for b in 0..self.bodies.len() {
            if self.bodies.what[b] == NOBODY || !self.bodies.buried[b] {
                continue;
            }
            let t = self.bodies.tile[b] as usize;
            self.bodies.seeps[b] -= ticks / SEEPS_FOR;
            if self.bodies.seeps[b] <= 0.0 {
                // Nothing is left of it.
                if self.bodies.below[b] < 0 {
                    self.tiles.grave[t] = false;
                }
                self.forget_body(b);
            } else if self.bodies.within[b] == NOBODY && self.bodies.below[b] < 0 {
                self.seep(b, t, ticks);
            }
        }
    }

    /// How badly the plain grave of body b fouls what is right around it.
    pub(super) fn gives_off(&self, b: usize) -> f64 {
        SEEPS_OF[self.bodies.what[b] as usize] * self.bodies.size[b].sqrt() * (2.0 * self.bodies.seeps[b]).min(1.0)
    }

    fn seep(&mut self, b: usize, t: usize, ticks: f64) {
        let much = self.gives_off(b);
        let (x, y) = self.map.grid.place(t);
        for (dx, dy) in (-SEEP_REACH..=SEEP_REACH).flat_map(|dy| (-SEEP_REACH..=SEEP_REACH).map(move |dx| (dx, dy))) {
            let Some(n) = self.map.grid.tile(x + dx, y + dy).filter(|&n| self.map.kind[n] > FRESH) else { continue };
            // Round rather than square.
            let ring = ((dx * dx + dy * dy) as f64).sqrt().round() as usize;
            let aim = SEEPS.get(ring).map_or(0.0, |share| much * share);
            if aim <= self.tiles.foul[n] {
                continue;
            }
            if self.tiles.foul[n] <= 0.0 {
                self.fouled.push(n as u32);
            }
            self.tiles.foul[n] += (aim - self.tiles.foul[n]) * (ticks / SEEPS_IN).min(1.0);
        }
    }

    /// What somebody tends dies back on fouled ground. What grows there by itself just lives on, and is as foul as
    /// the ground.
    pub(super) fn blight(&mut self, f: usize, ticks: f64) {
        let foul = self.tiles.foul[self.plants.tile[f] as usize];
        if foul < BARREN || self.plants.care[f] < CARE {
            return;
        }
        let leaves = (self.plants.biomass[f] - ROOTS).max(0.0);
        self.plants.biomass[f] -= (BLIGHTS * ticks * foul).min(1.0) * leaves;
        self.plants.care[f] *= 1.0 - (BLIGHTS * ticks).min(1.0);
    }
}

fn fever_from(source: u8) -> f64 {
    match source {
        FROM_BODIES | FROM_GROUND | FROM_FOOD => DEAD_FEVER,
        _ => 1.0,
    }
}
