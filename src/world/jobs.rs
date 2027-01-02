//! Work for pay. The planner of a village says what is to be done and where, and what the store pays for it
//! at most. That is an offer and nobody has to take it: it begins low and rises while nobody comes, so what
//! work is worth is found out by those who do it. A piece of work is paid when it is done, shared by all
//! who had a part in it since the last one, and work without an end is paid by the time. What was earned
//! lies in the store until it is fetched; if it isn't there then, the planner loses the trust that made
//! it planner.

use super::goods::Spot;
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
        there && self.helped(i).is_some_and(|j| self.agents.home[j] == self.homes.tile[h] as i32) || self.boards_at(i, h) && self.agents.goal_at[i] == self.homes.tile[h] as i32
    }

    /// May i take a load off the heap on tile t? What it was hired to bring somewhere stays there, and what lies
    /// in a store is for those who are at work there.
    pub(super) fn may_use_heap(&self, i: usize, t: usize) -> bool {
        let brings = matches!(self.agents.goal[i], CARRY | HAUL_STONE | HAUL_ORE);
        if brings && self.agents.goal_at[i] == t as i32 {
            return false;
        }
        match self.home_on(t) {
            Some(h) if self.homes.village[h] >= 0 && self.homes.what[h] == 0 => self.is_hired_for(i, h),
            Some(h) => self.belongs(i, h),
            None => true,
        }
    }

    /// Food in the store of village v that is neither kept back for the winter nor owed to anybody.
    pub fn to_spare(&self, v: usize) -> f64 {
        self.stored(v) - self.kept_back(v) - self.villages.debts[v]
    }

    /// Lets somebody bring this good to tile t, from there or from wherever some is to be had: see `offer_work`.
    pub fn offer_errand(&mut self, i: usize, good: Good, from: Option<Spot>, t: usize, pay: f64, parts: i32) -> Option<usize> {
        let k = self.offer_work(i, CARRY, t, None, pay, false, parts)?;
        (self.jobs.good[k], self.jobs.from[k]) = (good as u8, from.map_or(-1, Spot::code));
        self.jobs.skill[k] = self.best_at(self.jobs.village[k] as usize, self.trade_for(k));
        Some(k)
    }

    /// Job k is paid in turns and not out of the store: whoever does it is served the sooner when hands are lent.
    pub fn in_turns(&mut self, k: usize) {
        self.jobs.turns[k] = true;
    }

    /// How many can be at a piece of job k at a time. Many hands build a hut for somebody.
    fn hands(&self, k: usize) -> i32 {
        if self.jobs.turns[k] && self.jobs.goal[k] == SETTLE { A_CREW } else { 1 }
    }

    /// Does job k bring in the harvest of a field? Whoever does it is paid out of what they bring.
    pub(super) fn reaps_for_all(&self, k: usize) -> bool {
        self.sends_carriers && self.is_reaping(k)
    }

    pub(crate) fn is_reaping(&self, k: usize) -> bool {
        self.jobs.goal[k] == CARRY && self.jobs.good[k] == Good::Food as u8 && self.jobs.from[k] >= 0 && !self.jobs.turns[k]
    }

    /// The field that job k brings in.
    pub(super) fn reaps_at(&self, k: usize) -> Option<usize> {
        Spot::from(self.jobs.from[k]).and_then(|from| self.tile_of(from))
    }

    /// Is i sent by its village to bring in what grows on tile t?
    pub(crate) fn is_sent_for(&self, i: usize, t: usize) -> bool {
        self.sends_carriers
            && self.agents.goal[i] == CARRY
            && self.job_of(i).filter(|&k| self.is_reaping(k)).and_then(|k| self.reaps_at(k)).is_some_and(|f| self.block_of_field(f).any(|n| n == t))
    }

    /// i has brought so much from a field to the store of village v. Half of it stays with the family that looked after it.
    pub(crate) fn shares_harvest(&mut self, i: usize, v: usize, load: f64) {
        let field = self.job_of(i).filter(|&k| self.sends_carriers && self.is_reaping(k)).and_then(|k| self.reaps_at(k));
        if let Some(j) = field.and_then(|t| self.owner_there(t)).filter(|&j| self.agents.village[j] == v as i32) {
            self.entrust(j, v, OWNERS_SHARE * load);
        }
    }

    /// Is what job k brings still wanted there, and is there any?
    fn is_wanted(&self, k: usize) -> bool {
        let (good, to) = (Good::from(self.jobs.good[k]), self.spot_on(self.jobs.tile[k] as usize));
        if self.jobs.upkeep[k] {
            let left = Spot::from(self.jobs.from[k]).is_some_and(|from| self.amount(good, from) >= WORTH_CARRYING);
            return (left || self.jobs.taken[k] > 0) && self.room_for(good, to) >= WORTH_CARRYING;
        }
        let wanted = match to {
            Spot::Home(_) => self.wants(good, to) > 0.0,
            _ => self.room_for(good, to) >= 1.0,
        };
        if self.is_reaping(k) {
            let field = self.tile_of(Spot::from(self.jobs.from[k]).unwrap()).unwrap();
            return wanted && self.is_ripe() && self.block_of_field(field).any(|n| self.grain_at(n) > 0.3);
        }
        let there = Spot::from(self.jobs.from[k]).is_none_or(|from| self.amount(good, from) >= WORTH_CARRYING);
        wanted && (there || good.grows() || self.jobs.taken[k] > 0)
    }

    /// The trade that job k takes. To keep the store for a day is the work of the steward.
    pub(crate) fn trade_for(&self, k: usize) -> Option<usize> {
        let steward = self.jobs.goal[k] == GUARD && self.jobs.person[k] >= 0;
        match self.jobs.goal[k] {
            _ if steward => Some(STEWARDSHIP),
            _ if self.jobs.upkeep[k] => Some(UPKEEP),
            CARRY if self.jobs.good[k] == Good::Food as u8 => Some(FIELDWORK),
            goal => self.trade_in(goal),
        }
    }

    /// Is i asked for job k by now? Those of its trade come first and the best of them at once, then whoever has no
    /// trade yet, for whom it is a way in, and people of another trade only when there is nobody else.
    fn is_asked(&self, i: usize, k: usize) -> bool {
        // Whoever was asked by name need not wait for its turn.
        if self.agents.bidden[i] == self.jobs.number[k] {
            return true;
        }
        if self.jobs.person[k] >= 0 && self.jobs.goal[k] == GUARD {
            return self.jobs.person[k] == self.agents.uid[i];
        }
        if self.has_planners && self.is_called_to(i, k) {
            return true;
        }
        let Some(trade) = self.trade_for(k) else { return true };
        if let Some(keeper) = self.keeper_of(k).filter(|&j| j == i || self.tick - self.jobs.since[k] < ASKS_LEARNERS && self.jobs.taken[k] == 0) {
            return keeper == i;
        }
        let (a, best, waits) = (&self.agents, self.jobs.skill[k], self.tick - self.jobs.since[k]);
        match self.trade(i) {
            Some(own) if own == trade => {
                let left = 1.0 - waits as f64 / ASKS_THE_BEST as f64;
                // Where nobody knew the trade when it was offered, whoever has learned it since would never be asked.
                let left = if self.news { left.max(0.0) } else { left };
                self.jobs.taken[k] > 0 || a.practice[i][trade] >= (best - NEARLY_AS_GOOD) * left || self.better_ones_are_busy(i, self.jobs.village[k], trade)
            }
            // Who has kept things in order for long enough can learn a trade.
            Some(UPKEEP) if self.may_move_on(i) => best < 0.0 || waits >= ASKS_LEARNERS,
            Some(_) => waits >= ASKS_OTHERS,
            // As long as there are people whose work that is, nobody else is bothered with a chore before it has waited for half a day.
            None if trade == UPKEEP => waits >= ASKS_OTHERS || !self.has_its_maintainers(self.jobs.village[k] as usize),
            None => best < 0.0 || waits >= ASKS_LEARNERS,
        }
    }

    /// Offers work, if i is the planner of its village: `parts` pieces of it, or with `by_day` a place for so
    /// many at a time. Returns the row of the job.
    pub fn offer_work(&mut self, i: usize, goal: u8, t: usize, person: Option<usize>, pay: f64, by_day: bool, parts: i32) -> Option<usize> {
        let v = self.village_of(i).filter(|&v| self.runs_village(i, v) || self.runs_a_side(i, v))?;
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
        (j.since[k], j.begun[k]) = (self.tick, self.tick);
        self.begins_news(k, i);
        self.jobs.skill[k] = self.best_at(v, self.trade_for(k));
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

    pub(super) fn strike_off(&mut self, k: usize) {
        self.jobs.clear(k);
        self.job_work.retain(|w| w.job != k as i32);
    }

    /// Is there anything left to do of job k where it is to be done?
    pub fn is_needed(&self, k: usize) -> bool {
        let t = self.jobs.tile[k] as usize;
        let home = self.home_on(t);
        let person = self.jobs.person[k];
        match self.jobs.goal[k] {
            WALL if self.has_rings => self.ring_lacks(self.jobs.village[k] as usize) > 0,
            WALL => self.work_on(t).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]) + 1.0 <= MOST_WOOD,
            // A home for somebody is done when the hut stands; to mend it is theirs. The store can become a house.
            SETTLE if self.jobs.upkeep[k] => home.is_some_and(|h| self.wants_mending(h)) && (person < 0 || self.row_of(person).is_some()),
            MAKE_PEN => self.pen_around(t).is_some_and(|p| self.pen_stands(p) < 1.0),
            SETTLE if self.jobs.larger[k] => self.row_of(person).is_some() && home.is_some_and(|h| (HUT..HOUSE - SLIGHT).contains(&self.homes.strength[h])),
            SETTLE if person >= 0 => self.row_of(person).is_some() && home.is_none_or(|h| self.homes.strength[h] < HUT),
            SETTLE => home.is_some_and(|h| self.homes.strength[h] < HOUSE - SLIGHT),
            MASON => home.is_some_and(|h| (HUT..HOUSE - SLIGHT).contains(&self.homes.strength[h])),
            RAISE => self.is_raised_for(self.jobs.village[k] as usize, t),
            BURN_COAL => home.is_some_and(|h| self.is_sound(h, 1) && self.homes.smolders[h] <= 0 && self.kept_in(h, Good::Coal) < COAL_ROOM / 2.0),
            MAKE_DRUM => home.is_some_and(|h| self.wants_drum(h)),
            FIREWOOD => home.is_some_and(|h| self.homes.wood[h] + 2.0 <= WOODPILE),
            COOPER if self.jobs.good[k] == Good::Clay as u8 => self.lacks_pots(self.jobs.village[k] as usize),
            COOPER => home.is_some_and(|h| self.homes.barrels[h] + 1.0 <= BARRELS && self.homes.strength[h] >= HUT),
            BURY_IN_BEAST => self.body_of(k).is_some_and(|b| self.bodies.by[b] >= 0 || self.can_be_laid_to_rest(b)),
            PLANT_TREES => self.wants_trees(t) || self.agents.job.iter().any(|&j| j == k as i32),
            CARRY => self.is_wanted(k),
            HAUL_STONE => self.tiles.heap_stone[t] + 1.0 <= HEAP,
            HAUL_ORE => self.tiles.heap_ore[t] + 1.0 <= HEAP,
            GATHER => self.is_ripe() && self.block_of_field(t).any(|n| self.grain_at(n) > 0.3),
            // Only as long as that one is still the steward.
            GUARD if person >= 0 => self.is_steward(person, self.jobs.village[k] as usize),
            TEND => self.tends_now() && self.block_of_field(t).any(|n| self.wants_care(n)),
            ANSWER_FIRE => self.burns_by(t),
            BRING_WATER => self.water_kept(t).0 < 2.5,
            MINE => match self.jobs.seam[k] {
                kind @ ..=-2 => self.ore_at(FIRST_LODE + (-2 - kind) as u8, t) >= 0.5,
                seam => seam >= 0 && self.below.rock[seam as usize] >= FIRST_LODE,
            },
            SHORE_UP => self.below.doors.iter().any(|d| d.tile as usize == t && d.bare > 0),
            LAY_TRACK if self.jobs.upkeep[k] => (0..self.lines.len()).any(|l| self.lines[l].village >= 0 && self.lines[l].mouth as usize == t && self.worn_track(l)),
            LAY_TRACK => self.below.doors.iter().any(|d| d.tile as usize == t && d.trail > 0),
            _ => true,
        }
    }

    /// Is job k free, and is there something in the store to pay it with?
    pub fn is_open(&self, k: usize) -> bool {
        let j = &self.jobs;
        j.number[k] >= 0
            && self.hands(k) * j.parts[k] > j.taken[k]
            && (j.turns[k] || self.is_reaping(k) || self.to_spare(j.village[k] as usize) >= j.offers[k] * if j.by_day[k] { 0.25 } else { 1.0 })
            && self.is_needed(k)
    }

    /// Could i take job k now? In a village word gets around; others have to be near enough to see the work or the
    /// store.
    pub fn can_be_hired(&self, i: usize, k: usize) -> bool {
        (self.agents.energy[i] + self.agents.broth[i]) / self.agents.cap[i] >= self.fit_for(i, k) && self.has_heard(i, k) && self.may_be_hired(i, k)
    }

    /// How full i has to be to begin with job k: whom the village calls for it starts sooner, since it is kept fed.
    fn fit_for(&self, i: usize, k: usize) -> f64 {
        if self.has_planners && self.sides && self.is_called_to(i, k) { CALLED_WORKS_FROM } else { FIT_TO_WORK }
    }

    /// The same whether i has eaten enough for it or not, and whether or not it has heard of it.
    pub(crate) fn may_be_hired(&self, i: usize, k: usize) -> bool {
        self.could_do(i, k) && self.is_asked(i, k)
    }

    /// Is somebody else seeing to the body that job k is about, without having taken the job?
    fn sees_another_at(&self, k: usize, i: usize) -> bool {
        self.jobs.goal[k] == BURY_IN_BEAST && self.body_of(k).is_some_and(|b| self.has_a_bearer(b, i))
    }

    /// Is somebody other than i on the way to body b, or carrying it?
    pub(super) fn has_a_bearer(&self, b: usize, i: usize) -> bool {
        let a = &self.agents;
        (0..a.len()).any(|j| j != i && a.energy[j] > 0.0 && a.buries[j] == b as i32 && a.buries_uid[j] == self.bodies.uid[b] && a.goal_at[j] >= 0 && matches!(a.goal[j], BURY | BURY_IN_BEAST | CARRY_OFF))
    }

    /// The same whether it is i's turn or that of somebody of the trade.
    pub(crate) fn could_do(&self, i: usize, k: usize) -> bool {
        let (a, j) = (&self.agents, &self.jobs);
        if a.age[i] < HIRED_FROM || a.energy[i] <= 0.0 || !self.is_open(k) || j.by[k] == a.uid[i] && !(j.goal[k] == GUARD && j.person[k] == a.uid[i]) || a.job[i] >= 0 {
            return false;
        }
        if self.light() < 0.05 {
            return false;
        }
        // A chore is brought to an end before one rests or drinks, so nobody begins one worn out or thirsty.
        if j.upkeep[k] && (self.weary(i) > 0.7 || a.water[i] < 0.5 * WATER_FULL) {
            return false;
        }
        if j.goal[k] == BURY_IN_BEAST && !(self.may_see_to_bodies(i) && a.bears[i] < 0) {
            return false;
        }
        if self.carries_on && self.sees_another_at(k, i) {
            return false;
        }
        let v = j.village[k];
        if self.leaves_to_others(i, k) && !self.is_called_to(i, k) && a.bidden[i] != j.number[k] {
            return false;
        }
        if self.standing && self.row_of(j.by[k]).is_some_and(|by| !self.would_hire(by, i) && !self.is_taken_on(i, by, k)) {
            return false;
        }
        if a.owed[i] > 0.0 && a.owed_by[i] != v && !j.turns[k] {
            return false;
        }
        let sees = |t: usize, from: f64| {
            let (x, y) = self.map.grid.centre(t);
            (x - a.x[i]).hypot(y - a.y[i]) <= from
        };
        if a.village[i] == v {
            return self.has_heard(i, k) || sees(j.tile[k] as usize, SEES_WORK);
        }
        sees(j.tile[k] as usize, SIGHT as f64) || sees(self.villages.tile[v as usize] as usize, SIGHT as f64)
    }

    /// i takes job k for what is offered now. Those who come after it are offered a little less.
    pub fn take_job(&mut self, i: usize, k: usize) -> bool {
        if !self.can_be_hired(i, k) {
            return false;
        }
        let may = |trade: usize| match trade {
            UPKEEP => self.agents.trade[i] < 0 && self.agents.village[i] == self.jobs.village[k] && !self.has_its_maintainers(self.jobs.village[k] as usize),
            STEWARDSHIP => true,
            _ => self.agents.trade[i] < 0 || self.may_move_on(i),
        };
        if let Some(trade) = self.trade_for(k).filter(|&trade| may(trade)) {
            self.take_up_trade(i, trade);
        }
        self.agents.shift[i] = self.tick;
        let person = self.row_of(self.jobs.person[k]);
        let (goal, t) = (self.jobs.goal[k], self.jobs.tile[k] as usize);
        self.begin_job(i, k as i32, goal, t, person);
        self.agents.seam[i] = self.jobs.seam[k];
        if let Some(b) = self.body_of(k) {
            self.agents.buries[i] = b as i32;
            self.agents.buries_uid[i] = self.bodies.uid[b];
        }
        self.agents.wage[i] = self.jobs.offers[k];
        // Whoever comes to a job that others are at goes where they are.
        if goal == SETTLE && self.jobs.taken[k] > 0 {
            self.agents.goal_at[i] = self.jobs.tile[k] as i32;
        }
        if self.jobs.upkeep[k] {
            self.agents.goal_at[i] = self.jobs.tile[k] as i32;
        }
        // Where a home does not fit it goes up beside that, and it is still for whom it was asked for.
        if goal == SETTLE && self.home_on(t).is_none() {
            self.jobs.tile[k] = self.agents.goal_at[i] as u32;
        }
        let j = &mut self.jobs;
        j.taken[k] += 1;
        (j.offers[k], j.since[k]) = ((OFFERS_FALL * j.offers[k]).max(OFFERS_FIRST * j.pay[k]), self.tick);
        if !j.turns[k] {
            self.villages.debts[j.village[k] as usize] += self.agents.wage[i];
        }
        // Work for several: whoever comes first calls another.
        self.hails(i, k);
        true
    }

    /// The board, once a tick: who worked, what is done, what is owed, and what is offered next.
    pub fn run_jobs(&mut self) {
        let ends = std::mem::take(&mut self.job_ends);
        if self.villages.tile.is_empty() {
            return;
        }
        if self.set.has(VILLAGES) && self.pays > 0.0 && self.tick % COUNCIL_EVERY == 0 {
            (0..self.villages.len()).for_each(|v| self.see_to_village(v, self.pays));
            (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).collect::<Vec<_>>().into_iter().for_each(|v| {
                self.send_miners(v);
                self.send_healers(v);
            });
        }
        for i in 0..self.agents.len() {
            let Some(k) = self.job_of(i).filter(|_| self.agents.energy[i] > 0.0 && self.agents.asleep[i] <= 0) else { continue };
            self.agents.today[i] += 1;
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
            if self.has_planners && self.sides {
                let (v, side) = (self.jobs.village[k] as usize, side_of(self.jobs.goal[k]));
                self.villages.side_ended[v][side] += 1.0;
                self.villages.side_done[v][side] += end.done as u8 as f32;
            }
            if end.done {
                self.keeps_round(k, end.uid);
                if let Some(i) = self.row_of(end.uid) {
                    self.will_report(i);
                }
            }
            if end.done && !self.jobs.by_day[k] {
                self.pay_piece(k, end.uid);
            } else if !end.done {
                // To drink, to flee or to go to bed says nothing about the work: another try is as good as the first. Only what could not
                // be done counts.
                let a = &self.agents;
                let could_not = a.failed[end.who] == self.jobs.goal[k] && a.failed_until[end.who] - self.tick >= GIVES_UP - 2;
                self.jobs.failed[k] += (!self.carries_on || could_not && !self.sees_another_at(k, end.who)) as i32;
                // Whoever stops asks somebody else to go on, unless it is at it again already.
                let stops = self.agents.uid[end.who] == end.uid && self.agents.energy[end.who] > 0.0 && self.agents.job[end.who] != end.job;
                if stops {
                    self.hands_on(end.who, k);
                }
                if let (Some(i), Some(j), true) = (self.row_of(self.jobs.by[k]), self.row_of(end.uid), self.standing) {
                    self.resent(i, j, 1.0, HATES_QUITTERS);
                }
            }
        }
        self.count_debts();
        if self.tick % JOBS_EVERY == 0 {
            if self.maintains {
                self.fill_racks();
            }
            self.look_at_board();
        }
        if self.tick % DAY == 0 {
            self.agents.today.fill(0);
            self.forget_rounds();
            self.miss_pay();
        }
    }

    /// Whoever is where it should be earns as it goes along, for as long as the store can pay.
    fn pay_by_time(&mut self, i: usize, k: usize) {
        let (x, y) = self.map.grid.centre(self.jobs.tile[k] as usize);
        let there = (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= if self.jobs.goal[k] == TEND { AT_THE_FIELD } else { AT_WORK };
        let v = self.jobs.village[k] as usize;
        if there && self.trade_for(k) == Some(STEWARDSHIP) {
            self.practise(i, STEWARDSHIP);
        }
        if there && self.jobs.turns[k] {
            self.agents.credit[i] += self.agents.wage[i] / SHIFT;
        } else if there && self.to_spare(v) > -self.agents.wage[i] {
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
        let turns = self.jobs.turns[k];
        if turns && self.jobs.parts[k] <= 0 {
            return; // the others were done with it first
        }
        for Stint { uid, ticks: worked, .. } in all {
            if let Some(i) = self.row_of(uid) {
                if turns {
                    self.agents.credit[i] += wage * worked / ticks;
                } else {
                    self.earns(i, v, wage * worked / ticks);
                }
                if let Some(j) = self.row_of(self.jobs.by[k]) {
                    self.thank(i, j, LIKES_PAY);
                }
                self.note(Kind::Earned, uid, self.jobs.by[k], self.jobs.tile[k] as usize);
            }
        }
        let j = &mut self.jobs;
        (j.spent[k], j.done[k], j.failed[k]) = (j.spent[k] + wage, j.done[k] + 1.0, 0);
        j.parts[k] = (j.parts[k] - 1).max(0);
        if turns {
            self.has_had_its_turn(k, wage);
        }
    }

    /// i has sent off a sledge with so much for a store. The last armful of it is paid as any piece of work is, and here
    /// the others are, as far as the job goes.
    pub(crate) fn brought_by_sledge(&mut self, i: usize, load: f64) {
        let Some(k) = self.job_of(i).filter(|&k| !self.jobs.by_day[k] && !self.jobs.turns[k]) else { return };
        self.shares_harvest(i, self.jobs.village[k] as usize, load);
        let ways = (load / self.arms_full(i)).floor() as i32 - 1;
        let more = ways.min(self.jobs.parts[k] - 1).max(0);
        let (v, some) = (self.jobs.village[k] as usize, more as f64 * self.agents.wage[i]);
        self.earns(i, v, some);
        let j = &mut self.jobs;
        (j.parts[k], j.spent[k], j.done[k]) = (j.parts[k] - more, j.spent[k] + some, j.done[k] + more as f64);
    }

    /// Whoever hands were lent to has had that much of it back.
    fn has_had_its_turn(&mut self, k: usize, worth: f64) {
        let who = self.row_of(self.jobs.person[k]).or_else(|| {
            let t = self.jobs.tile[k] as i32;
            (0..self.agents.len()).find(|&j| self.agents.home[j] == t && self.agents.energy[j] > 0.0)
        });
        let Some(house) = who.map(|j| self.agents.house[j]) else { return };
        let mut left = worth;
        for j in 0..self.agents.len() {
            if self.agents.house[j] == house && left > 0.0 {
                let some = self.agents.credit[j].min(left);
                (self.agents.credit[j], left) = (self.agents.credit[j] - some, left - some);
            }
        }
    }

    /// What a family has done for its village and not had back yet.
    pub fn credit_of(&self, house: i32) -> f64 {
        let a = &self.agents;
        (0..a.len()).filter(|&j| a.house[j] == house && a.energy[j] > 0.0).map(|j| a.credit[j]).sum()
    }

    /// The skill of the best in village v whose trade this work is, or -1 if it is nobody's there.
    pub(super) fn best_at(&self, v: usize, trade: Option<usize>) -> f64 {
        let Some(trade) = trade else { return -1.0 };
        let a = &self.agents;
        let all = (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.village[j] == v as i32 && a.trade[j] == trade as i8);
        all.map(|j| a.practice[j][trade]).fold(-1.0, f64::max)
    }

    /// Whoever has a trade and only wants to pass the time goes to work first, if there is any of its trade and it has not
    /// done its day's work. That is what it said yes to when it took up the trade.
    pub fn goes_to_work(&mut self, i: usize) -> bool {
        // Who looks after others does that before what can wait.
        let waits = matches!(self.agents.goal[i], IDLE | VISIT | EXPLORE | TEND | HANDIWORK | WALL | MARK_LAND | PICK_UP | PLANT_TREES);
        if waits && !self.agents.ordered[i] && self.agents.job[i] < 0 && self.serves_others(i, DONE) {
            return true;
        }
        if !matches!(self.agents.goal[i], IDLE | VISIT | EXPLORE) && !self.rather_works(i) || self.agents.ordered[i] {
            return false;
        }
        let goes = self.trade_now(i).and_then(|trade| self.nearest_work(i, trade)).is_some_and(|k| {
            self.agents.shift[i] = self.tick;
            self.makes_ready(i) || self.take_job(i, k)
        });
        // Who finds nothing goes to where work is given out, rather than stand about.
        goes || matches!(self.agents.goal[i], IDLE | EXPLORE) && self.asks_in_the_hall(i)
    }

    /// Whoever broke off in the middle of a shift to drink, eat or mend a tool goes back to work by itself when that is
    /// done. Nobody has to make up their mind about it again.
    pub fn back_to_work(&mut self, i: usize) -> bool {
        let on_shift = self.tick - self.agents.shift[i] < SHIFT_LASTS;
        let was_need = matches!(self.agents.goal[i], WATER | MEAL | TOOL | COLLECT | FEED);
        let may = if self.workdays { !matches!(self.agents.goal[i], NAP | ATTACK | RAID | ANSWER_FIRE) } else { on_shift && was_need };
        if !may || self.agents.ordered[i] {
            return false;
        }
        // The miners of a village and their guards have no board: it sends them, feeds them, and sends them again after a meal.
        // Whatever they should take along, food and water for the way, belongs here: it is the last time they are at home.
        if let Some(v) = self.village_of(i).filter(|_| self.miners && matches!(self.trade(i), Some(MINING | GUARDING))) {
            let sets_out = self.light() > 0.3 && self.weary(i) < 0.7;
            if self.eats_at_store(i, v) || sets_out && self.agents.goal[i] != WATER && self.makes_ready(i) {
                return true;
            }
            self.send_miners(v);
            if self.agents.sent[i] {
                return true;
            }
        }
        // Nor have its healers: from one of the sick they go on to the next.
        if let Some(v) = self.village_of(i).filter(|_| self.healers && self.trade(i) == Some(HEALCRAFT)) {
            if self.eats_at_store(i, v) {
                return true;
            }
            self.send_healers(v);
            if self.agents.sent[i] {
                return true;
            }
        }
        let since = self.agents.shift[i];
        let work = self.trade_now(i).and_then(|trade| self.nearest_work(i, trade));
        let goes = work.is_some_and(|k| self.makes_ready(i) || self.take_job(i, k));
        self.agents.shift[i] = if on_shift || !goes { since } else { self.tick };
        goes
    }

    /// Whoever serves the village eats out of its store before it sets out, if there is anything for it.
    pub(super) fn eats_at_store(&mut self, i: usize, v: usize) -> bool {
        let a = &self.agents;
        let hungry = (a.energy[i] + a.broth[i]) / a.cap[i] < FULL_ENOUGH_TO_DIG && a.gut[i] < 0.4 * GUT * a.mass[i];
        let tried = a.goal[i] == COLLECT || a.failed[i] == COLLECT && self.tick < a.failed_until[i];
        if !hungry || tried || self.light() <= 0.3 || self.storehouse(v).is_none() || self.allowance(i, v) < 0.5 {
            return false;
        }
        self.begin_goal(i, COLLECT, self.villages.tile[v] as usize, None);
        true
    }

    /// Whoever has an armful of grain and nothing urgent to do brings it under a roof before anything else: home, or
    /// without a hut of its own to the store, where most of it stays in its name. Cutting grain and leaving it in
    /// one's arms is half a piece of work, and nobody has to make up their mind about the other half.
    pub fn brings_in_grain(&mut self, i: usize) -> bool {
        let a = &self.agents;
        let fed = (a.energy[i] + a.broth[i]) / a.cap[i] >= if self.reaps(i) { FIT_TO_REAP } else { FIT_TO_WORK };
        let laden = fed && a.held[i] * a.held_dry[i] >= A_SHEAF && a.age[i] >= HIRED_FROM;
        if !self.harvests || !self.brings_in || !laden || a.ordered[i] || a.goal[i] == PUT_BY || a.goal[i] == CARRY || self.fills_arms(i) {
            return false;
        }
        let home = usize::try_from(a.home[i]).ok().filter(|&t| self.roof(t) >= HUT);
        let store = || self.village_of(i).filter(|&v| self.storehouse(v).is_some()).map(|v| self.villages.tile[v] as usize);
        // Home as long as it fits in there, and then to the store of the village, where it stays in its name.
        let (home, store) = (home, store());
        let Some(t) = (match (home, store) {
            (Some(h), Some(s)) if self.keeps_grain && (self.room_left(h) < 0.5 * self.agents.held[i] || self.lasts_till_spring(h)) && self.room_left(s) > self.room_left(h).min(0.0) => Some(s),
            _ => home.or(store),
        }) else {
            return false;
        };
        if a.failed[i] == PUT_BY && self.tick < a.failed_until[i] {
            return false;
        }
        self.begin_goal(i, PUT_BY, t, None);
        true
    }

    /// Whoever sets out for work drinks and eats first if it is low on either, so that it need not turn back half way.
    pub(crate) fn makes_ready(&mut self, i: usize) -> bool {
        let ready = self.sets_out_with(i);
        let (a, t) = (&self.agents, self.tile(i));
        let has = |goal: u8, n: usize| a.failed[i] != goal || self.tick >= a.failed_until[i] || a.failed_at[i] != n as i32;
        if a.water[i] < ready * WATER_FULL {
            if let Some(n) = self.nearest_around(t, FETCHES_FROM, |n| self.tiles.wet[n]).filter(|&n| has(WATER, n)) {
                self.begin_goal(i, WATER, n, None);
                return true;
            }
        }
        let a = &self.agents;
        let empty = a.gut[i] < 0.4 * GUT * a.mass[i] && (a.energy[i] + a.broth[i]) / a.cap[i] < ready;
        let has = |goal: u8, n: usize| a.failed[i] != goal || self.tick >= a.failed_until[i] || a.failed_at[i] != n as i32;
        if let Some(n) = self.food_near(i, FETCHES_FROM as f64).filter(|&n| empty && has(MEAL, n)) {
            self.begin_goal(i, MEAL, n, None);
            return true;
        }
        false
    }

    /// The trade that i works at today, as long as it has not done its day's work.
    fn trade_now(&self, i: usize) -> Option<usize> {
        // Whoever the others trust with the store sees to it.
        let keeps = self.village_of(i).is_some_and(|v| self.runs_village(i, v));
        let trade = if keeps { Some(STEWARDSHIP) } else { self.trade(i) };
        // Nobody goes to work of itself who has to see to its own food first.
        let called = self.agents.called_for[i] >= 0;
        // Small chores close by are nothing to eat one's fill for.
        let enough = if called { CALLED_WORKS_FROM } else if trade == Some(UPKEEP) { FIT_TO_WORK } else { WELL_FED };
        let day = if called { CALLED_WORKS } else { A_DAYS_WORK };
        // But for whom the village feeds: see goals/services.rs.
        let (enough, day) = if self.is_kept(i) { (enough.min(FED_BY_ALL), day.max(A_FULL_DAY)) } else { (enough, day) };
        let fed = (self.agents.energy[i] + self.agents.broth[i]) / self.agents.cap[i] >= enough;
        trade.filter(|_| fed && self.is_time_for_work(i, self.agents.today[i] >= day) && self.weary(i) < 0.7)
    }

    fn nearest_work(&self, i: usize, trade: usize) -> Option<usize> {
        if self.agents.village[i] < 0 {
            return None;
        }
        let far = |k: usize| {
            let (x, y) = self.map.grid.centre(self.jobs.tile[k] as usize);
            (x - self.agents.x[i]).hypot(y - self.agents.y[i])
        };
        let tried = |k: usize| self.agents.failed[i] == self.jobs.goal[k] && self.tick < self.agents.failed_until[i];
        let next = (0..self.jobs.len()).filter(|&k| (self.trade_for(k) == Some(trade) || self.is_called_to(i, k)) && !tried(k) && self.can_be_hired(i, k));
        // One's own round comes first.
        let others = |k: usize| self.keeper_of(k) != Some(i);
        next.map(|k| (others(k), far(k), k)).min_by(|p, q| p.partial_cmp(q).unwrap()).map(|n| n.2)
    }

    /// Goes on with the next piece of work of the same trade, the nearest that there is, if i has just done one, can
    /// still work and has not been at it for half a day.
    pub fn next_in_shift(&mut self, i: usize, done: usize) -> bool {
        let Some(trade) = self.trade_for(done).filter(|&trade| self.trade(i) == Some(trade)) else { return false };
        if self.tick - self.agents.shift[i] > SHIFT_LASTS || self.weary(i) > 0.7 {
            return false;
        }
        let Some(k) = self.nearest_work(i, trade) else { return false };
        let since = self.agents.shift[i];
        let takes = self.take_job(i, k);
        self.agents.shift[i] = since;
        takes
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
            if let Some(k) = usize::try_from(a.job[i]).ok().filter(|&k| !j.by_day[k] && !j.turns[k] && j.number[k] >= 0) {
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
            // A body that somebody gave up on the way lies elsewhere now.
            if let Some(b) = self.body_of(k).filter(|&b| self.bodies.by[b] < 0) {
                self.jobs.tile[k] = self.lies_at(b) as u32;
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
                self.resent(i, j, AFTER_CHEATED, HATES_CHEATS);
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
        if let Some(j) = heir {
            self.agents.credit[j] += self.agents.credit[i];
        }
        (self.agents.owed[i], self.agents.owed_by[i], self.agents.credit[i]) = (0.0, -1, 0.0);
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
        if self.sure_heads && self.row_of(was).is_some() {
            return;
        }
        let trust = |i: usize| all.iter().filter(|&&j| j != i).map(|&j| self.follows_word_of(j, i)).sum::<f32>();
        let stays = if self.has_planners { OUTDOES_A_PLANNER } else { OUTDOES };
        // Whom the last one taught follows when that one is gone, unless another is trusted far more.
        let heir = if self.has_planners && self.row_of(was).is_none() { self.villages.heir[v] } else { -1 };
        let rank = |i: usize| trust(i) * if a.uid[i] == was { stays } else if a.uid[i] == heir { stays } else { 1.0 };
        let best = all.iter().copied().map(|i| (rank(i), i)).max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)));
        self.villages.planner[v] = best.map_or(-1, |(_, i)| self.agents.uid[i]);
        self.choose_deputies(v, &all);
    }
}
