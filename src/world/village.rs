//! Islands where people have lived for a while: some families have a home, some of those a full
//! store, some a fence around plants, and the year has gone on. Only training begins on some of these, so that people and their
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
/// Odds that a family has fences around plants near by, how many at most, and up to how high, in loads
/// of wood; and that somebody grown carries a load of it.
const FENCES_ODDS: f64 = 0.5;
/// Odds that a family has worked the ground around some of the plants near its home, and how many at most.
const FIELDS_ODDS: f64 = 0.7;
const FIELD_TILES: usize = 12;
const FENCES: usize = 4;
const FENCE_LOADS: usize = 2;
const LADEN_ODDS: f64 = 0.5;
/// Odds that whoever carries something has a tool of iron, that a home has barrels, and wood by the wall.
const IRON_ODDS: f64 = 0.35;
const BARRELS_ODDS: f64 = 0.3;
const WOODPILE_ODDS: f64 = 0.5;
const HEARTH_ODDS: f64 = 0.4;
/// Odds that somebody grown is in the middle of some work with wood, stone or ore.
const BUSY_ODDS: f64 = 0.4;
/// Who knows a mine from inside.
const MINERS_ODDS: f64 = 0.12;
/// Odds that neighbours have a store together, the most that is in it, and tiles from one to the next.
const STORE_ODDS: f64 = 0.7;
const MOST_STORED: f64 = 30.0;
const NEIGHBOURS: f64 = 14.0;
/// Odds that such a village has each of the core buildings, that one of them is only begun or falling in, and that
/// somebody grown has a horn.
const CORES_ODDS: f64 = 0.4;
const BEGUN_ODDS: f64 = 0.4;
const HORN_AT_HAND: f64 = 0.03;
/// Tiles from where a family stands to its home.
const NEARBY: i32 = 8;

impl World {
    /// Turns a landing into a place where people already live, at some tick from here to there.
    pub fn begin_lived_in(&mut self, from: i32, to: i32) {
        self.tick = from + self.rng.below((to - from) as usize) as i32;
        let a = &self.agents;
        let heads: Vec<usize> =
            (0..a.len()).filter(|&i| a.female[i] && a.age[i] >= ADULT && a.home[i] < 0).collect();
        for i in heads {
            if self.agents.home[i] >= 0 || self.rng.unit() >= HOMES_ODDS {
                continue;
            }
            let Some(t) = self.building_place(i) else { continue };
            let h = self.found_home(t);
            // Some are only begun.
            self.homes.strength[h] = 0.3 + (HOUSE - 0.3) * self.rng.unit();
            self.homes.timber[h] = HOUSE_LOADS;
            self.count_loads(h);
            self.homes.door[h] = self.sound_door(h);
            self.move_into(i, h);
            // Whoever landed in the same family lives there too.
            let here = (self.agents.x[i], self.agents.y[i]);
            for j in 0..self.agents.len() {
                if (self.agents.x[j], self.agents.y[j]) == here && self.agents.home[j] < 0 {
                    self.agents.home[j] = t as i32;
                }
            }
            if self.rng.unit() < BARRELS_ODDS {
                self.homes.barrels[h] = (1 + self.rng.below(BARRELS as usize)) as f64;
            }
            if self.rng.unit() < WOODPILE_ODDS {
                self.homes.wood[h] = (WOODPILE * self.rng.unit()).floor();
            }
            if self.rng.unit() < STORES_ODDS {
                let amount = STORED * self.rng.unit();
                let dry = if self.harvests { self.rng.unit() } else { 0.0 };
                let look = self.common_food();
                self.lay(t, Food { look, amount, toxin: 0.0, bitter: 0.0, dry, foul: 0.0 });
            }
            if self.rng.unit() < HEARTH_ODDS {
                self.tiles.fire[t] = FUEL_FULL;
                self.fires.push(t as u32);
            }
            self.mark(t);
        }
        self.begin_with_store();
        self.begin_with_fields();
        self.begin_with_fences();
        self.begin_busy(BUSY_ODDS);
        self.begin_at_mines(MINERS_ODDS);
        self.look_around();
    }

    /// Where fields have a harvest, some families have tended theirs since spring, and the grain stands as high as it
    /// does at this time of the year.
    fn begin_with_fields(&mut self) {
        if !self.harvests || !self.set.has(FARMING) {
            return;
        }
        for i in 0..self.agents.len() {
            let grown = self.agents.age[i] >= ADULT;
            if !grown || !self.agents.female[i] || self.rng.unit() >= FIELDS_ODDS {
                continue;
            }
            let some = 1 + self.rng.below(FIELD_TILES);
            let (care, worked) = (0.3 + 0.6 * self.rng.unit(), 0.5 + 0.5 * self.rng.unit());
            for t in self.plants_near(i, some) {
                let f = self.tiles.plant_at[t] as usize;
                (self.plants.care[f], self.tiles.tilled[t]) = (care, worked);
                if self.ripeness() > 0.0 {
                    self.plants.grain[f] = EARS * care * worked * self.ripeness();
                }
                self.mark(t);
            }
        }
    }

    /// Neighbours know each other, and on some islands the hut that most of them live around is their store by now,
    /// with more or less in it and work to be had.
    fn begin_with_store(&mut self) {
        if !self.set.has(VILLAGES) || !self.set.has(GROUPS) || self.rng.unit() >= STORE_ODDS {
            return;
        }
        for i in 0..self.agents.len() {
            for j in 0..i {
                let near = self.apart2(i, j) <= NEIGHBOURS * NEIGHBOURS;
                if near && self.rng.unit() < 0.8 {
                    let how = 0.4 + 0.6 * self.rng.unit() as f32;
                    self.known.set(i, j, how);
                }
            }
        }
        if !self.ask(7, 0) {
            return;
        }
        let v = self.villages.len() - 1;
        self.begin_with_cores(v);
        self.begin_with_center(v);
        let (t, look) = (self.villages.tile[v] as usize, self.common_food());
        let some = MOST_STORED * self.rng.unit();
        let whose = self.whose_store(v);
        self.lay_for(t, Food { look, amount: some, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 }, whose);
        // Some of them have brought a part of it.
        for i in 0..self.agents.len() {
            if self.agents.village[i] == v as i32 && self.agents.age[i] >= ADULT && self.rng.unit() < 0.3 {
                let part = (0.1 * some).min(2.0) * self.rng.unit();
                self.entrust(i, v, part);
            }
        }
    }

    /// Some of these villages have raised a granary, a tower or a smithy by now, or have begun to, and have charcoal, a
    /// drum or a horn.
    fn begin_with_cores(&mut self, v: usize) {
        if !self.has_cores {
            return;
        }
        for k in 0..ALONE {
            if self.rng.unit() >= CORES_ODDS {
                continue;
            }
            let Some(t) = self.core_ground(v, k) else { continue };
            let Some(plot) = self.best_around(CORES[k], t) else { continue };
            let h = self.found_core(k, plot);
            (self.homes.village[h], self.homes.owner[h]) = (v as i32, self.villages.by[v]);
            self.villages.core[v][k] = h as i32;
            let all = self.loads_of(k);
            let some = if self.rng.unit() < BEGUN_ODDS { self.rng.unit() } else { 1.0 };
            [self.homes.timber[h], self.homes.rock[h]] = all.map(|all| all * some);
            if some >= 1.0 || some > FALLS_IN && self.rng.unit() < 0.5 {
                self.finish_core(h, self.agents.uid[0]);
            } else {
                self.weigh_core(h);
            }
            if self.homes.sound[h] && (k == 1 || k == 2) {
                let some = (4.0 * self.rng.unit()).floor();
                self.store_in(h, Good::Coal, some);
            }
            if self.homes.sound[h] && k == 3 && self.rng.unit() < 0.5 {
                self.homes.drum[h] = self.rng.unit();
            }
        }
        for i in 0..self.agents.len() {
            if self.agents.age[i] >= ADULT && self.rng.unit() < HORN_AT_HAND {
                self.agents.horn[i] = 1.0;
            }
        }
    }

    /// Every village has the core buildings that it lacks from now on, with some charcoal and ore for the smithy and a drum for the tower. Tells whether any was put up.
    pub fn give_cores(&mut self) -> bool {
        let mut any = false;
        for v in (0..self.villages.len()).filter(|&v| self.has_cores && self.villages.number[v] >= 0).collect::<Vec<_>>() {
            any |= self.give_center(v);
            for k in 0..ALONE {
                if self.core_of(v, k).is_some() {
                    continue;
                }
                let Some(t) = self.core_ground(v, k) else { continue };
                let good = [0, 1, 4].into_iter().find(|&way| self.put_up(CORES[k], self.plot_for(CORES[k], t, way)).is_ok());
                if good.is_none() {
                    continue;
                }
                let h = self.core_on(t).or_else(|| (0..self.homes.len()).rev().find(|&h| self.homes.what[h] as usize == CORES[k] && self.homes.strength[h] > 0.0));
                if let Some(h) = h {
                    (self.homes.village[h], self.homes.owner[h]) = (v as i32, self.villages.by[v]);
                    self.villages.core[v][k] = h as i32;
                    self.finish_core(h, -1);
                    self.store_in(h, Good::Coal, if k == 2 { COAL_ROOM / 2.0 } else { 0.0 });
                    self.homes.drum[h] = if k == 3 { 1.0 } else { 0.0 };
                    if k == 2 {
                        self.tiles.heap_ore[self.homes.tile[h] as usize] += 2.0;
                    }
                }
                any = true;
            }
        }
        any
    }

    /// Everyone has lived through lean weeks: some are nearly starved and some are half full, and a few
    /// have found something and hold it in their hands.
    pub fn go_hungry(&mut self) {
        let look = self.common_food();
        for i in 0..self.agents.len() {
            self.agents.energy[i] = self.agents.cap[i] * (0.15 + 0.6 * self.rng.unit());
            (self.agents.gut[i], self.agents.broth[i]) = (0.0, 0.0);
            if self.agents.age[i] >= ADULT && self.rng.unit() < LADEN_ODDS {
                self.agents.held_look[i] = look as i8;
                self.agents.held[i] = self.rng.unit();
            }
        }
        self.look_around();
    }

    /// Some families have fenced a few of the plants around them, and some people have wood with them.
    fn begin_with_fences(&mut self) {
        if !self.set.has(WALLS) {
            return;
        }
        for i in 0..self.agents.len() {
            let grown = self.agents.age[i] >= ADULT;
            if grown && self.rng.unit() < LADEN_ODDS {
                self.begin_laden(i);
            }
            if !grown || !self.agents.female[i] || self.rng.unit() >= FENCES_ODDS {
                continue;
            }
            let loads = (1 + self.rng.below(FENCE_LOADS)) as f64;
            let some = 1 + self.rng.below(FENCES);
            for t in self.plants_near(i, some) {
                self.pile_up(t, loads, 0.0, true, Some(i));
            }
        }
    }

    /// Some are in the middle of a piece of work, at any point of the way from the rock to the finished
    /// thing. So people get to know what each step is good for before they can go the whole way.
    pub fn begin_busy(&mut self, odds: f64) {
        if !self.set.has(WALLS) {
            return;
        }
        for i in 0..self.agents.len() {
            if self.agents.age[i] < ADULT || self.rng.unit() >= odds {
                continue;
            }
            let (t, done) = (self.tile(i), self.rng.unit());
            let hearth = usize::try_from(self.agents.home[i]).unwrap_or(t);
            let a = &mut self.agents;
            (a.load[i], a.rock[i], a.ore[i], a.cut[i]) = (0.0, false, false, 0.0);
            (a.tool[i], a.iron[i]) = (a.tool[i].max(0.5 + 0.5 * done), 0.0);
            // What an iron tool is worth shows only once those who have one know what to do with it.
            if self.rng.unit() < IRON_ODDS {
                (self.agents.tool[i], self.agents.iron[i]) = (1.0, 1.0);
            }
            match self.rng.below(8) {
                0 if !self.agents.female[i] => self.begin_at(i, self.map.vein[t]),
                1 if !self.agents.female[i] => self.begin_at(i, self.map.quarry[t]),
                2..=4 => {
                    let a = &mut self.agents;
                    (a.load[i], a.rock[i], a.ore[i], a.cut[i]) = (1.0, true, true, done);
                    self.begin_at(i, hearth as i32);
                    if self.tiles.fire[hearth] <= 0 {
                        self.fires.push(hearth as u32);
                    }
                    self.tiles.fire[hearth] = FUEL_FULL;
                }
                5 => {
                    let a = &mut self.agents;
                    (a.load[i], a.rock[i], a.cut[i]) = (1.0, true, done);
                    self.begin_at(i, hearth as i32);
                }
                6 => {
                    self.agents.load[i] = 1.0;
                    self.begin_at(i, hearth as i32);
                }
                _ => {
                    let a = &mut self.agents;
                    (a.load[i], a.points[i], a.bow[i]) = (1.0, QUIVER * done, done);
                }
            }
        }
    }

    /// Some have a pickaxe, stand at a way below, or have come out of it with a load; and what steel is worth shows only
    /// once somebody has it.
    pub fn begin_at_mines(&mut self, odds: f64) {
        if !self.below.on {
            return;
        }
        for i in 0..self.agents.len() {
            if self.agents.age[i] < ADULT || self.rng.unit() >= odds {
                continue;
            }
            let (t, done) = (self.tile(i), self.rng.unit());
            let (x, y) = self.map.grid.place(t);
            let far = |n: u32| {
                let (u, v) = self.map.grid.place(n as usize);
                (x - u).abs().max((y - v).abs())
            };
            let doors = self.below.doors.iter().enumerate().filter(|(_, d)| far(d.tile) <= KNOWS_CAVES);
            let door = doors.min_by_key(|(_, d)| (far(d.tile), d.cell)).map(|(k, d)| (k, d.tile, d.looked == 0));
            if let Some((k, _, true)) = door {
                self.look_behind(k, 1);
            }
            let door = door.map(|d| d.1);
            (self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0);
            (self.agents.pick[i], self.agents.pick_of[i]) = (0.3 + 0.7 * done, if done > 0.7 { 1.0 } else { 0.0 });
            let hearth = usize::try_from(self.agents.home[i]).unwrap_or(t);
            match self.rng.below(5) {
                0 => (self.agents.tool[i], self.agents.iron[i]) = (1.0, RICH_EDGE + STEEL),
                1 | 2 => {
                    self.agents.torch[i] = TORCH;
                    self.begin_at(i, door.map_or(-1, |t| t as i32));
                }
                _ => {
                    let lode = FIRST_LODE + self.rng.below(LODES.len() - 2) as u8;
                    if lode == FLINT || self.agents.home[i] < 0 && !World::is_metal(lode) {
                        continue;
                    }
                    let a = &mut self.agents;
                    (a.held[i], a.held_look[i]) = (0.0, -1);
                    (a.load[i], a.rock[i], a.ore[i], a.cut[i], a.lode[i]) = (1.0, true, true, 0.0, lode);
                    if done < 0.5 {
                        self.begin_at(i, hearth as i32);
                    }
                }
            }
        }
    }

    /// Some parents have eaten and their child has not: with food in hand beside it, or some way off, or
    /// where food grows. Each step of the way is worth something only once the next is known.
    pub fn begin_among_the_hungry(&mut self, odds: f64) {
        for j in 0..self.agents.len() {
            let a = &self.agents;
            let age = a.age[j];
            if !(NURSING..11 * LIFE_YEAR).contains(&age) || self.rng.unit() >= odds {
                continue;
            }
            let of = if self.rng.unit() < 0.5 {
                self.agents.mother_row[j]
            } else {
                self.agents.father_row[j]
            };
            let Ok(i) = usize::try_from(of) else { continue };
            self.agents.energy[j] = self.agents.cap[j] * (0.15 + 0.35 * self.rng.unit());
            (self.agents.gut[j], self.agents.broth[j]) = (0.0, 0.0);
            self.agents.energy[i] = self.agents.cap[i] * (0.7 + 0.3 * self.rng.unit());
            let how = self.rng.below(4);
            if how >= 2 {
                if let Some(&t) = self.plants_near(j, 6).last() {
                    self.begin_at(i, t as i32);
                }
            }
            if how < 3 {
                let look = self.common_food();
                self.agents.load[i] = 0.0;
                self.agents.held_look[i] = look as i8;
                self.agents.held[i] = 0.3 + 0.7 * self.rng.unit();
                (self.agents.held_toxin[i], self.agents.held_bitter[i]) = (0.0, 0.0);
            }
        }
    }

    fn begin_at(&mut self, i: usize, t: i32) {
        if let Ok(t) = usize::try_from(t) {
            (self.agents.x[i], self.agents.y[i]) = self.map.grid.centre(t);
        }
    }

    /// Somebody has a load with it, of any kind, or has been at a forge before.
    fn begin_laden(&mut self, i: usize) {
        let what = self.rng.below(6);
        let a = &mut self.agents;
        a.tool[i] = a.tool[i].max(0.8 * self.rng.unit());
        (a.load[i], a.rock[i], a.ore[i]) = (1.0, what >= 3, what == 5);
        a.cut[i] = if what == 4 { 1.0 } else { 0.0 };
        if self.rng.unit() < IRON_ODDS {
            (a.tool[i], a.iron[i], a.points[i], a.tips[i]) =
                (1.0, 1.0, QUIVER * self.rng.unit(), 1.0);
        }
    }

    /// The tiles of so many plants with something on them, those nearest to i.
    fn plants_near(&self, i: usize, some: usize) -> Vec<usize> {
        let (x, y) = self.map.grid.place(self.tile(i));
        let far = |t: usize| {
            let (tx, ty) = self.map.grid.place(t);
            (tx - x).pow(2) + (ty - y).pow(2)
        };
        let mut near: Vec<(i32, usize)> = (0..self.plants.len())
            .filter(|&f| self.plants.biomass[f] > 0.5)
            .map(|f| self.plants.tile[f] as usize)
            .filter(|&t| self.tiles.work[t] < 0 && self.tiles.home[t] < 0)
            .map(|t| (far(t), t))
            .filter(|&(far, _)| far <= NEARBY * NEARBY)
            .collect();
        near.sort();
        near.into_iter().take(some).map(|(_, t)| t).collect()
    }

    /// The nearest tile where i could build.
    fn building_place(&self, i: usize) -> Option<usize> {
        if self.on_plan {
            let lot = self.best_lot_within(NEARBY, Some(i), self.tile(i), |t| self.carries_home(t) >= HOUSE);
            return lot.and_then(|lot| self.map.grid.tile(lot.x, lot.y));
        }
        let (x, y) = self.map.grid.place(self.tile(i));
        (0..=NEARBY)
            .flat_map(|far| {
                (-far..=far).flat_map(move |dy| (-far..=far).map(move |dx| (far, dx, dy)))
            })
            .filter(|&(far, dx, dy)| dx.abs().max(dy.abs()) == far)
            .filter_map(|(_, dx, dy)| self.map.grid.tile(x + dx, y + dy))
            .find(|&t| {
                self.map.kind[t] > FRESH
                    && self.map.kind[t] != SNOW
                    && self.home_on(t).is_none()
                    && (!self.on_grid || self.could_found(t))
                    && self.carries_home(t) >= HOUSE
            })
    }

    /// The look of some plant that grows here.
    pub(super) fn common_food(&mut self) -> u8 {
        let there: Vec<usize> =
            (0..self.plants.len()).filter(|&f| self.plants.biomass[f] > 0.0).collect();
        if there.is_empty() {
            return 0;
        }
        self.plants.look[there[self.rng.below(there.len())]]
    }
}
