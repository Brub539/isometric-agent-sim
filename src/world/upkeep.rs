//! Upkeep: what has come loose in a village is put in its place, what is worn is mended before it falls, and what
//! somebody began and left is finished. It is the trade of the maintainer, who takes little skill, so it is a way in for
//! people without a trade. The planner of the village points out what is most pressing, like any other work on the board.
//!
//! A carrier brings what somebody has a use for (`World::wants`) from wherever that is to be had. A maintainer puts away
//! what lies where nobody has a use for it, and brings a builder what the home that is being built takes.

use super::goods::Spot;
use super::mines::Ware;
use super::owners::Whose;
use crate::constants::*;
use crate::simulation::World;

/// Something that a maintainer would see to, and how much it presses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chore {
    pub press: f64,
    pub goal: u8,
    pub tile: usize,
    /// Whose home it is, a row.
    pub person: Option<usize>,
    /// What is to be put away, from where, and how many times one has to walk for it.
    pub load: Option<(Good, usize, i32)>,
}

impl Chore {
    fn work(press: f64, goal: u8, tile: usize, person: Option<usize>) -> Self {
        Chore { press, goal, tile, person, load: None }
    }
}

impl World {
    /// How many maintainers a village of this size has work for.
    pub fn maintainers_wanted(&self, v: usize) -> usize {
        1 + (self.villages.grown[v] / MAINTAINERS_OF).max(0) as usize
    }

    /// Those of village v whose trade it is.
    pub fn maintainers(&self, v: usize) -> usize {
        let a = &self.agents;
        (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.trade[i] == UPKEEP as i8).count()
    }

    pub(super) fn has_its_maintainers(&self, v: usize) -> bool {
        self.maintainers(v) >= self.maintainers_wanted(v)
    }

    /// Is job k upkeep, and i at it?
    pub(crate) fn keeps_up(&self, i: usize) -> bool {
        self.job_of(i).is_some_and(|k| self.jobs.upkeep[k])
    }

    /// Whoever has kept a village in order for some days can go on to a trade that takes more skill.
    pub(super) fn may_move_on(&self, i: usize) -> bool {
        self.agents.trade[i] == UPKEEP as i8 && self.tick - self.agents.trade_since[i] >= MOVES_ON
    }

    /// Is one of the maintainers of village v up and about? They see for themselves what there is to do.
    pub(super) fn maintainer_looks(&self, v: usize) -> bool {
        let a = &self.agents;
        let up = |i: usize| a.energy[i] > 0.0 && a.asleep[i] <= 0 && a.village[i] == v as i32 && a.trade[i] == UPKEEP as i8;
        self.light() > 0.05 && (0..a.len()).any(up)
    }

    /// Everything that is to be seen is pointed out at once.
    pub(super) fn point_out_chores(&mut self, v: usize, i: usize, pay: f64) {
        for _ in 0..LOOKS_AT_ONCE {
            let board = self.board_of(v);
            if !self.offer_upkeep(v, i, pay, &board) {
                return;
            }
        }
    }

    /// The planner i offers what presses most, as far as the maintainers of the village can see to it: something to mend or
    /// to finish, and beside that something to put away.
    pub(super) fn offer_upkeep(&mut self, v: usize, i: usize, pay: f64, board: &[usize]) -> bool {
        let mine: Vec<usize> = board.iter().copied().filter(|&k| self.jobs.upkeep[k]).collect();
        let most = CHORES_EACH * self.maintainers_wanted(v);
        let tidies = mine.iter().filter(|&&k| self.jobs.goal[k] == CARRY).count();
        let puts_away = tidies < most / 2;
        let mends = mine.len() - tidies < most - most / 2;
        let next = mends.then(|| self.to_be_mended(v, board)).flatten();
        let next = next.or_else(|| puts_away.then(|| self.to_be_put_away(v, board)).flatten());
        let Some(c) = next else { return false };
        let turns = self.to_spare(v) < 1.0;
        let wage = pay * if c.goal == MAKE_PEN { PEN_PAYS } else { CHORE_PAYS };
        let k = match c.load {
            Some((good, from, walks)) => self.offer_errand(i, good, Some(Spot::Ground(from)), c.tile, wage, walks),
            None => self.offer_work(i, c.goal, c.tile, c.person, wage, false, 1),
        };
        let Some(k) = k else { return false };
        (self.jobs.upkeep[k], self.jobs.turns[k]) = (true, turns);
        self.jobs.skill[k] = self.best_at(v, Some(UPKEEP));
        true
    }

    /// Has somebody broken the door of home h?
    pub fn door_is_broken(&self, h: usize) -> bool {
        self.homes.strength[h] >= HUT && self.homes.door[h] < BROKEN_DOOR * self.sound_door(h)
    }

    /// Is home h so worn, or its door so broken, that somebody should see to it?
    fn is_worn(&self, h: usize) -> bool {
        self.homes.strength[h] < MENDED_FROM || self.door_is_broken(h)
    }

    /// Is there anything left to mend at home h for whoever keeps the village in order? To make a house of it is for others.
    pub(crate) fn wants_mending(&self, h: usize) -> bool {
        self.homes.strength[h] < SOUND_HUT - SLIGHT || self.homes.door[h] < self.sound_door(h) - 1e-6
    }

    /// Is anybody at the home or the fence on this tile already?
    fn is_seen_to(&self, t: usize, goals: &[u8]) -> bool {
        let a = &self.agents;
        (0..a.len()).any(|j| a.goal_at[j] >= 0 && a.energy[j] > 0.0 && goals.contains(&a.goal[j]) && self.heart(a.goal_at[j] as usize) == t)
    }

    /// What is worn or was left half done in village v and presses most.
    fn to_be_mended(&self, v: usize, board: &[usize]) -> Option<Chore> {
        let on = |t: usize| board.iter().any(|&k| self.jobs.tile[k] as usize == t && matches!(self.jobs.goal[k], SETTLE | RAISE | MAKE_PEN));
        let mut all: Vec<Chore> = vec![];
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0) {
            let (t, s) = (self.homes.tile[h] as usize, self.homes.strength[h]);
            let ours = self.homes.village[h] == v as i32;
            if ours && self.homes.what[h] > 0 {
                if self.homes.sound[h] && self.lacks_work(h) && !on(t) {
                    all.push(Chore::work(1.0 + (WANTS_MENDING - self.share_up(h)), RAISE, t, None));
                }
                continue;
            }
            if !self.is_worn(h) || on(t) {
                continue;
            }
            if ours {
                all.push(Chore::work(2.0 + (SOUND_HUT - s), SETTLE, t, None));
                continue;
            }
            // The family has to live there. An empty hut is for whoever moves in.
            let Some(j) = self.row_of(self.homes.owner[h]).filter(|&j| self.agents.village[j] == v as i32 && self.agents.home[j] == t as i32) else { continue };
            let left = self.tick - self.homes.done[h].max(self.homes.since[h]) > LEFT_ALONE;
            if s < HUT && !left || self.is_seen_to(t, &[SETTLE, MASON]) {
                continue;
            }
            // A door that no longer shuts comes before one that still does, and what is nearly done before what is hardly begun.
            // A door that thieves broke lets in everybody, and comes first.
            let press = if s >= HUT && self.door_is_broken(h) {
                1.5
            } else if s < HUT { 0.5 + 0.5 * s / HUT } else { (SOUND_HUT - s) / (SOUND_HUT - HUT) };
            all.push(Chore::work(press, SETTLE, t, Some(j)));
        }
        for p in (0..self.pens.len()).filter(|&p| self.pens[p].house >= 0) {
            let (t, house) = (self.in_pen(p), self.pens[p].house);
            let ours = (0..self.agents.len()).any(|j| self.agents.energy[j] > 0.0 && self.agents.house[j] == house && self.agents.village[j] == v as i32);
            let stands = self.pen_stands(p);
            let keeps = || (0..self.animals.len()).any(|a| self.animals.food[a] > 0.0 && self.animals.owner[a] == house);
            if ours && stands < 1.0 && stands >= PEN_WORTH_IT && !on(t) && keeps() && !self.someone_fences(house) {
                // Cattle get out through a gap, and then there is nothing to keep.
                all.push(Chore::work(1.0 + 0.3 * stands, MAKE_PEN, t, None));
            }
        }
        for k in (0..self.lines.len()).filter(|&k| self.lines[k].village == self.villages.number[v]) {
            let t = self.lines[k].mouth as usize;
            let on = board.iter().any(|&j| self.jobs.tile[j] as usize == t && self.jobs.goal[j] == LAY_TRACK);
            if !on && self.worn_track(k) && self.wants_hands(LAY_TRACK, t) > 0 {
                // A cart that can't get through leaves the ore at the mine.
                all.push(Chore::work(if self.is_whole(k) { 0.6 } else { 1.2 }, LAY_TRACK, t, None));
            }
        }
        self.first_in_reach(v, all)
    }

    fn someone_fences(&self, house: i32) -> bool {
        let a = &self.agents;
        (0..a.len()).any(|j| a.energy[j] > 0.0 && a.house[j] == house && a.goal[j] == MAKE_PEN && a.goal_at[j] >= 0)
    }

    /// The most pressing of these, as far as the village goes.
    fn first_in_reach(&self, v: usize, all: Vec<Chore>) -> Option<Chore> {
        let (x, y) = self.map.grid.centre(self.villages.tile[v] as usize);
        let far = |t: usize| {
            let (a, b) = self.map.grid.centre(t);
            (a - x).hypot(b - y)
        };
        let near = all.into_iter().filter(|c| far(c.tile) <= VILLAGE_REACH && c.load.is_none_or(|l| far(l.1) <= VILLAGE_REACH));
        near.max_by(|p, q| p.press.total_cmp(&q.press).then(q.tile.cmp(&p.tile)))
    }

    /// What lies about in village v, and where it belongs: wood at the home that is being built, a family's own wood by its
    /// wall, and the rest on the stacks of the green; weapons that nobody claims in the store.
    fn to_be_put_away(&self, v: usize, board: &[usize]) -> Option<Chore> {
        let store = self.villages.tile[v] as usize;
        let on = |t: usize, good: Good| {
            let from = Spot::Ground(t).code();
            board.iter().any(|&k| self.jobs.goal[k] == CARRY && self.jobs.from[k] == from && self.jobs.good[k] == good as u8)
        };
        let (x, y) = self.map.grid.place(store);
        let far = |t: usize, n: usize| {
            let ((a, b), (c, d)) = (self.map.grid.place(t), self.map.grid.place(n));
            (a - c).abs().max((b - d).abs())
        };
        let in_village = |t: usize| {
            let (a, b) = self.map.grid.place(t);
            (a - x).abs().max((b - y).abs()) <= TIDIES_WITHIN
        };
        let mut all = vec![];
        let sites = self.sites_that_lack_wood(v);
        for &t in &self.heaps {
            let t = t as usize;
            if !in_village(t) || self.home_on(t).is_some() {
                continue;
            }
            // Somebody is at it, or has just put it down to come back for it.
            if self.is_stood_by(t) {
                continue;
            }
            let (wood, whose, in_place) = (self.tiles.heap_wood[t], Whose::from(self.tiles.heap_whose[t]), self.meant_for(t) == GREEN);
            let free = match whose {
                Whose::House(house) => !self.lives(house),
                Whose::Person(uid) | Whose::Craft(uid) => self.row_of(uid).is_none(),
                Whose::Village(n) => n == self.villages.number[v],
                Whose::Nobody => true,
            };
            let walks = |some: f64| (some.ceil() as i32).clamp(1, WALKS);
            if wood >= WORTH_TIDYING && !on(t, Good::Wood) {
                let site = sites.iter().copied().filter(|&s| free && !board.iter().any(|&k| self.jobs.upkeep[k] && self.jobs.goal[k] == CARRY && self.jobs.tile[k] as usize == s));
                let site = site.map(|s| (far(s, t), s)).min().filter(|s| s.0 <= AT_A_SITE);
                let (press, to) = match (site, whose) {
                    (Some((_, s)), _) => (1.0, Some(s)),
                    (None, _) if in_place => (0.0, None),
                    (None, Whose::House(house)) if !free => (0.4, self.hut_of(house, v).filter(|&n| self.room_for(Good::Wood, Spot::Home(n)) >= 1.0 && self.homes.wood[self.home_on(n).unwrap()] < WOODPILE - 1.0)),
                    _ => (0.5, self.stack_for(v, Ware::Wood)),
                };
                if let Some(to) = to {
                    all.push(Chore { press: press + 0.02 * wood, goal: CARRY, tile: to, person: None, load: Some((Good::Wood, t, walks(wood))) });
                }
            }
            for (good, ware, some) in [(Good::Stone, Ware::Stone, self.tiles.heap_stone[t]), (Good::Ore, Ware::Ore, self.tiles.heap_ore[t])] {
                if some >= WORTH_TIDYING && free && !in_place && !on(t, good) {
                    if let Some(to) = self.stack_for(v, ware) {
                        all.push(Chore { press: 0.3 + 0.02 * some, goal: CARRY, tile: to, person: None, load: Some((good, t, walks(some))) });
                    }
                }
            }
        }
        if self.storehouse(v).is_some() {
            for k in 0..self.arms.len() {
                let t = self.arms.tile[k] as usize;
                let lies = self.tiles.arms[t] == k as i32 && self.home_on(t).is_none() && in_village(t);
                if lies && self.amount(Good::Gear, Spot::Ground(t)) > 0.0 && self.arms.whose[k] == 0 && !on(t, Good::Gear) && !self.is_stood_by(t) {
                    all.push(Chore { press: 0.45 - 0.005 * far(t, store) as f64, goal: CARRY, tile: store, person: None, load: Some((Good::Gear, t, 1)) });
                }
            }
        }
        self.first_in_reach(v, all)
    }

    fn lives(&self, house: i32) -> bool {
        (0..self.agents.len()).any(|j| self.agents.energy[j] > 0.0 && self.agents.house[j] == house)
    }

    /// Does anybody stand there, or is anybody on the way to it?
    fn is_stood_by(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.centre(t);
        let mut by = false;
        let near = |j: usize| (self.agents.x[j] - x).hypot(self.agents.y[j] - y) <= 1.5;
        self.crowd.each(x, y, 1.5, |j| by |= near(j) && self.agents.energy[j] > 0.0 && self.agents.asleep[j] <= 0);
        by
    }

    /// The hut of a family of village v.
    fn hut_of(&self, house: i32, v: usize) -> Option<usize> {
        let of = |h: &usize| self.homes.house[*h] == house && self.homes.strength[*h] >= HUT && self.homes.village[*h] < 0;
        let h = (0..self.homes.len()).find(of)?;
        let ours = self.row_of(self.homes.owner[h]).is_some_and(|j| self.agents.village[j] == v as i32);
        ours.then_some(self.homes.tile[h] as usize)
    }

    /// Homes of village v that somebody is at without trees at the door, and that want more wood than lies there.
    fn sites_that_lack_wood(&self, v: usize) -> Vec<usize> {
        let fits = |h: &usize| {
            let (h, t) = (*h, self.homes.tile[*h] as usize);
            let begun = self.homes.strength[h] > 0.0 && self.homes.strength[h] < HUT && self.homes.what[h] == 0;
            let ours = || self.row_of(self.homes.owner[h]).is_some_and(|j| self.agents.village[j] == v as i32);
            begun && !self.map.wood_at(t) && self.tiles.heap_wood[t] < 1.0 && ours()
        };
        (0..self.homes.len()).filter(fits).map(|h| self.homes.tile[h] as usize).collect()
    }

    /// Puts weapons on i's shoulder, or from there into the store or on the ground. Returns 1 if it did.
    pub(super) fn shift_gear(&mut self, from: Spot, to: Spot) -> f64 {
        match (from, to) {
            (Spot::Ground(t) | Spot::Home(t), Spot::Hands(uid)) => {
                let (Some(i), Some(k)) = (self.row_of(uid), self.arms_on(t)) else { return 0.0 };
                let g = &mut self.arms;
                self.agents.bundle[i] = [g.spear[k], g.bow[k], g.shield[k], g.arrows[k]];
                (g.spear[k], g.bow[k], g.shield[k], g.arrows[k]) = (0.0, 0.0, 0.0, 0.0);
                1.0
            }
            (Spot::Hands(uid), Spot::Ground(t) | Spot::Home(t)) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                let has = std::mem::take(&mut self.agents.bundle[i]);
                let store = self.home_on(t).and_then(|h| self.store_of(h).map(|v| (h, v)));
                let k = self.arms_row(t);
                // The best of each kind lies at hand, and a second one that is still good leans beside it.
                let g = &mut self.arms;
                let mut second = has;
                for (mine, there) in second.iter_mut().zip([&mut g.spear[k], &mut g.bow[k], &mut g.shield[k]]) {
                    if *mine > *there {
                        std::mem::swap(mine, there);
                    }
                }
                g.arrows[k] = (g.arrows[k] + has[3]).min(2.0 * QUIVER);
                if let Some((h, v)) = store {
                    (g.whose[k], g.since[k]) = (Whose::Village(self.villages.number[v]).code(), self.tick);
                    let rack = &mut self.villages.rack[v];
                    let worst = rack.iter_mut().min_by(|p, q| p.total_cmp(q)).unwrap();
                    if second[0] >= STILL_GOOD && second[0] > *worst {
                        std::mem::swap(worst, &mut second[0]);
                    }
                    // What is no good any more goes to the firewood.
                    let broken = second[..3].iter().filter(|s| **s > 0.0).count() as f64;
                    self.homes.wood[h] = (self.homes.wood[h] + BROKEN_BURNS * broken).min(WOODPILE);
                }
                1.0
            }
            _ => 0.0,
        }
    }

    /// Where somebody took the spear that lay at hand in a store, the next one takes its place.
    pub(super) fn fill_racks(&mut self) {
        for v in (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).collect::<Vec<_>>() {
            let best = (0..ON_A_RACK).max_by(|&p, &q| self.villages.rack[v][p].total_cmp(&self.villages.rack[v][q])).unwrap();
            if self.villages.rack[v][best] <= 0.0 || self.storehouse(v).is_none() {
                continue;
            }
            let k = self.arms_row(self.villages.tile[v] as usize);
            if self.arms.spear[k] < self.villages.rack[v][best] {
                std::mem::swap(&mut self.arms.spear[k], &mut self.villages.rack[v][best]);
                (self.arms.whose[k], self.arms.since[k]) = (Whose::Village(self.villages.number[v]).code(), self.tick);
            }
        }
    }
}
