//! How work is passed on. News of an offer starts with whoever made it, is to be had at the store and at the place itself, and goes from
//! one to the next when two of a village pass each other. Whoever stops asks somebody close by who has a hand free to go on, and whoever
//! has begun something that takes more hands calls for them. Who is asked may say no. When something is done the planner hears of it and
//! sees to what comes next. What the village needs goes before what one would like to do for oneself, and after real need, danger and
//! a crying child; and the village feeds those who work for it.

use crate::constants::*;
use crate::simulation::World;

const ROWS: usize = 32 * NEWS;

impl World {
    /// All of this on or off. To be told before anybody lives there.
    pub fn set_passes(&mut self, on: bool) {
        (self.news, self.hails, self.village_first, self.steady, self.feeds_workers) = (on, on, on, on, on);
        self.carries_on &= on;
    }

    /// Does i know that village work k is to be had? Strangers are told at the store or see it, see `can_be_hired`.
    pub fn has_heard(&self, i: usize, k: usize) -> bool {
        if !self.news {
            return self.has_planners && self.is_called_to(i, k) || self.word_got_around(i, k);
        }
        // And whoever was called for it is told by the planner who did.
        let called = || self.has_planners && self.sides && self.is_called_to(i, k);
        let own = || self.agents.had_job[i] == self.jobs.number[k] || self.keeper_of(k) == Some(i) || called();
        k >= ROWS || self.agents.village[i] != self.jobs.village[k] || self.agents.heard[i][k / 32] >> (k % 32) & 1 == 1 || own()
    }

    pub(crate) fn hears_of(&mut self, i: usize, k: usize) {
        if self.news && k < ROWS {
            self.agents.heard[i][k / 32] |= 1 << (k % 32);
        }
    }

    /// A new offer stands in row k. Nobody knows of it yet but those who made it.
    pub(crate) fn begins_news(&mut self, k: usize, by: usize) {
        if self.news && k < ROWS {
            self.agents.heard.iter_mut().for_each(|h| h[k / 32] &= !(1 << (k % 32)));
            self.hears_of(by, k);
        }
    }

    /// Where the people of village v hear what there is to do: its hall, or else its store.
    pub fn news_place(&self, v: usize) -> usize {
        self.office_of(v)
    }

    /// Now and then: those at the store hear of all its offers, those who see a place of what there is to do, and two who pass tell each other.
    /// Who brings word that something is done finds the planner, or somebody at the store who tells.
    pub(crate) fn spread_news(&mut self) {
        if !self.news || self.tick % NEWS_EVERY != 0 || self.villages.tile.is_empty() {
            return;
        }
        let mut offers = vec![[0i32; NEWS]; self.villages.len()];
        let (mut at, mut called) = (vec![], vec![]);
        for k in (0..self.jobs.len().min(ROWS)).filter(|&k| self.jobs.number[k] >= 0) {
            offers[self.jobs.village[k] as usize][k / 32] |= 1 << (k % 32);
            at.push((k, self.jobs.village[k], self.map.grid.centre(self.jobs.tile[k] as usize)));
        }
        let hears = |w: &World, i: usize| w.agents.energy[i] > 0.0 && w.agents.asleep[i] <= 0 && w.agents.village[i] >= 0 && w.agents.age[i] >= HIRED_FROM;
        for i in (0..self.agents.len()).filter(|&i| hears(self, i)).collect::<Vec<_>>() {
            let v = self.agents.village[i] as usize;
            let (x, y) = (self.agents.x[i], self.agents.y[i]);
            let (hx, hy) = self.map.grid.centre(self.news_place(v));
            let there = (hx - x).hypot(hy - y) <= HEARS_AT_STORE;
            let mut knows = if there { offers[v] } else { self.agents.heard[i] };
            for &(k, _, (tx, ty)) in at.iter().filter(|j| j.1 == v as i32) {
                if (tx - x).hypot(ty - y) <= SEES_WORK {
                    knows[k / 32] |= 1 << (k % 32);
                }
            }
            let mut told = self.agents.reports[i] && there;
            let planner = self.villages.planner[v];
            self.each_near(i, TALKING, |j| {
                if self.agents.village[j] == v as i32 && hears(self, j) {
                    (0..NEWS).for_each(|n| knows[n] |= self.agents.heard[j][n]);
                    told |= self.agents.reports[i] && self.agents.uid[j] == planner;
                }
            });
            (0..NEWS).for_each(|n| knows[n] &= offers[v][n]);
            let before = std::mem::replace(&mut self.agents.heard[i], knows);
            // Whoever sits about and hears of something new gets up for it. One is enough for each.
            if self.village_first && self.agents.asked[i] < 0 && self.is_idle(i) {
                let again = (self.tick / NEWS_EVERY + i as i32) % (ASKS_AGAIN / NEWS_EVERY) == 0;
                let news = |k: usize| again || before[k / 32] >> (k % 32) & 1 == 0;
                let knows_it = |k: usize| knows[k / 32] >> (k % 32) & 1 == 1;
                let mine = at.iter().filter(|j| j.1 == v as i32 && knows_it(j.0) && news(j.0) && !called.contains(&j.0));
                let best = mine.map(|j| j.0).filter(|&k| self.jobs.goal[k] != GUARD && self.may_be_hired(i, k)).min_by(|&a, &b| {
                    let far = |k: usize| self.gap_to(i, self.jobs.tile[k] as usize);
                    far(a).total_cmp(&far(b))
                });
                if let Some(k) = best.filter(|_| self.fit_to_help(i)) {
                    called.push(k);
                    (self.agents.asked[i], self.agents.asked_by[i]) = (self.jobs.number[k], -1);
                    self.passed[4] += 1;
                }
            }
            if told || self.agents.reports[i] && self.agents.uid[i] == planner {
                (self.agents.reports[i], self.villages.told[v]) = (false, self.tick);
            }
        }
    }

    /// i has done a piece of work for its village, and will say so.
    pub(crate) fn will_report(&mut self, i: usize) {
        self.agents.reports[i] = self.news;
    }

    /// Is this what somebody does for want of anything that has to be done?
    pub(crate) fn is_idle(&self, i: usize) -> bool {
        self.agents.job[i] < 0 && matches!(self.agents.goal[i], IDLE | VISIT | EXPLORE | PICK_UP | GUARD | LIGHT_FIRE)
    }

    /// i asks somebody close by, who has a hand free, to do job k: to go on with it in its place, or to help. Returns whom.
    pub(crate) fn hails(&mut self, i: usize, k: usize) -> Option<usize> {
        if !self.hails || self.jobs.number[k] < 0 || self.jobs.goal[k] == GUARD || !self.is_open(k) {
            return None;
        }
        let place = self.jobs.tile[k] as usize;
        let mut best: Option<((bool, f64), usize)> = None;
        self.each_near(i, HAILS_FROM, |j| {
            let a = &self.agents;
            let may = a.asleep[j] <= 0 && a.village[j] == self.jobs.village[k] && a.asked[j] < 0 && self.is_idle(j) && self.fit_to_help(j);
            // Nobody does a favour for somebody they can't stand.
            if may && (!self.standing || self.likes(j, i) >= DISLIKES) && self.could_do(j, k) {
                let far = (!self.is_of_trade(k, a.trade[j]), self.gap_to(j, place));
                if best.is_none_or(|b| far < b.0) {
                    best = Some((far, j));
                }
            }
        });
        let j = best?.1;
        self.hears_of(j, k);
        let a = &mut self.agents;
        (a.asked[j], a.asked_by[j], a.bidden[j]) = (self.jobs.number[k], a.uid[i], self.jobs.number[k]);
        // It is said aloud: the page shows it.
        (a.talks_with[i], a.talked_at[i], a.told_of[i], a.told[i]) = (a.uid[j], self.tick, a.uid[j], OF_WORK);
        self.passed[0] += 1;
        Some(j)
    }

    /// i has stopped in the middle of job k. Returns whether somebody else goes on with it.
    pub(crate) fn hands_on(&mut self, i: usize, k: usize) -> bool {
        let goes = self.hails(i, k).is_some();
        if goes {
            self.agents.had_job[i] = -1;
            self.passed[1] += 1;
        }
        goes
    }

    /// Is i being asked just now?
    pub(crate) fn is_hailed(&self, i: usize) -> bool {
        self.agents.asked[i] >= 0
    }

    /// i was asked to do something, and sets out for it if it still can. True if it did.
    pub fn answers(&mut self, i: usize, why: u8) -> bool {
        let number = std::mem::replace(&mut self.agents.asked[i], -1);
        // A child that cries comes before whoever calls for help.
        let calls = why == CALLED && self.agents.helped[i] < 0 || matches!(why, DONE | STUCK | RESTLESS | NEW_HOUR);
        if number < 0 || !calls || self.agents.job[i] >= 0 {
            return false;
        }
        let k = (0..self.jobs.len()).find(|&k| self.jobs.number[k] == number);
        let goes = k.is_some_and(|k| self.sets_to(i, k));
        self.passed[2] += goes as u32;
        goes
    }

    /// Has i somebody to look after first: a child at the breast or on the way, a partner beside it who wants one too,
    /// or for a woman that she could have one now? With them at work far from home a twentieth fewer were born.
    fn has_a_child_in_mind(&self, i: usize) -> bool {
        let a = &self.agents;
        let nurses = || a.female[i] && a.children[i] > 0 && (0..a.len()).any(|j| a.energy[j] > 0.0 && a.mother[j] == a.uid[i] && a.age[j] < NURSING);
        a.pregnant[i] > 0 || a.ready[i] && (a.mate[i] >= 0 || self.carries_on && a.female[i]) || nurses()
    }

    /// Can i be asked to work for its village, if it gets something to eat first?
    pub(crate) fn fit_to_help(&self, i: usize) -> bool {
        !self.has_a_child_in_mind(i) && self.fits_now(i)
    }

    fn fits_now(&self, i: usize) -> bool {
        self.fit_for_work(i) || self.feeds_workers && self.fits_when_fed(i) && self.is_fed_by_village(i)
    }

    /// Would the village give i a meal before it sets to work? As long as it has something to spare.
    fn is_fed_by_village(&self, i: usize) -> bool {
        let Some(v) = self.village_of(i).filter(|&v| self.storehouse(v).is_some()) else { return false };
        self.feeds_workers && self.to_spare(v) >= RATION && self.agents.drew[i] < RATION && self.gap_to(i, self.villages.tile[v] as usize) <= KNOWS_TABLE
    }

    /// Does i work for its village now, or did it a moment ago? Then it is fed by it.
    pub(crate) fn is_at_village_work(&self, i: usize) -> bool {
        self.feeds_workers && (self.agents.job[i] >= 0 || self.tick < self.agents.fed_till[i])
    }

    /// i sets to job k, after a meal from the store if it needs one. Its trade stays what it was.
    fn sets_to(&mut self, i: usize, k: usize) -> bool {
        let a = &self.agents;
        // Whoever could have a child eats enough for two first.
        let bears = self.carries_on && a.female[i] && a.age[i] >= ADULT && a.age[i] <= FERTILE_END && a.rest[i] <= 0;
        if bears && a.drew[i] < RATION {
            self.agents.fed_till[i] = self.tick + FED_FOR;
            if self.goes_to_table(i) {
                self.agents.had_job[i] = self.jobs.number[k];
                return true;
            }
        }
        let a = &self.agents;
        if (a.energy[i] + a.broth[i]) / a.cap[i] < FIT_TO_WORK {
            self.agents.fed_till[i] = self.tick + FED_FOR;
            self.agents.had_job[i] = self.jobs.number[k];
            return self.goes_to_table(i);
        }
        if self.makes_ready(i) {
            self.agents.had_job[i] = self.jobs.number[k];
            return true;
        }
        let trade = (self.agents.trade[i], self.agents.worked_at[i]);
        let goes = self.take_job(i, k);
        if trade.0 < 0 {
            (self.agents.trade[i], self.agents.worked_at[i]) = trade;
        }
        goes
    }

    /// i has made up its mind to see to a body for which the village offers pay: then the job is its own, and nobody else is sent.
    pub(crate) fn is_paid_for_it(&mut self, i: usize) {
        let a = &self.agents;
        if !self.carries_on || a.goal[i] != BURY_IN_BEAST || a.job[i] >= 0 || a.village[i] < 0 {
            return;
        }
        let uid = a.buries_uid[i];
        let job = (0..self.jobs.len()).find(|&k| self.jobs.number[k] >= 0 && self.jobs.goal[k] == BURY_IN_BEAST && self.jobs.person[k] == uid && self.jobs.village[k] == a.village[i]);
        if let Some(k) = job {
            self.hears_of(i, k);
            self.take_job(i, k);
        }
    }

    /// Is job k one of the trade `own`? Whoever has a trade gets its work first, so that people stay at one thing.
    fn is_of_trade(&self, k: usize, own: i8) -> bool {
        own >= 0 && self.trade_for(k) == Some(own as usize)
    }

    /// What the village needs, for whoever has nothing more urgent: what i broke off, then the village's next step, then what it was called for,
    /// then its own trade, then what is pressing or part of the village's plan, then the nearest. Only what i has heard of.
    pub(crate) fn serves(&mut self, i: usize) -> bool {
        let goes = self.next_for_village(i).is_some_and(|k| self.sets_to(i, k));
        self.passed[3] += goes as u32;
        goes
    }

    pub(crate) fn next_for_village(&self, i: usize) -> Option<usize> {
        if !self.village_first || self.agents.village[i] < 0 || self.jobs.len() == 0 || self.agents.job[i] >= 0 || !self.fit_to_help(i) {
            return None;
        }
        let a = &self.agents;
        let (here, had) = (self.tile(i), a.had_job[i]);
        let tried = |k: usize| a.failed[i] == self.jobs.goal[k] && self.tick < a.failed_until[i];
        let far = |k: usize| self.apart(here, self.jobs.tile[k] as usize);
        let open = (0..self.jobs.len()).filter(|&k| self.jobs.number[k] >= 0 && self.jobs.village[k] == a.village[i] && self.jobs.goal[k] != GUARD && !tried(k));
        let open = open.filter(|&k| far(k) <= TAKES_OVER_FROM * TAKES_OVER_FROM && self.has_heard(i, k) && self.may_be_hired(i, k));
        // Ripe grain does not wait.
        let own = a.trade[i];
        let plan = self.villages.plan[a.village[i] as usize];
        let press = |k: usize| if plan >= 0 && self.jobs.way[k] as i32 == plan { 1.0 } else { self.jobs.press[k] };
        let called = |k: usize| self.has_planners && self.is_called_to(i, k);
        let rank = |k: usize| (!self.reaps_for_all(k), self.jobs.number[k] != had, self.jobs.step[k] < 0, !called(k), !self.is_of_trade(k, own), -(4.0 * press(k)) as i32, far(k), k);
        open.min_by_key(|&k| rank(k))
    }
}
