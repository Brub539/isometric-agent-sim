//! Salt flats: old lakes in dry country that left a white crust where nothing grows. Salted food keeps all winter,
//! as if in barrels but without wood or a tool, and grazers come to lick. Whoever lives beside a flat has both.

use super::mines::SALT;
use super::terrain::Land;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

/// What somebody is after who scrapes salt, see `Agents::seeks`.
pub const SALTS: u8 = 6;

impl Land {
    /// Lays out a few of them on level ground far from any water, where it rains the least.
    pub fn lay_salt(&mut self, rng: &mut Rng) {
        let grid = self.grid;
        let dry: Vec<usize> = (0..self.kind.len()).filter(|&t| self.kind[t] > FRESH && self.isle[t] >= 0).collect();
        if dry.is_empty() {
            return;
        }
        for _ in 0..dry.len().div_ceil(LAND_FOR_A_FLAT) {
            let spots: Vec<usize> = (0..300).map(|_| dry[rng.below(dry.len())]).collect();
            let near = |t: usize, r: i32| {
                let (x, y) = grid.place(t);
                (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (x + a, y + b))).filter_map(move |(x, y)| grid.tile(x, y))
            };
            let level = |t: usize| near(t, 5).filter(|&n| self.level[n] == self.level[t] && self.kind[n] > FRESH).count();
            let apart = |t: usize| near(t, 7).step_by(3).all(|n| self.kind[n] > FRESH && self.mines[n] != SALT);
            let good = spots.into_iter().filter(|&t| level(t) >= 70 && apart(t));
            // Low ground, where water once stood and dried up.
            let wet = |t: usize| self.rain[t] + 0.12 * self.level[t] as f64;
            let Some(t) = good.min_by(|&a, &b| wet(a).total_cmp(&wet(b))) else { continue };
            // It spreads over level ground from its middle, and its edge is not quite even.
            let (cx, cy) = grid.centre(t);
            let reach = FLAT_REACH.0 + (FLAT_REACH.1 - FLAT_REACH.0) * rng.unit();
            let lean = 0.5 + 0.5 * rng.unit();
            let all: Vec<usize> = near(t, FLAT_REACH.1 as i32 + 1).collect();
            self.sights.push([SALT_FLATS as i32, cx as i32, cy as i32, 2 * reach as i32]);
            for n in all {
                let (x, y) = grid.centre(n);
                let far = (x - cx).hypot((y - cy) / lean) + 1.6 * rng.unit();
                if far < reach && self.level[n] == self.level[t] && self.kind[n] > FRESH {
                    (self.mines[n], self.kind[n], self.rain[n]) = (SALT, SAND, 0.0);
                    (self.woody[n], self.woodland[n]) = (false, false);
                }
            }
        }
        self.find_wood();
        self.salt = self.next_mine(SALT, KNOWS_SALT);
    }

    /// The nearest salt that people around tile t know of, or a grazer smells within so many tiles.
    pub(crate) fn salt_near(&self, t: usize, reach: i32) -> Option<usize> {
        let n = usize::try_from(*self.salt.get(t)?).ok()?;
        let ((x, y), (u, v)) = (self.grid.place(t), self.grid.place(n));
        ((x - u).abs().max((y - v).abs()) <= reach).then_some(n)
    }

    /// Does nothing grow on tile t because of the salt?
    pub fn is_salt(&self, t: usize) -> bool {
        self.mines[t] == SALT
    }
}

impl World {
    /// Would salt do something for home h, and does i have some or know where it lies?
    pub fn wants_salt(&self, i: usize, h: usize) -> bool {
        let t = self.homes.tile[h] as usize;
        let food = self.tiles.pile[t] > WORTH_SALTING && self.in_barrels(t) < 0.5 && self.homes.salt[h] < 0.3;
        // Further off it is less work to make a barrel.
        food && (self.agents.salt[i] > 0.0 || self.map.salt_near(t, FETCH_SALT).is_some())
    }

    /// The way to the salt that i knows of, from where it stands or from its home.
    pub fn salt_for(&self, i: usize, home: usize) -> Option<usize> {
        self.map.salt_near(self.tile(i), KNOWS_SALT).or(self.map.salt_near(home, KNOWS_SALT))
    }

    /// Pouches of salt that i can carry: one, or a barrel full.
    pub fn most_salt(&self, i: usize) -> f64 {
        SALT_ABOARD[(self.agents.cask[i] && self.agents.held[i] <= 0.0) as usize]
    }

    /// Scrapes salt off the ground into a pouch, which takes no hands to carry, or into the barrel that it carries.
    pub(super) fn scrape(&mut self, i: usize, t: usize) -> f64 {
        if !self.map.is_salt(t) {
            return 0.0;
        }
        self.agents.salt[i] = (self.agents.salt[i] + self.agents.mass[i] / SCRAPING).min(self.most_salt(i));
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Can i rub its salt into the food at home?
    pub fn can_salt(&self, i: usize, t: usize) -> bool {
        self.agents.salt[i] > 0.0 && self.home_on(t).is_some_and(|h| self.belongs(i, h) && self.homes.salt[h] < SALT_ROOM)
    }

    pub fn put_salt(&mut self, i: usize, t: usize) -> f64 {
        let Some(h) = self.home_on(t) else { return 0.0 };
        let some = self.agents.salt[i].min(1.0 / SALTING).min(SALT_ROOM - self.homes.salt[h]);
        self.agents.salt[i] -= some;
        if self.agents.salt[i] < 1e-6 {
            self.agents.salt[i] = 0.0;
        }
        self.homes.salt[h] += some;
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// How much slower than fresh food what lies on tile t rots, because it is salted. That takes up salt: as much as
    /// there is food, for so many ticks.
    pub(super) fn salted(&mut self, t: usize, ticks: f64) -> f64 {
        if self.map.salt.is_empty() && self.lots.is_empty() || self.tiles.pile[t] <= 0.0 {
            return 1.0;
        }
        let Some(h) = self.home_on(t) else { return 1.0 };
        if self.homes.salt[h] <= 0.0 {
            // More of it may lie there than is rubbed into the food.
            self.homes.salt[h] = self.take_goods(Good::Salt, self.spot_on(t), 1.0);
            if self.homes.salt[h] <= 0.0 {
                return 1.0;
            }
        }
        self.homes.salt[h] = (self.homes.salt[h] - ticks * self.tiles.pile[t] / SALT_LASTS).max(0.0);
        SALTED
    }

    /// Now and then a grazer goes to lick salt, if it smells any [real: they go miles for it].
    pub(super) fn lick(&self, a: usize) -> Option<usize> {
        if self.map.salt.is_empty() || (self.tick + 97 * self.animals.uid[a]).rem_euclid(LICKS_EVERY) >= LICKS_FOR {
            return None;
        }
        self.map.salt_near(self.animal_tile(a), SMELLS_SALT)
    }
}
