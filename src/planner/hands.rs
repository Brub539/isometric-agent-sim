//! Rules for life in a village: bringing food to the store, fetching what is due, taking work for pay when it
//! brings more than looking for food does, and a planner who sees what is missing. They show whether such a
//! village can work at all, before anybody has learned it.

use super::Planner;
use crate::agent::hands::Source;
use crate::constants::*;
use crate::goals::Do;
use crate::simulation::World;
use crate::world::council::usual;
use crate::world::sunlight::brightness;

/// Tiles from the store at which somebody with time turns back.
const STRAYS: f64 = 12.0;

/// What a village does about work.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Customs {
    /// Does the planner offer work, and what of the usual pay at most?
    pub jobs: bool,
    pub pay: f64,
    /// Work is done for nothing but thanks, by whoever has time.
    pub unpaid: bool,
    /// Of the time in which somebody has enough of everything, the share in which it gathers for the store.
    pub gives: f64,
    /// Do its own people take no more than their due?
    pub honest: bool,
    /// So much is handed out for nothing to each grown member at the start of a day.
    pub handout: f64,
}

impl Default for Customs {
    fn default() -> Self {
        Customs { jobs: true, pay: 1.0, unpaid: false, gives: 0.3, honest: true, handout: 0.0 }
    }
}

/// What somebody knows of its own work: how much food a tick of looking for it has brought of late.
#[derive(Clone, Copy)]
pub(super) struct Yield {
    found: f64,
    ticks: f64,
    had: f64,
}

/// Before one has learned better: an armful in ninety ticks.
pub(super) const GUESS: Yield = Yield { found: 1.5, ticks: 90.0, had: 0.0 };

impl Planner {
    /// One action for every row, for people who live in a village by these customs.
    pub fn live(&mut self, w: &mut World, how: &Customs, out: &mut Vec<u8>) {
        self.decide(w, out);
        self.oversee(w, how, out);
    }

    /// The village life of people who otherwise do as in `out`, whoever decided that: only who has time leaves
    /// that for the store and for work.
    pub fn oversee(&mut self, w: &mut World, how: &Customs, out: &mut [u8]) {
        self.yields.resize(w.agents.len(), GUESS);
        self.notes.resize(w.agents.len(), super::NEWBORN);
        if how.jobs && w.tick % 25 == 0 {
            (0..w.villages.len()).for_each(|v| w.see_to_village(v, how.pay));
        }
        if how.handout > 0.0 && w.tick % DAY == MORNING % DAY {
            for i in 0..w.agents.len() {
                if let Some(v) = w.village_of(i).filter(|_| w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT) {
                    (w.agents.owed[i], w.agents.owed_by[i]) = (w.agents.owed[i] + how.handout, v as i32);
                }
            }
        }
        for i in 0..w.agents.len() {
            if w.agents.energy[i] <= 0.0 {
                self.yields[i] = GUESS;
                continue;
            }
            self.count_finds(w, i, out[i]);
            let has_had = |v: usize| w.village_of(i) == Some(v) && w.allowance(i, v) < 0.05;
            let of_the_store = w.within_reach(i, w.tile(i)).is_some_and(|(from, _)| from == Source::Pile);
            if how.honest && matches!(out[i], EAT | TAKE) && of_the_store && w.at_store(i).is_some_and(has_had) {
                out[i] = self.wander(w, i);
            }
            if w.agents.asleep[i] <= 0 {
                self.work(w, i, how, out);
            }
        }
    }

    fn count_finds(&mut self, w: &World, i: usize, act: u8) {
        let y = &mut self.yields[i];
        let has = w.agents.gut[i] + w.agents.held[i];
        let looks = w.agents.goal_at[i] < 0 && matches!(act, 1..=8 | EAT | TAKE);
        if looks {
            let more = (has - y.had).max(0.0);
            (y.found, y.ticks) = (0.997 * y.found + more, 0.997 * y.ticks + 1.0);
        }
        y.had = has;
    }

    /// Food that a tick of looking for it brings i, as far as it knows.
    pub fn finds(&self, i: usize) -> f64 {
        let y = self.yields.get(i).unwrap_or(&GUESS);
        y.found / y.ticks
    }

    fn work(&mut self, w: &mut World, i: usize, how: &Customs, out: &mut [u8]) {
        let a = &w.agents;
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        let t = w.tile(i);
        let pressed = full < 0.3
            || a.water[i] < 0.35 * WATER_FULL
            || a.tired[i] > 0.7
            || a.hurt[i] > a.felt[i] + 0.05
            || w.air(t, w.light()) < w.critical(i) - 15.0 && brightness(w.tick) < 0.2;
        if a.goal_at[i] >= 0 {
            if !pressed {
                if let Do::Act(act) = self.goes_on(w, i) {
                    out[i] = act;
                    return;
                }
            } else {
                w.job_ends(i, false);
                (w.agents.goal_at[i], w.agents.seeks[i], w.agents.makes[i]) = (-1, 0, 0);
            }
        }
        let a = &w.agents;
        let free = full > 0.5 && a.water[i] > 0.5 * WATER_FULL && a.tired[i] < 0.55 && brightness(w.tick) > 0.2;
        if pressed || !free || a.age[i] < ADULT || a.mate[i] >= 0 && a.wants[i] > 0 || (w.tick + i as i32) % 8 != 0 {
            return;
        }
        if self.hungry_child(w, i, 0.5).is_some() {
            return;
        }
        self.takes_up(w, i, how, full, out[i]);
        if w.agents.goal_at[i] >= 0 {
            out[i] = match self.goes_on(w, i) {
                Do::Act(act) => act,
                _ => REST,
            };
        }
    }

    fn goes_on(&mut self, w: &mut World, i: usize) -> Do {
        let next = w.pursue(i);
        if !matches!(next, Do::Act(_)) {
            w.job_ends(i, next == Do::Done);
            if next == Do::Stuck {
                w.fails(i);
            }
            let gathered = w.agents.goal[i] == GATHER && w.agents.held[i] > 0.5 * w.arms_full(i);
            (w.agents.goal_at[i], w.agents.seeks[i], w.agents.makes[i]) = (-1, 0, 0);
            // What was gathered for the store goes there.
            if let Some(v) = w.village_of(i).filter(|_| gathered) {
                w.begin_goal(i, PUT_BY, w.villages.tile[v] as usize, None);
                return w.pursue(i);
            }
        }
        next
    }

    /// With time on its hands: fetch what is due, work for pay if that brings more than looking for food, or
    /// gather for the store.
    fn takes_up(&mut self, w: &mut World, i: usize, how: &Customs, full: f64, act: u8) {
        let owed = usize::try_from(w.agents.owed_by[i]).ok().filter(|&v| w.agents.owed[i] > 0.0 && w.stored(v) > 0.1);
        if let Some(v) = owed {
            if w.agents.held[i] < 0.3 && (w.agents.owed[i] >= 1.2 && full < 0.8 || w.agents.owed[i] > 4.0) {
                return w.begin_goal(i, COLLECT, w.villages.tile[v] as usize, None);
            }
        }
        let own = self.finds(i);
        let idle = act <= 8 && full > 0.8;
        // Whoever has enough doesn't need the pay today, and takes less for its time.
        let least = if idle { 0.5 * own } else { own };
        let mut best = None;
        for k in 0..w.jobs.len() {
            let goal = w.jobs.goal[k];
            if !w.can_be_hired(i, k) || w.agents.failed[i] == goal && w.tick < w.agents.failed_until[i] || w.agents.owed[i] > 6.0 {
                continue;
            }
            let (x, y) = w.map.grid.centre(w.jobs.tile[k] as usize);
            let way = (x - w.agents.x[i]).hypot(y - w.agents.y[i]) / 0.6;
            let brings = w.jobs.offers[k] / (usual(goal).0 + 1.5 * way);
            let wanted = if how.unpaid { if idle { 1.0 } else { 0.0 } } else { brings / least };
            if wanted > 1.0 - how.unpaid as u8 as f64 * 0.5 && best.is_none_or(|(b, _)| wanted > b) {
                best = Some((wanted, k));
            }
        }
        if let Some((_, k)) = best {
            w.take_job(i, k);
            if how.unpaid {
                w.agents.wage[i] = 0.0;
            }
            return;
        }
        let Some(v) = w.village_of(i) else { return };
        if w.agents.held[i] > 0.6 * w.arms_full(i) && full > 0.7 && self.has_enough(w, i) {
            return w.begin_goal(i, PUT_BY, w.villages.tile[v] as usize, None);
        }
        // People of a village live together: with time on their hands they are near by.
        let (x, y) = w.map.grid.centre(w.villages.tile[v] as usize);
        if (x - w.agents.x[i]).hypot(y - w.agents.y[i]) > STRAYS && full > 0.6 {
            let at = usize::try_from(w.agents.home[i]).unwrap_or(beside(w, w.villages.tile[v] as usize));
            return w.begin_goal(i, EXPLORE, at, None);
        }
        if idle && self.rng.unit() < how.gives {
            if let Some(there) = w.food_near(i, SIGHT as f64) {
                w.begin_goal(i, GATHER, there, None);
            }
        }
    }

    /// Is there food for two days at home for each who lives there? Whoever has no home has no use for more.
    fn has_enough(&self, w: &World, i: usize) -> bool {
        let home = usize::try_from(w.agents.home[i]).ok().filter(|&t| w.roof(t) > 0.0);
        home.is_none_or(|t| w.tiles.pile[t] > 4.0)
    }
}

/// Dry ground beside a tile, or the tile itself if there is none.
fn beside(w: &World, t: usize) -> usize {
    let mut found = t;
    w.map.grid.sides(t, |n| {
        if found == t && w.map.kind[n] > FRESH && w.home_on(n).is_none() && w.may_begin_home(n) {
            found = n;
        }
    });
    found
}
