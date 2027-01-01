//! Work for pay. The planner of a village says what is to be done and where, and what the store pays for it
//! at most. That is an offer and nobody has to take it: it begins low and rises while nobody comes, so what
//! work is worth is found out by those who do it. A piece of work is paid when it is done, shared by all
//! who had a part in it since the last one, and work without an end is paid by the time. What was earned
//! lies in the store until it is fetched; if it isn't there then, the planner loses the trust that made
//! it planner.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// The part of somebody in a piece of work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stint {
    pub job: i32,
    pub uid: i32,
    pub ticks: f64,
    pub wage: f64,
}

impl World {
    /// The job that i is at.
    pub fn job_of(&self, i: usize) -> Option<usize> {
        usize::try_from(self.agents.job[i]).ok()
    }

    /// The village whose job i is at.
    pub fn works_for(&self, i: usize) -> Option<usize> {
        self.job_of(i).and_then(|k| usize::try_from(self.jobs.village[k]).ok())
    }

    /// Has i a job to do at home h? Then it may come in and use what lies there for it.
    pub fn is_hired_for(&self, i: usize, h: usize) -> bool {
        self.job_of(i).is_some_and(|k| self.jobs.tile[k] == self.homes.tile[h])
    }

    /// Whose home it becomes that i is building on tile t: its own, or that of whoever it is hired to build for.
    pub(super) fn lives_there(&self, i: usize, t: usize) -> usize {
        let job = self.job_of(i).filter(|&k| self.jobs.tile[k] as usize == t);
        let helped = || self.helped(i).filter(|_| self.agents.goal_at[i] == t as i32);
        job.and_then(|k| self.row_of(self.jobs.person[k])).or_else(helped).unwrap_or(i)
    }

    /// The row of whoever i lends a hand to.
    pub fn helped(&self, i: usize) -> Option<usize> {
        Some(self.agents.helps[i]).filter(|&uid| uid >= 0).and_then(|uid| self.row_of(uid))
    }

    /// Does i work at home h for somebody who lives there? Then it may come in, as the hired may.
    pub fn helps_at(&self, i: usize, h: usize) -> bool {
        let there = self.agents.goal_at[i] == self.homes.tile[h] as i32;
        there && self.helped(i).is_some_and(|j| self.agents.home[j] == self.homes.tile[h] as i32)
    }

    /// May i take a load off the heap on tile t? What it was hired to bring somewhere stays there, and what lies
    /// in a store is for those who are at work there.
    pub(super) fn may_use_heap(&self, i: usize, t: usize) -> bool {
        let brings = matches!(self.agents.goal[i], HAUL_WOOD | HAUL_STONE | HAUL_ORE);
        if brings && self.agents.goal_at[i] == t as i32 {
            return false;
        }
        match self.home_on(t) {
            Some(h) if self.homes.village[h] >= 0 => self.is_hired_for(i, h),
            Some(h) => self.belongs(i, h),
            None => true,
        }
    }

    /// Food in the store of village v that is neither kept back for the winter nor owed to anybody.
    pub fn to_spare(&self, v: usize) -> f64 {
        self.stored(v) - self.kept_back(v) - self.villages.debts[v]
    }

    /// Offers work, if i is the planner of its village: `parts` pieces of it, or with `by_day` a place for so
    /// many at a time. Returns the row of the job.
    pub fn offer_work(&mut self, i: usize, goal: u8, t: usize, person: Option<usize>, pay: f64, by_day: bool, parts: i32) -> Option<usize> {
        let v = self.village_of(i).filter(|&v| self.villages.planner[v] == self.agents.uid[i])?;
        let (x, y) = self.map.grid.centre(self.villages.tile[v] as usize);
        let (tx, ty) = self.map.grid.centre(t);
        if (tx - x).hypot(ty - y) > VILLAGE_REACH || pay <= 0.0 || parts <= 0 {
            return None;
        }
        let empty = (0..self.jobs.len()).find(|&k| self.jobs.number[k] < 0);
        let k = empty.unwrap_or_else(|| self.jobs.push());
        self.jobs.clear(k);
        self.next_job += 1;
        let uid = person.map_or(-1, |j| self.agents.uid[j]);
        let j = &mut self.jobs;
        (j.number[k], j.village[k], j.by[k]) = (self.next_job - 1, v as i32, self.agents.uid[i]);
        (j.goal[k], j.tile[k], j.person[k]) = (goal, t as u32, uid);
        (j.pay[k], j.offers[k], j.by_day[k], j.parts[k]) = (pay, OFFERS_FIRST * pay, by_day, parts);
        j.since[k] = self.tick;
        self.note(Kind::Offered, self.agents.uid[i], -1, t);
        Some(k)
    }

    /// Takes an offer back. Whoever is at a piece of it may finish that, and work by the day ends at once.
    pub fn withdraw(&mut self, k: usize) {
        self.jobs.parts[k] = 0;
        if self.jobs.by_day[k] {
            for i in 0..self.agents.len() {
                if self.agents.job[i] == k as i32 {
                    self.job_ends(i, true);
                    self.agents.goal_at[i] = -1;
                }
            }
        }
        if self.jobs.taken[k] <= 0 {
            self.strike_off(k);
        }
    }

    fn strike_off(&mut self, k: usize) {
        self.jobs.clear(k);
        self.job_work.retain(|w| w.job != k as i32);
    }

    /// Is there anything left to do of job k where it is to be done?
    pub fn is_needed(&self, k: usize) -> bool {
        let t = self.jobs.tile[k] as usize;
        let home = self.home_on(t);
        let person = self.jobs.person[k];
        match self.jobs.goal[k] {
            WALL => self.work_on(t).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]) + 1.0 <= MOST_WOOD,
            // A home for somebody is done when the hut stands; to mend it is theirs. The store can become a house.
            SETTLE if person >= 0 => self.row_of(person).is_some() && home.is_none_or(|h| self.homes.strength[h] < HUT),
            SETTLE => home.is_some_and(|h| self.homes.strength[h] < HOUSE - SLIGHT),
            MASON => home.is_some_and(|h| (HUT..HOUSE - SLIGHT).contains(&self.homes.strength[h])),
            FIREWOOD => home.is_some_and(|h| self.homes.wood[h] + 2.0 <= WOODPILE),
            COOPER => home.is_some_and(|h| self.homes.barrels[h] + 1.0 <= BARRELS && self.homes.strength[h] >= HUT),
            PLANT_TREES => self.wants_trees(t) || self.agents.job.iter().any(|&j| j == k as i32),
            HAUL_WOOD => self.tiles.heap_wood[t] + 1.0 <= HEAP,
            HAUL_STONE => self.tiles.heap_stone[t] + 1.0 <= HEAP,
            HAUL_ORE => self.tiles.heap_ore[t] + 1.0 <= HEAP,
            _ => true,
        }
    }

    /// Is job k free, and is there something in the store to pay it with?
    pub fn is_open(&self, k: usize) -> bool {
        let j = &self.jobs;
        j.number[k] >= 0
            && j.parts[k] > j.taken[k]
            && self.to_spare(j.village[k] as usize) >= j.offers[k] * if j.by_day[k] { 0.25 } else { 1.0 }
            && self.is_needed(k)
    }

    /// Could i take job k now? In a village word gets around; others have to be near enough to see the work or the
    /// store.
    pub fn can_be_hired(&self, i: usize, k: usize) -> bool {
        let (a, j) = (&self.agents, &self.jobs);
        if a.age[i] < HIRED_FROM || a.energy[i] <= 0.0 || !self.is_open(k) || j.by[k] == a.uid[i] || a.job[i] >= 0 {
            return false;
        }
        let v = j.village[k];
        if a.owed[i] > 0.0 && a.owed_by[i] != v {
            return false;
        }
        a.village[i] == v || [j.tile[k], self.villages.tile[v as usize]].iter().any(|&t| {
            let (x, y) = self.map.grid.centre(t as usize);
            (x - a.x[i]).hypot(y - a.y[i]) <= SIGHT as f64
        })
    }

    /// i takes job k for what is offered now. Those who come after it are offered a little less.
    pub fn take_job(&mut self, i: usize, k: usize) -> bool {
        if !self.can_be_hired(i, k) {
            return false;
        }
        let person = self.row_of(self.jobs.person[k]);
        let (goal, t) = (self.jobs.goal[k], self.jobs.tile[k] as usize);
        self.begin_job(i, k as i32, goal, t, person);
        self.agents.wage[i] = self.jobs.offers[k];
        // Where a home does not fit it goes up beside that, and it is still for whom it was asked for.
        if goal == SETTLE && self.home_on(t).is_none() {
            self.jobs.tile[k] = self.agents.goal_at[i] as u32;
        }
        let j = &mut self.jobs;
        j.taken[k] += 1;
        (j.offers[k], j.since[k]) = ((OFFERS_FALL * j.offers[k]).max(OFFERS_FIRST * j.pay[k]), self.tick);
        self.villages.debts[j.village[k] as usize] += self.agents.wage[i];
        true
    }

    /// The board, once a tick: who worked, what is done, what is owed, and what is offered next.
    pub(crate) fn run_jobs(&mut self) {
        let ends = std::mem::take(&mut self.job_ends);
        if self.villages.tile.is_empty() {
            return;
        }
        if self.set.has(VILLAGES) && self.pays > 0.0 && self.tick % COUNCIL_EVERY == 0 {
            (0..self.villages.len()).for_each(|v| self.see_to_village(v, self.pays));
        }
        for i in 0..self.agents.len() {
            let Some(k) = self.job_of(i).filter(|_| self.agents.energy[i] > 0.0 && self.agents.asleep[i] <= 0) else { continue };
            if self.jobs.by_day[k] {
                self.pay_by_time(i, k);
            } else {
                let (job, uid, wage) = (k as i32, self.agents.uid[i], self.agents.wage[i]);
                match self.job_work.iter_mut().find(|w| (w.job, w.uid) == (job, uid)) {
                    Some(work) => (work.ticks, work.wage) = (work.ticks + 1.0, wage),
                    None => self.job_work.push(Stint { job, uid, ticks: 1.0, wage }),
                }
            }
        }
        for end in ends {
            let k = end.job as usize;
            if self.jobs.number[k] < 0 {
                continue;
            }
            self.jobs.taken[k] -= 1;
            if end.done && !self.jobs.by_day[k] {
                self.pay_piece(k, end.uid);
            } else if !end.done {
                self.jobs.failed[k] += 1;
            }
        }
        self.count_debts();
        if self.tick % JOBS_EVERY == 0 {
            self.look_at_board();
        }
        if self.tick % DAY == 0 {
            self.miss_pay();
        }
    }

    /// Whoever is where it should be earns as it goes along, for as long as the store can pay.
    fn pay_by_time(&mut self, i: usize, k: usize) {
        let (x, y) = self.map.grid.centre(self.jobs.tile[k] as usize);
        let there = (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= AT_WORK;
        let v = self.jobs.village[k] as usize;
        if there && self.to_spare(v) > -self.agents.wage[i] {
            let some = self.agents.wage[i] / SHIFT;
            (self.jobs.spent[k], self.jobs.done[k]) = (self.jobs.spent[k] + some, self.jobs.done[k] + 1.0 / SHIFT);
            self.jobs.failed[k] = 0;
            self.earns(i, v, some);
        }
    }

    /// One piece of job k is done: the wage of whoever finished it goes to all who had a part in it, by how long
    /// they worked.
    fn pay_piece(&mut self, k: usize, by: i32) {
        let all: Vec<Stint> = self.job_work.iter().copied().filter(|w| w.job == k as i32).collect();
        self.job_work.retain(|w| w.job != k as i32);
        let wage = all.iter().find(|w| w.uid == by).map_or(0.0, |w| w.wage);
        let ticks: f64 = all.iter().map(|w| w.ticks).sum();
        let v = self.jobs.village[k] as usize;
        for Stint { uid, ticks: worked, .. } in all {
            if let Some(i) = self.row_of(uid) {
                self.earns(i, v, wage * worked / ticks);
                self.note(Kind::Earned, uid, self.jobs.by[k], self.jobs.tile[k] as usize);
            }
        }
        let j = &mut self.jobs;
        (j.spent[k], j.done[k], j.failed[k]) = (j.spent[k] + wage, j.done[k] + 1.0, 0);
        j.parts[k] = (j.parts[k] - 1).max(0);
    }

    /// So much of what i brings to the store of village v stays its own.
    pub(crate) fn entrust(&mut self, i: usize, v: usize, some: f64) {
        let a = &mut self.agents;
        // What another village still owes is not forgotten for it.
        if a.owed[i] <= 0.0 || a.owed_by[i] == v as i32 {
            (a.owed[i], a.owed_by[i], a.earned_at[i]) = (a.owed[i] + some, v as i32, self.tick);
        }
    }

    fn earns(&mut self, i: usize, v: usize, some: f64) {
        let a = &mut self.agents;
        if a.owed_by[i] != v as i32 {
            (a.owed[i], a.owed_by[i]) = (0.0, v as i32);
        }
        (a.owed[i], a.earned[i], a.earned_at[i]) = (a.owed[i] + some, a.earned[i] + some, self.tick);
    }

    /// What each village owes: what was earned and not fetched, and what those get who are at a piece.
    fn count_debts(&mut self) {
        let (a, j) = (&self.agents, &self.jobs);
        self.villages.debts.fill(0.0);
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            if let Ok(v) = usize::try_from(a.owed_by[i]) {
                self.villages.debts[v] += a.owed[i];
            }
            if let Some(k) = usize::try_from(a.job[i]).ok().filter(|&k| !j.by_day[k] && j.number[k] >= 0) {
                self.villages.debts[j.village[k] as usize] += a.wage[i];
            }
        }
    }

    /// Offers that nobody takes rise, and what is done, needless or hopeless comes off the board.
    fn look_at_board(&mut self) {
        for k in 0..self.jobs.len() {
            if self.jobs.number[k] < 0 {
                continue;
            }
            let over = self.jobs.parts[k] <= 0 || self.jobs.failed[k] >= HOPELESS || !self.is_needed(k);
            if over {
                self.withdraw(k);
            } else if self.is_open(k) {
                let (more, most) = ((1.0 - OFFERS_FIRST) * JOBS_EVERY as f64 / OFFERS_RISE, self.jobs.pay[k]);
                self.jobs.offers[k] = (self.jobs.offers[k] + more * most).min(most);
            }
        }
    }

    /// Whoever still waits for pay that isn't there thinks less of the planner.
    fn miss_pay(&mut self) {
        for i in 0..self.agents.len() {
            let a = &self.agents;
            let Ok(v) = usize::try_from(a.owed_by[i]) else { continue };
            let waits = a.energy[i] > 0.0 && a.owed[i] > 0.2 && self.tick - a.earned_at[i] >= PAYDAY;
            if !waits || self.stored(v) >= a.owed[i] {
                continue;
            }
            if let Some(j) = self.row_of(self.villages.planner[v]).filter(|&j| j != i) {
                let how = self.known.get(i, j);
                self.known.set(i, j, how * AFTER_CHEATED);
            }
        }
    }

    /// What was owed to i, who has just died, is owed to a grown one of the family, and the job is free again.
    pub(crate) fn leave_wages(&mut self, i: usize) {
        self.job_ends(i, false);
        let a = &self.agents;
        let (some, by) = (a.owed[i], a.owed_by[i]);
        let heir = (0..a.len()).find(|&j| {
            let may = a.owed_by[j] == by || a.owed[j] <= 0.0;
            j != i && a.energy[j] > 0.0 && a.house[j] == a.house[i] && a.age[j] >= ADULT && may
        });
        if let Some(j) = heir.filter(|_| some > 0.0) {
            (self.agents.owed[j], self.agents.owed_by[j]) = (self.agents.owed[j] + some, by);
        }
        (self.agents.owed[i], self.agents.owed_by[i]) = (0.0, -1);
    }

    /// A village is no more, and nobody pays what it owed.
    pub(super) fn close_board(&mut self, v: usize) {
        for i in 0..self.agents.len() {
            if self.works_for(i) == Some(v) {
                (self.agents.job[i], self.agents.goal_at[i]) = (-1, -1);
            }
            if self.agents.owed_by[i] == v as i32 {
                (self.agents.owed[i], self.agents.owed_by[i]) = (0.0, -1);
            }
        }
        for k in (0..self.jobs.len()).filter(|&k| self.jobs.village[k] == v as i32).collect::<Vec<_>>() {
            self.strike_off(k);
        }
        self.works.village.iter_mut().filter(|w| **w == v as i32).for_each(|w| *w = -1);
    }

    /// The planner is whoever the grown people of the village know and trust best, all together; it stays the same
    /// one until another is trusted clearly more.
    pub(super) fn count_trust(&mut self, v: usize) {
        let a = &self.agents;
        let all: Vec<usize> = (0..a.len())
            .filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.age[i] >= ADULT)
            .collect();
        let was = self.villages.planner[v];
        let trust = |i: usize| all.iter().filter(|&&j| j != i).map(|&j| self.knows(i, j)).sum::<f32>();
        let rank = |i: usize| trust(i) * if a.uid[i] == was { OUTDOES } else { 1.0 };
        let best = all.iter().copied().map(|i| (rank(i), i)).max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)));
        self.villages.planner[v] = best.map_or(-1, |(_, i)| self.agents.uid[i]);
    }
}
