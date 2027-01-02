//! Work that is seen through. People choose a whole piece of work: to look after a field until its grain is under a roof, to build a home
//! until it stands. The steps come by themselves, and after a drink, a meal, a night or a fright they go back to it without making up
//! their minds again. What they choose to do in between is theirs, and so is to take up something else instead. Real hunger, danger
//! and a crying child come first: then they are asked, as always. Whoever dies, falls ill or turns to other work leaves the rest to those
//! they live with, and whoever has nothing of the kind takes it up.

use crate::constants::*;
use crate::simulation::World;

/// Work that somebody left undone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left {
    pub goal: u8,
    pub tile: u32,
    pub house: i32,
    pub village: i32,
    pub tick: i32,
}

const CHORE_TEND: i32 = TEND as i32;
/// Ticks between two looks at what the villages need.
const CALLS_EVERY: i32 = 200;

/// Is this a piece of work that somebody can see through, and no single step?
fn lasts(goal: u8) -> bool {
    matches!(goal, TEND | SETTLE | MASON | RAISE | MAKE_PEN | BREAK_IN | PLANT_TREES)
}

/// Is this work, that has an end?
fn is_work(goal: u8) -> bool {
    lasts(goal) || matches!(goal, GATHER | PUT_BY | CARRY | WALL | TOOL | SMITH | COOPER | FIREWOOD | MARK_LAND | BRING_WATER | COLLECT | SPEAR_MAKING | BOW_MAKING)
}

impl World {
    /// i has made up its mind to do this. If it is a piece of work with an end, it will see it through.
    pub fn sets_mind_on(&mut self, i: usize) {
        self.agents.chose[i] = self.tick;
        if !self.has_chores || self.agents.age[i] < HIRED_FROM || self.agents.job[i] >= 0 {
            return;
        }
        let at = self.agents.goal_at[i];
        let goal = match self.agents.goal[i] {
            // To cut grain is to look after the field that it stands in.
            GATHER if at >= 0 && self.is_ripe() && self.grain_at(at as usize) > WORTH_A_WAY => TEND,
            goal if lasts(goal) && at >= 0 => goal,
            _ => return,
        };
        let a = &self.agents;
        let same = a.chore[i] == goal as i32 && (goal != TEND || self.apart(a.chore_at[i] as usize, at as usize) <= FIELD_REACH * FIELD_REACH);
        if !same {
            if goal == TEND {
                self.agents.field_at[i] = -1; // one field is enough
                self.leaves_work(i);
            }
            self.begins_work(i, goal, at as usize);
        }
        (self.agents.chore_last[i], self.agents.chore_fails[i]) = (self.tick, 0);
    }

    /// From now on this is the piece of work of i. Its field stays its own meanwhile.
    fn begins_work(&mut self, i: usize, goal: u8, at: usize) {
        let a = &mut self.agents;
        if a.chore[i] == CHORE_TEND && goal != TEND {
            a.field_at[i] = a.chore_at[i];
        }
        (a.chore[i], a.chore_at[i], a.chore_since[i], a.chore_last[i], a.chore_fails[i]) = (goal as i32, at as i32, self.tick, self.tick, 0);
    }

    /// The piece of work of i is done, or comes to nothing. It goes back to its field, if it has one.
    fn ends_work(&mut self, i: usize) {
        let a = &mut self.agents;
        let field = std::mem::replace(&mut a.field_at[i], -1);
        (a.chore[i], a.chore_at[i], a.chore_last[i], a.chore_fails[i]) = (if field >= 0 { CHORE_TEND } else { -1 }, field, self.tick, 0);
    }

    /// i has no more to do with its piece of work, nor with its field. What is left of that is there for others.
    pub(crate) fn leaves_work(&mut self, i: usize) {
        loop {
            let (goal, at) = (self.agents.chore[i], self.agents.chore_at[i]);
            if goal < 0 {
                return;
            }
            self.ends_work(i);
            let left = Left { goal: goal as u8, tile: at as u32, house: self.agents.house[i], village: self.agents.village[i], tick: self.tick };
            // A field is there to be taken over all year round.
            let lasts = goal == CHORE_TEND && self.is_field(at as usize) || self.step_of(i, goal as u8, at as usize).is_some();
            if self.has_heirs && lasts && !self.left_work.iter().any(|l| (l.goal, l.tile) == (left.goal, left.tile)) {
                self.left_work.push(left);
                self.resumed[3] += 1;
            }
        }
    }

    /// Once a tick: a day's work is counted, and what the dead, the sick and those who stayed away have left is there for others.
    pub fn run_chores(&mut self) {
        if self.keeps_grain && self.harvests && self.tick % COUNTS_MOUTHS == 0 {
            self.mouths.clear();
            self.mouths.resize(self.tiles.pile.len(), 0);
            for i in 0..self.agents.len() {
                if let Some(t) = usize::try_from(self.agents.home[i]).ok().filter(|_| self.agents.energy[i] > 0.0) {
                    self.mouths[t] += 1;
                }
            }
        }
        if !self.has_chores {
            return;
        }
        for i in 0..self.agents.len() {
            if let Some(k) = self.job_of(i) {
                self.agents.had_job[i] = self.jobs.number[k];
            }
            if self.agents.chore[i] < 0 {
                continue;
            }
            // Between harvest and spring a field asks for nothing.
            if self.agents.chore[i] == CHORE_TEND && !self.tends_now() && !(self.harvests && self.is_ripe()) {
                self.agents.chore_last[i] = self.tick;
            }
            let a = &self.agents;
            if a.energy[i] <= 0.0 || a.sick[i] > 0 || self.tick - a.chore_last[i] > ROUND_LASTS {
                self.leaves_work(i);
            } else if self.at_chore(i) {
                self.agents.chore_last[i] = self.tick;
                if self.agents.job[i] < 0 && self.agents.asleep[i] <= 0 {
                    self.agents.today[i] += 1;
                }
            }
        }
        if self.tick % CALLS_EVERY == 0 && self.has_heirs {
            self.calls_for_granaries();
            self.calls_for_walls();
            self.calls_for_teachers();
            self.calls_for_pots();
        }
        let tick = self.tick;
        self.left_work.retain(|l| tick - l.tick < if l.goal == TEND { YEAR } else { ROUND_LASTS });
        if self.villages.tile.is_empty() && tick % DAY == 0 {
            self.agents.today.fill(0);
        }
    }

    /// A village that keeps its grain in a hut wants a granary. That is work for everybody there who has a hand free.
    fn calls_for_granaries(&mut self) {
        for v in 0..self.villages.len() {
            self.left_work.retain(|l| l.goal != RAISE || l.village != v as i32);
            if self.villages.number[v] < 0 {
                continue;
            }
            for t in self.ditch_work(v).into_iter().chain(self.cover_work(v)) {
                self.left_work.push(Left { goal: RAISE, tile: t as u32, house: -1, village: v as i32, tick: self.tick });
            }
            for (t, hands) in self.first_hall(v).into_iter().chain(self.granary_work(v)) {
                let a = &self.agents;
                let at_it = |&i: &usize| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.chore[i] == RAISE as i32 && (!self.has_centers || a.chore_at[i] == t as i32);
                let busy = (0..a.len()).filter(at_it).count();
                for _ in busy..hands {
                    self.left_work.push(Left { goal: RAISE, tile: t as u32, house: -1, village: v as i32, tick: self.tick });
                }
            }
        }
    }

    /// A village that has begun a wall wants it closed. Whoever has nothing of its own to do gives a hand.
    fn calls_for_walls(&mut self) {
        if !self.has_rings {
            return;
        }
        self.left_work.retain(|l| l.goal != WALL);
        for v in (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).collect::<Vec<_>>() {
            let Some((t, hands)) = self.wall_work(v) else { continue };
            let a = &self.agents;
            let busy = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.chore[i] == WALL as i32).count();
            for _ in busy..hands {
                self.left_work.push(Left { goal: WALL, tile: t as u32, house: -1, village: v as i32, tick: self.tick });
            }
        }
    }

    /// A family with cattle and no ox at work wants one taught, and a plow and a sledge for it. That is work for whoever of them has a hand
    /// free, and it goes on over days.
    fn calls_for_teachers(&mut self) {
        self.left_work.retain(|l| l.goal != BREAK_IN);
        if !self.drafts || !self.farms {
            return;
        }
        let a = &self.agents;
        let busy = |house: i32| (0..a.len()).any(|j| a.house[j] == house && a.energy[j] > 0.0 && (a.chore[j] == BREAK_IN as i32 || a.goal[j] == BREAK_IN));
        let mut seen: Vec<i32> = vec![];
        let mut calls = vec![];
        for i in 0..a.len() {
            let home = usize::try_from(a.home[i]).ok().filter(|&t| self.home_on(t).is_some_and(|h| self.belongs(i, h)));
            let (Some(t), house) = (home, a.house[i]) else { continue };
            if a.energy[i] <= 0.0 || house < 0 || seen.contains(&house) {
                continue;
            }
            seen.push(house);
            if self.may_go(a.village[i], OXEN_WAY) && self.lacks(i).is_some() && !busy(house) {
                calls.push(Left { goal: BREAK_IN, tile: t as u32, house, village: -1, tick: self.tick });
            }
        }
        self.left_work.extend(calls);
    }

    /// A family that lives in a home without a pot wants one baked. Whoever of them has a hand free does it, and makes some for its
    /// neighbours too.
    fn calls_for_pots(&mut self) {
        if !self.pots {
            return;
        }
        self.left_work.retain(|l| l.goal != COOPER);
        let a = &self.agents;
        let mut calls: Vec<Left> = vec![];
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.house[i] >= 0) {
            let home = usize::try_from(a.home[i]).ok().and_then(|t| self.home_on(t)).filter(|&h| self.belongs(i, h));
            let Some(h) = home.filter(|&h| self.has_no_pot(h) && self.may_go(a.village[i], POTS_WAY)) else { continue };
            let t = self.homes.tile[h];
            let busy = (0..a.len()).any(|j| a.energy[j] > 0.0 && a.chore[j] == COOPER as i32 && a.chore_at[j] == t as i32);
            if !busy && !calls.iter().any(|l| l.tile == t) {
                calls.push(Left { goal: COOPER, tile: t, house: a.house[i], village: -1, tick: self.tick });
            }
        }
        self.left_work.extend(calls);
    }

    /// Is i at work, its own or paid?
    pub(crate) fn is_at_work(&self, i: usize) -> bool {
        is_work(self.agents.goal[i]) || self.agents.job[i] >= 0 || self.agents.serves[i]
    }

    /// Is i at its piece of work in this moment, or on the way with what it bore?
    pub fn at_chore(&self, i: usize) -> bool {
        let (goal, chore) = (self.agents.goal[i], self.agents.chore[i]);
        goal as i32 == chore || chore == TEND as i32 && matches!(goal, GATHER | PUT_BY)
    }

    /// What comes next of this work, and where: nothing once it is done, or as long as there is nothing to do.
    fn step_of(&self, i: usize, goal: u8, at: usize) -> Option<(u8, usize)> {
        let home = self.home_on(at);
        match goal {
            TEND => self.field_step(i, at),
            // Nobody may build at the home of other people unless they are paid for it.
            SETTLE => home.is_none_or(|h| self.homes.what[h] == 0 && self.homes.strength[h] < SOUND_HUT - 0.1 && (self.homes.owner[h] < 0 || self.belongs(i, h))).then_some((SETTLE, at)),
            MASON => home.is_some_and(|h| self.belongs(i, h) && (HUT..HOUSE - SLIGHT).contains(&self.homes.strength[h])).then_some((MASON, at)),
            RAISE => self.village_of(i).is_some_and(|v| self.is_raised_for(v, at)).then_some((RAISE, at)),
            WALL => self.goes_on_with_wall(i, at).then_some((WALL, at)),
            PLANT_TREES => self.wants_trees(at).then_some((PLANT_TREES, at)),
            BREAK_IN => (self.drafts && home.is_some_and(|h| self.belongs(i, h)) && self.lacks(i).is_some()).then_some((BREAK_IN, at)),
            COOPER => home.is_some_and(|h| self.belongs(i, h) && self.pots && self.has_no_pot(h)).then_some((COOPER, at)),
            MAKE_PEN => (self.home_on(at).is_some_and(|h| self.belongs(i, h)) && self.could_husband(i, MAKE_PEN, at)).then_some((MAKE_PEN, at)),
            _ => None,
        }
    }

    /// In a field and around it: ripe grain first, and from the end of winter on what nobody has looked after.
    fn field_step(&self, i: usize, at: usize) -> Option<(u8, usize)> {
        let here = self.tile(i);
        let near = |n: usize| self.apart(at, n) <= FIELD_REACH * FIELD_REACH;
        let may = |n: usize| near(n) && self.home_on(n).is_none() && self.grows_for_others(i, n) <= 0.0;
        let from = if near(here) { here } else { at };
        let nearest = |t: usize, reach: i32, fits: &dyn Fn(usize) -> bool| if fits(t) { Some(t) } else { self.nearest_around(t, reach, fits) };
        if self.harvests && self.is_ripe() {
            if self.agents.held[i] >= 0.9 * self.arms_full(i) {
                return None;
            }
            let free = |n: usize| self.food_use(n).is_none_or(|what| self.has_room(i, what, n));
            let n = nearest(from, 2 * FIELD_REACH, &|n| self.grain_at(n) > WORTH_A_WAY && may(n) && free(n))?;
            return Some((GATHER, n));
        }
        if !self.tends_now() {
            return None;
        }
        let free = |n: usize| self.use_of(i, FARM, n).is_none_or(|what| self.has_room(i, what, n));
        let n = nearest(from, 2 * FIELD_REACH, &|n| self.is_field(n) && self.wants_care(n) && may(n) && free(n));
        // A family looks after as much as it will need, and no more.
        let n = n.or_else(|| {
            let (x, y) = self.map.grid.place(at);
            let around = (-FIELD_REACH..=FIELD_REACH).flat_map(|b| (-FIELD_REACH..=FIELD_REACH).map(move |a| (a, b)));
            let beds = around.filter_map(|(a, b)| self.map.grid.tile(x + a, y + b)).filter(|&n| self.is_field(n) && self.tiles.plant_at[n] >= 0).count() as i32;
            let mut mouths = 0;
            for j in 0..self.agents.len() {
                mouths += (self.agents.energy[j] > 0.0 && self.agents.house[j] == self.agents.house[i]) as i32;
            }
            let more = (beds as f64) < self.beds * mouths as f64;
            more.then(|| nearest(from, FIELD_REACH, &|n| self.wants_care(n) && may(n) && free(n))).flatten()
        })?;
        Some((TEND, n))
    }

    /// What there is to do now in the field of i, if it has one and is fit for it.
    pub(super) fn own_field(&self, i: usize) -> Option<(u8, usize)> {
        let a = &self.agents;
        let at = usize::try_from(if a.chore[i] == CHORE_TEND { a.chore_at[i] } else { a.field_at[i] }).ok()?;
        let tried = |goal: u8, t: usize| a.failed[i] == goal && self.tick < a.failed_until[i] && a.failed_at[i] == t as i32;
        if !self.has_chores || !self.fit_for_work(i) { None } else { self.field_step(i, at).filter(|&(goal, t)| !tried(goal, t)) }
    }

    /// Whether i is fit to go on with work of its own accord.
    pub(crate) fn fit_for_work(&self, i: usize) -> bool {
        self.is_fit(i, if self.reaps(i) { FIT_TO_REAP } else { FIT_TO_WORK })
    }

    /// The same for somebody who gets a meal first.
    pub(crate) fn fits_when_fed(&self, i: usize) -> bool {
        self.is_fit(i, FIT_WHEN_FED)
    }

    fn is_fit(&self, i: usize, least: f64) -> bool {
        let a = &self.agents;
        // The few days in which the grain is ripe are long ones for everybody who has a field.
        let reaps = self.reaps(i);
        let fed = (a.energy[i] + a.broth[i]) / a.cap[i] >= least;
        fed && a.age[i] >= HIRED_FROM && !a.ordered[i] && a.sick[i] <= 0 && a.hurt[i] < 0.35 && self.weary(i) < 0.7 && (reaps || a.today[i] < self.a_days_work(i)) && self.light() >= 0.3
    }

    /// Has i a field, in the days in which grain is ripe?
    pub(crate) fn reaps(&self, i: usize) -> bool {
        self.agents.chore[i] == TEND as i32 && self.harvests && self.is_ripe()
    }

    /// Does i want more in its arms before it goes home, because more grain stands close by?
    pub(crate) fn fills_arms(&self, i: usize) -> bool {
        let a = &self.agents;
        self.has_chores && self.reaps(i) && a.held[i] < 0.8 * self.arms_full(i) && self.fit_for_work(i) && self.field_step(i, a.chore_at[i] as usize).is_some()
    }

    /// Goes on with the piece of work that i has set its mind on, or takes up what somebody it lives with has left. False if
    /// there is none, or i is in no state for it: then it is asked what it wants.
    pub fn sees_it_through(&mut self, i: usize, why: u8) -> bool {
        // The village first, for whoever has done something or sits about.
        let free = matches!(why, DONE | STUCK) || matches!(why, RESTLESS | NEW_HOUR) && self.is_idle(i);
        let courts = self.agents.ready[i] && self.agents.mate[i] >= 0 && self.tick - self.agents.chose[i] > self.asks;
        if free && !courts && !self.reaps(i) && !self.is_off(i) && self.serves(i) {
            return true;
        }
        if !self.has_chores || !self.fit_for_work(i) {
            return false;
        }
        // It stops and thinks when it has been at the same thing for long, or something happens. Only ripe grain does not wait.
        if !matches!(why, DONE | STUCK) && !(matches!(why, RESTLESS | NEW_HOUR) && self.reaps(i) && !self.at_chore(i)) {
            return false;
        }
        // With a partner in reach it asks itself now and then whether it wants something else.
        let a = &self.agents;
        if a.ready[i] && a.mate[i] >= 0 && self.tick - a.chose[i] > self.asks {
            return false;
        }
        let mut next = None;
        // What the whole village needs goes before one's own beds, but not before ripe grain.
        if self.has_heirs && !self.reaps(i) && matches!(self.agents.chore[i], -1 | CHORE_TEND) && self.agents.village[i] >= 0 {
            next = self.takes_over(i, Some(RAISE));
        }
        // While robbers are about, so does the wall.
        if next.is_none() && self.has_rings && self.has_heirs && !self.reaps(i) && matches!(self.agents.chore[i], -1 | CHORE_TEND) && self.fears_robbers(i) {
            next = self.takes_over(i, Some(WALL));
        }
        // And so does an ox for the plow.
        if next.is_none() && self.has_heirs && !self.reaps(i) && matches!(self.agents.chore[i], -1 | CHORE_TEND) && self.agents.house[i] >= 0 {
            next = self.takes_over(i, Some(BREAK_IN));
        }
        let beds = self.agents.chore[i] == CHORE_TEND && self.leaves_its_beds(i);
        if next.is_none() && self.agents.chore[i] >= 0 && !beds {
            let goal = self.agents.chore[i] as u8;
            next = self.step_of(i, goal, self.agents.chore_at[i] as usize);
            if next.is_none() && goal != TEND {
                self.ends_work(i);
                let (goal, at) = (self.agents.chore[i], self.agents.chore_at[i]);
                next = (goal >= 0).then(|| self.step_of(i, goal as u8, at as usize)).flatten();
            }
        }
        let own = next.is_some();
        if next.is_none() && self.has_heirs {
            next = self.takes_over(i, None);
        }
        let Some((goal, at)) = next else { return self.has_heirs && self.helps_out(i) };
        let a = &self.agents;
        // A home may have been begun a step further, where it fits.
        if a.failed[i] == goal && self.tick < a.failed_until[i] && (matches!(goal, SETTLE | WALL) || a.failed_at[i] == at as i32) {
            return false;
        }
        if self.makes_ready(i) {
            return true;
        }
        if own {
            self.resumed[0] += 1;
        }
        // Whoever goes to cut grain takes home first what else it holds, to have its arms free.
        let a = &self.agents;
        if goal == GATHER && a.held[i] > 0.3 && a.held_dry[i] <= MOSTLY {
            let home = usize::try_from(a.home[i]).ok().filter(|&t| self.home_on(t).is_some() && self.apart(self.tile(i), t) <= TAKES_OVER_FROM * TAKES_OVER_FROM);
            if let Some(t) = home.filter(|_| a.failed[i] != PUT_BY || self.tick >= a.failed_until[i]) {
                self.begin_goal(i, PUT_BY, t, None);
                return true;
            }
        }
        self.begin_goal(i, goal, at, None);
        true
    }

    /// Whoever has nothing of its own to do goes on with what the village pays for: with the job that it broke off, or else with the
    /// nearest that is open. That makes nobody a craftsman: a trade is for everybody to choose.
    fn helps_out(&mut self, i: usize) -> bool {
        if self.agents.village[i] < 0 || self.jobs.len() == 0 {
            return false;
        }
        let a = &self.agents;
        let (here, had) = (self.tile(i), a.had_job[i]);
        let tried = |k: usize| a.failed[i] == self.jobs.goal[k] && self.tick < a.failed_until[i];
        let far = |k: usize| self.apart(here, self.jobs.tile[k] as usize);
        let open = (0..self.jobs.len()).filter(|&k| self.jobs.goal[k] != GUARD && !tried(k) && far(k) <= TAKES_OVER_FROM * TAKES_OVER_FROM && self.can_be_hired(i, k));
        // Ripe grain does not wait.
        let grain = |k: usize| self.sends_carriers && self.is_reaping(k);
        let Some(k) = open.min_by_key(|&k| (!grain(k), self.jobs.number[k] != had, far(k), k)) else { return self.asks_in_the_hall(i) };
        if self.makes_ready(i) {
            return true;
        }
        let trade = (self.agents.trade[i], self.agents.worked_at[i]);
        let goes = self.take_job(i, k);
        if trade.0 < 0 {
            (self.agents.trade[i], self.agents.worked_at[i]) = trade;
        }
        goes
    }

    /// The nearest work that was left by somebody of the same house, or else of the same village.
    fn takes_over(&mut self, i: usize, only: Option<u8>) -> Option<(u8, usize)> {
        let (house, village) = (self.agents.house[i], self.agents.village[i]);
        let here = self.tile(i);
        let far = |l: &Left| self.apart(here, l.tile as usize) + if l.house == house { 0 } else { 400 };
        let ours = |l: &&Left| l.house == house || village >= 0 && l.village == village;
        let reach = |l: &&Left| self.apart(here, l.tile as usize) <= TAKES_OVER_FROM * TAKES_OVER_FROM;
        // Nobody takes on a second field.
        let free = |l: &&Left| l.goal != TEND || self.agents.chore[i] != CHORE_TEND && self.agents.field_at[i] < 0;
        let mut all: Vec<Left> = self.left_work.iter().filter(|l| only.is_none_or(|g| g == l.goal)).filter(ours).filter(reach).filter(free).copied().collect();
        all.sort_by_key(|l| far(l));
        let (left, next) = all.into_iter().take(3).find_map(|l| self.step_of(i, l.goal, l.tile as usize).map(|next| (l, next)))?;
        if let Some(k) = self.left_work.iter().position(|l| *l == left) {
            self.left_work.swap_remove(k);
        }
        if left.goal == BREAK_IN || matches!(left.goal, RAISE | WALL) && left.house < 0 {
            self.resumed[4] += 1;
        } else {
            self.resumed[1] += 1;
            self.resumed[2] += (self.agents.age[i] < 20 * LIFE_YEAR) as u32;
        }
        self.begins_work(i, left.goal, left.tile as usize);
        Some(next)
    }

    /// The work of i came to nothing just now. After a few times in a row it lets it be.
    pub fn work_fails(&mut self, i: usize) {
        if self.agents.chore[i] >= 0 && self.at_chore(i) {
            self.agents.chore_fails[i] += 1;
            if self.agents.chore_fails[i] >= GIVES_UP_AFTER {
                self.ends_work(i);
            }
        }
    }

    /// Whoever is hungry and knows of food at home, or has some due in the store of its village, goes there to eat before it looks for
    /// anything else. True if it set out.
    pub fn goes_to_table(&mut self, i: usize) -> bool {
        let a = &self.agents;
        let fed = (a.energy[i] + a.broth[i]) / a.cap[i];
        let calm = a.water[i] > 0.2 * WATER_FULL && a.hurt[i] < 0.35 && a.core[i] >= 35.0 && !a.ordered[i];
        if !self.keeps_grain || !self.harvests || fed >= self.needs || !calm || a.age[i] < if self.care.table { CARRIED } else { crate::goals::offers::WORKS_FROM } || a.goal[i] == MEAL && a.goal_did[i] > 0 {
            return false;
        }
        let tried = |t: usize| a.failed[i] == MEAL && self.tick < a.failed_until[i] && a.failed_at[i] == t as i32;
        let home = usize::try_from(a.home[i]).ok().filter(|&t| self.home_on(t).is_some() && self.tiles.pile[t] > 0.3);
        let store = self.village_of(i).filter(|&v| self.storehouse(v).is_some() && self.allowance(i, v) > 0.3).map(|v| self.villages.tile[v] as usize);
        let t = [home, store].into_iter().flatten().filter(|&t| !tried(t) && self.gap_to(i, t) <= if a.age[i] < crate::goals::offers::WORKS_FROM { TODDLES } else { KNOWS_TABLE }).min_by(|&s, &t| self.gap_to(i, s).total_cmp(&self.gap_to(i, t)));
        let Some(t) = t else { return false };
        if a.held[i] > 0.1 && self.may_eat_held(i) {
            return false;
        }
        self.begin_goal(i, MEAL, t, None);
        true
    }

    /// Whoever is at work and only a little hungry or thirsty brings this step to its end first, without being asked, and sees to that
    /// before the next one, see `makes_ready`.
    pub fn sees_to_itself(&self, i: usize) -> bool {
        let a = &self.agents;
        if !self.has_chores || !self.is_at_work(i) || self.light() < 0.3 || a.ordered[i] {
            return false;
        }
        let (fed, wet) = ((a.energy[i] + a.broth[i]) / a.cap[i], a.water[i] / WATER_FULL);
        fed > 0.35 && wet > 0.25 && a.core[i] >= 36.2 && a.hurt[i] < 0.15 && a.poison[i] < 0.15 && a.tired[i] < 0.6
    }
}
