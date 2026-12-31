//! What a village does as one, by custom: people who live around an empty hut make it their store, and
//! whoever they trust most looks at what is missing and offers work for it. Nobody has to take any, and nobody
//! has to bring anything. This much is written; whether it is of use to them people find out by themselves.

use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

/// Ticks that a piece of work takes at the place itself, and what is paid for it at most, in biomass.
pub fn usual(goal: u8) -> (f64, f64) {
    match goal {
        SETTLE => (130.0, 3.0),
        COOPER => (90.0, 2.5),
        FIREWOOD | HAUL_WOOD | WALL | PLANT_TREES => (50.0, 1.4),
        HAUL_STONE | HAUL_ORE | MASON => (90.0, 2.5),
        _ => (SHIFT, 5.0),
    }
}

impl World {
    /// A custom of those who can have villages at all: where enough families live around a hut that nobody owns,
    /// it is the store of all of them from then on.
    pub(crate) fn found_villages(&mut self) {
        if !self.set.has(VILLAGES) || self.tick % self.every(VILLAGE_EVERY) != 0 {
            return;
        }
        let empty = |h: &usize| self.homes.owner[*h] < 0 && self.homes.village[*h] < 0 && self.homes.strength[*h] >= HUT;
        for h in (0..self.homes.len()).filter(empty).collect::<Vec<_>>() {
            let (x, y) = self.map.grid.centre(self.homes.tile[h] as usize);
            let far = |t: u32| {
                let (vx, vy) = self.map.grid.centre(t as usize);
                (vx - x).hypot(vy - y)
            };
            let v = &self.villages;
            if (0..v.len()).any(|k| v.number[k] >= 0 && far(v.tile[k]) < 2.0 * VILLAGE_REACH) {
                continue;
            }
            let a = &self.agents;
            let near = |i: &usize| (a.x[*i] - x).hypot(a.y[*i] - y) <= VILLAGE_REACH / 2.0;
            let grown = |i: &usize| a.energy[*i] > 0.0 && a.age[*i] >= ADULT && a.village[*i] < 0;
            let people: Vec<usize> = (0..a.len()).filter(|i| grown(i) && near(i)).collect();
            let mut families: Vec<i32> = people.iter().map(|&i| a.house[i]).collect();
            families.sort_unstable();
            families.dedup();
            if people.len() < FOUNDERS || families.len() < FOUNDING_FAMILIES {
                continue;
            }
            // Whoever is known best by the others speaks for all of them.
            let trust = |i: usize| people.iter().filter(|&&j| j != i).map(|&j| self.knows(i, j)).sum::<f32>();
            let first = people.iter().copied().max_by(|&i, &j| trust(i).total_cmp(&trust(j)).then(j.cmp(&i)));
            if let Some(i) = first {
                self.found_village(i, h);
            }
        }
    }

    /// The planner looks at what the village lacks and offers work: a hut for those who have none, barrels and
    /// better walls for the store.
    pub fn see_to_village(&mut self, v: usize, pay: f64) {
        let (Some(i), Some(h)) = (self.row_of(self.villages.planner[v]), self.storehouse(v)) else { return };
        let board: Vec<usize> = (0..self.jobs.len()).filter(|&k| self.jobs.village[k] == v as i32 && self.jobs.number[k] >= 0).collect();
        let at = self.villages.tile[v] as usize;
        let on = |goal: u8, t: usize| board.iter().any(|&k| self.jobs.goal[k] == goal && self.jobs.tile[k] as usize == t);
        if board.len() >= 5 || self.to_spare(v) < 1.0 {
            return;
        }
        if self.homes.barrels[h] < 4.0 && self.stored(v) > BARREL * (1.0 + self.homes.barrels[h].floor()) && !on(COOPER, at) {
            self.offer_work(i, COOPER, at, None, pay * usual(COOPER).1, false, 1);
            return;
        }
        if let Some(j) = self.homeless(v, &board) {
            if let Some(t) = plot(self, v, &board) {
                self.offer_work(i, SETTLE, t, Some(j), pay * usual(SETTLE).1, false, 1);
            }
            return;
        }
        if !board.iter().any(|&k| self.jobs.goal[k] == PLANT_TREES) {
            if let Some(t) = self.lacks_trees(at) {
                self.offer_work(i, PLANT_TREES, t, None, pay * usual(PLANT_TREES).1, false, 1);
                return;
            }
        }
        if self.homes.strength[h] < SOUND_HUT - 0.2 && !on(SETTLE, at) {
            self.offer_work(i, SETTLE, at, None, pay * usual(FIREWOOD).1, false, 1);
        }
    }

    /// Where trees could be set, if there are fewer around the store than people use up.
    fn lacks_trees(&self, at: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(at);
        let near = || (-WOODS_NEAR..=WOODS_NEAR).flat_map(|b| (-WOODS_NEAR..=WOODS_NEAR).map(move |a| (a, b)));
        let tile = |(a, b): (i32, i32)| self.map.grid.tile(x + a, y + b);
        let trees: f64 = near().filter_map(tile).map(|t| self.tiles.trees[t]).sum();
        if trees >= WOODS_WANTED {
            return None;
        }
        self.bare_ground(at)
    }

    /// The nearest ground around the store where trees would grow and there are none, but not at the door.
    fn bare_ground(&self, at: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(at);
        let near = || (-WOODS_NEAR..=WOODS_NEAR).flat_map(|b| (-WOODS_NEAR..=WOODS_NEAR).map(move |a| (a, b)));
        let tile = |(a, b): (i32, i32)| self.map.grid.tile(x + a, y + b);
        let outside = near().filter(|(a, b)| a.abs().max(b.abs()) >= 3);
        let fit = outside.filter_map(|d| tile(d).filter(|&t| self.wants_trees(t) && self.tiles.plant_at[t] < 0).map(|t| (d.0.abs().max(d.1.abs()), t)));
        fit.min().map(|f| f.1)
    }

    /// Whoever watches asks something of the village whose store stands on tile t. 6: the hut there becomes a store,
    /// if enough people would belong to it. 7: so does the hut on the island that most would belong to.
    /// 10 to 13: its planner offers work, a hut for a family without one, a barrel, better walls for the store, or
    /// a guard; 14: all offers are taken back; 15: it offers to have trees set; 16: food falls
    /// into the store from outside. 20 to 23: the planners offer nothing
    /// of their own accord any more, or work for half, the usual or double pay. False if that can't be.
    pub fn ask(&mut self, what: usize, t: usize) -> bool {
        if what == 6 || what == 7 {
            let best = || (0..self.homes.len()).map(|h| self.homes.tile[h] as usize).max_by_key(|&t| (self.would_join(t), t));
            let place = if what == 7 { best() } else { Some(t) };
            return place.is_some_and(|t| self.would_join(t) >= A_VILLAGE && self.dedicate_by_hand(t));
        }
        let Some(v) = self.home_on(t).and_then(|h| self.store_of(h)) else { return false };
        let Some(i) = self.row_of(self.villages.planner[v]) else { return false };
        let board: Vec<usize> = (0..self.jobs.len()).filter(|&k| self.jobs.village[k] == v as i32 && self.jobs.number[k] >= 0).collect();
        let much = if self.pays > 0.0 { self.pays } else { 1.0 };
        let pay = |goal: u8| much * usual(goal).1;
        match what {
            10 => {
                let found = self.homeless(v, &board).zip(plot(self, v, &board));
                found.is_some_and(|(j, t)| self.offer_work(i, SETTLE, t, Some(j), pay(SETTLE), false, 1).is_some())
            }
            11 => self.offer_work(i, COOPER, t, None, pay(COOPER), false, 1).is_some(),
            12 => self.offer_work(i, SETTLE, t, None, pay(FIREWOOD), false, 2).is_some(),
            13 => self.offer_work(i, GUARD, t, None, pay(GUARD), true, 1).is_some(),
            15 => self.bare_ground(t).is_some_and(|n| self.offer_work(i, PLANT_TREES, n, None, pay(PLANT_TREES), false, 1).is_some()),
            16 => {
                let (look, whose) = (self.common_food(), self.whose_store(v));
                self.lay_for(t, Food { look, amount: GIFT, toxin: 0.0, bitter: 0.0, dry: 0.0 }, whose);
                true
            }
            14 => {
                board.iter().for_each(|&k| self.withdraw(k));
                !board.is_empty()
            }
            20..=23 => {
                self.pays = [0.0, 0.5, 1.0, 2.0][what - 20];
                true
            }
            _ => false,
        }
    }

    /// A grown member of village v whose family has no hut, and for whom nobody is building yet.
    fn homeless(&self, v: usize, board: &[usize]) -> Option<usize> {
        let a = &self.agents;
        let housed = |house: i32| (0..a.len()).any(|j| a.house[j] == house && a.energy[j] > 0.0 && a.home[j] >= 0 && self.roof(a.home[j] as usize) >= HUT);
        let meant = |house: i32| board.iter().any(|&k| self.row_of(self.jobs.person[k]).is_some_and(|j| a.house[j] == house));
        (0..a.len()).find(|&j| {
            a.energy[j] > 0.0 && a.age[j] >= ADULT && a.village[j] == v as i32 && !housed(a.house[j]) && !meant(a.house[j])
        })
    }
}

/// Dry ground near the store of village v where nothing stands and wood is not far.
fn plot(w: &World, v: usize, board: &[usize]) -> Option<usize> {
    let (x, y) = w.map.grid.place(w.villages.tile[v] as usize);
    let mut best = None;
    for (dx, dy) in (-10i32..=10).flat_map(|dy| (-10i32..=10).map(move |dx| (dx, dy))) {
        let Some(t) = w.map.grid.tile(x + dx, y + dy) else { continue };
        let far = dx.abs().max(dy.abs());
        let dry = w.map.kind[t] > FRESH && w.map.kind[t] != SNOW && w.map.kind[t] != ROCK;
        let bare = w.home_on(t).is_none() && w.may_begin_home(t) && w.tiles.plant_at[t] < 0 && w.map.wood[t] >= 0;
        if far < 2 || !dry || !bare || board.iter().any(|&k| w.jobs.tile[k] as usize == t) {
            continue;
        }
        let (tx, ty) = w.map.grid.place(t);
        let (wx, wy) = w.map.grid.place(w.map.wood[t] as usize);
        let cost = far + 2 * (tx - wx).abs().max((ty - wy).abs());
        if best.is_none_or(|b: (i32, usize)| cost < b.0) {
            best = Some((cost, t));
        }
    }
    best.map(|b| b.1)
}
