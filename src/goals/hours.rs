//! A day with hours. Each trade has a time of day that suits it, and whoever has the trade is used to it: they eat and drink before, go to
//! their own work first as long as their hours last, have a meal in one break instead of many, and after that do what they like: their
//! field, their hut, their family.
//!
//! It is a habit and no order. Hours are longer where much waits and shorter for whoever has a small child, is with child or old. Hunger,
//! thirst, wounds, a crying child, courting, ripe grain and every danger come first, as they did before.

use super::*;

/// Which of this there is in a world. For trials: HOURS=0 is a world without any, and BREAKS, FREETIME, BENDS, NIGHTS and WATCHES each with 1 or
/// 0 a part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Habits {
    /// People eat and drink their fill before their hours and in one break.
    pub breaks: bool,
    /// Afterwards nobody sends them to work, and they don't go by themselves.
    pub free: bool,
    /// Their hours are longer or shorter by what there is to do and how they live.
    pub bends: bool,
    /// Everybody who has a home is there when it gets dark, and stays until it is light.
    pub nights: bool,
    /// Some watch by night, in turns.
    pub watches: bool,
}

impl Habits {
    pub fn told(setting: impl Fn(&str) -> Option<String>) -> Self {
        let on = |part: &str| setting(part).or_else(|| setting("HOURS")).is_none_or(|v| v != "0");
        Habits {
            breaks: on("BREAKS"),
            free: on("FREETIME"),
            bends: on("BENDS"),
            nights: on("NIGHTS"),
            watches: on("WATCHES"),
        }
    }

    /// All of it, or nothing.
    pub fn all(on: bool) -> Self {
        Habits { breaks: on, free: on, bends: on, nights: on, watches: on }
    }

    fn any(&self) -> bool {
        self.breaks || self.free || self.watches
    }
}

/// What the hours of somebody say just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// It has no trade with hours.
    Without,
    Works,
    Rests,
    Off,
}

/// Everybody is a farmer for themselves, and goes by the field. Hunters go when there is something to hunt, and healers when somebody is ill.
pub fn has_hours(trade: usize) -> bool {
    !matches!(trade, FIELDWORK | HUNTING | HEALCRAFT)
}

impl World {
    /// The trade of i if it is one with hours.
    fn trade_with_hours(&self, i: usize) -> Option<usize> {
        let a = &self.agents;
        self.trade(i).filter(|&t| self.habits.any() && has_hours(t) && a.village[i] >= 0)
    }

    /// Ticks since the hours of i began, today or yesterday.
    fn into_hours(&self, i: usize) -> i32 {
        (self.tick % DAY - self.agents.works_from[i]).rem_euclid(DAY)
    }

    /// Is i at work now by its hours, on its break, or free?
    pub fn turn(&self, i: usize) -> Turn {
        if self.trade_with_hours(i).is_none() || self.agents.works_long[i] <= 0 {
            return Turn::Without;
        }
        let (now, a) = (self.into_hours(i), &self.agents);
        if now >= a.works_long[i] {
            Turn::Off
        } else if (0..A_BREAK).contains(&(now - a.rests_at[i])) && !self.has_eaten(i) {
            Turn::Rests
        } else {
            Turn::Works
        }
    }

    /// Has i eaten and drunk so much that its break is over?
    fn has_eaten(&self, i: usize) -> bool {
        let a = &self.agents;
        a.energy[i] + a.broth[i] >= HAS_EATEN * a.cap[i] && a.water[i] >= HAS_EATEN * WATER_FULL
    }

    /// Now and then everybody looks how long the day will be.
    pub fn set_hours(&mut self) {
        if !self.habits.any() || self.tick % SETS_HOURS != 0 {
            return;
        }
        // How many pieces of work wait for each trade of a village, and for how many.
        let a = &self.agents;
        let mut waits = vec![[0i32; TRADES]; self.villages.len()];
        for k in (0..self.jobs.len()).filter(|&k| self.jobs.number[k] >= 0) {
            if let Some(trade) = self.trade_for(k).filter(|_| self.jobs.taken[k] <= 0) {
                waits[self.jobs.village[k] as usize][trade] += 1;
            }
        }
        let mut has = vec![[0i32; TRADES]; self.villages.len()];
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            if let Some(trade) = self.trade_with_hours(i) {
                has[a.village[i] as usize][trade] += 1;
            }
        }
        for i in 0..self.agents.len() {
            let Some(trade) = self.trade_with_hours(i).filter(|_| self.agents.energy[i] > 0.0)
            else {
                self.agents.works_long[i] = 0;
                continue;
            };
            let v = self.agents.village[i] as usize;
            let usual = &HOURS[trade];
            // Those of one trade don't all sit down at the same time.
            let apart = (self.agents.uid[i] % 3 - 1) * BREAKS_APART;
            self.agents.works_from[i] = usual.from;
            self.agents.rests_at[i] = usual.rests - usual.from + apart;
            let mut long = usual.long;
            if !self.habits.bends {
                self.agents.works_long[i] = long;
                continue;
            }
            let a = &self.agents;
            // Who looks after others has no work on the board.
            let on_board = !matches!(
                trade,
                COOKING | WATERING | BURYING | HERDING | MINING | GUARDING | STEWARDSHIP
            );
            long += match waits[v][trade] {
                n if n > has[v][trade] => MUCH_TO_DO,
                0 if on_board => -LITTLE_TO_DO,
                _ => 0,
            };
            if a.age[i] >= GROWN_OLD {
                long -= OLD_PEOPLE;
            }
            self.agents.works_long[i] = long;
        }
    }

    /// Does i eat and drink its fill now, before its hours and in its break?
    fn has_time_to_eat(&self, i: usize) -> bool {
        self.habits.breaks
            && match self.turn(i) {
                Turn::Rests => true,
                Turn::Off => self.into_hours(i) >= DAY - BREAKFAST,
                _ => false,
            }
    }

    /// How full of food and water i wants to be before it sets out for a piece of work.
    pub(crate) fn sets_out_with(&self, i: usize) -> f64 {
        if self.habits.nights && self.tick % DAY >= EVENING {
            return EATS_ITS_FILL;
        }
        if !self.habits.breaks {
            return READY;
        }
        match self.turn(i) {
            _ if self.has_time_to_eat(i) => EATS_ITS_FILL,
            // That is what the break is for.
            Turn::Works => WILL_DO,
            _ => READY,
        }
    }

    /// May i go to the work of its trade of its own accord? `done`: has it done what it used to do in a day, where nobody has hours.
    pub(crate) fn is_time_for_work(&self, i: usize, done: bool) -> bool {
        match self.turn(i) {
            Turn::Without => !done,
            Turn::Works => true,
            Turn::Rests | Turn::Off => !self.habits.free && !done,
        }
    }

    /// Is i free by its hours, so that others leave it alone?
    pub(crate) fn is_off(&self, i: usize) -> bool {
        self.habits.free && self.turn(i) == Turn::Off
    }

    /// Whoever is done with something when it is time for a meal has one, and drinks. True if it has set out for that.
    pub fn takes_its_break(&mut self, i: usize, why: u8) -> bool {
        // Nobody leaves off halfway for it.
        let halfway = why == RESTLESS && (self.agents.job[i] >= 0 || self.agents.serves[i]);
        if halfway
            || !matches!(why, DONE | STUCK | RESTLESS | NEW_HOUR)
            || self.agents.ordered[i]
            || self.light() < 0.05
            || !self.has_time_to_eat(i)
        {
            return false;
        }
        self.job_ends(i, why == DONE);
        self.makes_ready(i)
    }
    /// i has made up its mind to eat or drink in the middle of its hours. Can that wait for the break?
    pub fn can_wait_for_break(&self, i: usize) -> bool {
        let a = &self.agents;
        let least = match a.goal[i] {
            MEAL => (a.energy[i] + a.broth[i]) / a.cap[i],
            WATER => a.water[i] / WATER_FULL,
            _ => return false,
        };
        self.habits.breaks && a.job[i] < 0 && least >= NOT_YET_HUNGRY && self.turn(i) == Turn::Works
    }

    /// The finished home of i, if it is near enough to be there by dark.
    fn bed_for_night(&self, i: usize) -> Option<usize> {
        let t = usize::try_from(self.agents.home[i]).ok()?;
        let h = self.home_on(t)?;
        (self.homes.strength[h] >= HUT && self.belongs(i, h) && self.gap_to(i, t) <= NEAR_HOME)
            .then_some(t)
    }

    /// In the evening and at night whoever is done with something goes home, sits with its family until it is dark, and sleeps until it
    /// is light. `chose`: it has just made up its mind for something, and does that if it can't wait. True if it goes home or stays there.
    pub fn is_home_by_dark(&mut self, i: usize, why: u8, chose: bool) -> bool {
        let (a, now) = (&self.agents, self.tick % DAY);
        if !self.habits.nights
            || now < EVENING
            || a.on_watch[i]
            || self.is_healing(i)
            || a.ordered[i]
            || a.boat[i] >= 0
            || a.bears[i] >= 0
            || self.is_below(i)
        {
            return false;
        }
        let dry = a.water[i] < CANT_WAIT * WATER_FULL;
        let hungry = a.energy[i] + a.broth[i] < CANT_WAIT * a.cap[i];
        if chose {
            let urgent = match a.goal[i] {
                WATER => dry,
                MEAL if a.goal_at[i] == a.home[i] => true,
                MEAL | GATHER | COLLECT => hungry,
                IDLE | NAP | EXPLORE | VISIT | TEND | HANDIWORK | PICK_UP | WALL | SETTLE
                | MASON | MARK_LAND | PLANT_TREES | COOPER | TOOL | PUT_BY | CHASE => false,
                _ => true,
            };
            if urgent || a.job[i] >= 0 {
                return false;
            }
        } else if a.ready[i] && a.mate[i] >= 0 && self.tick - a.chose[i] > self.asks {
            return false; // with somebody in reach it asks itself first whether it wants to go courting
        } else if !matches!(why, DONE | STUCK | NEW_HOUR | RESTLESS)
            || dry
            || hungry
            || a.serves[i] && !matches!(why, DONE | STUCK)
        {
            return false;
        }
        let Some(t) = self.bed_for_night(i) else { return false };
        // Supper comes first, as long as one can see what one eats.
        if !chose && self.light() >= 0.05 {
            self.job_ends(i, why == DONE);
            if self.makes_ready(i) {
                return true;
            }
        }
        let goal = if self.can_sleep(i, t) { NAP } else { IDLE };
        let a = &self.agents;
        if a.failed[i] == goal && self.tick < a.failed_until[i] {
            return false;
        }
        if (a.goal[i], a.goal_at[i]) == (goal, t as i32) && !matches!(why, DONE | STUCK) {
            return true;
        }
        self.job_ends(i, why == DONE);
        self.begin_goal(i, goal, t, None);
        true
    }

    // ---- By night ----

    /// The guards of a village keep watch over it in the dark, on its tower or else at its store: one until midnight, the next until dawn.
    /// Where there is only one, it takes one half in one night and the other in the next.
    pub fn set_watch(&mut self) {
        if !self.habits.watches || self.tick % CHANGES_GUARD != 0 {
            return;
        }
        let now = self.tick % DAY - NIGHTFALL;
        let turn = now * TURNS_A_NIGHT / (DAY - NIGHTFALL);
        let night = self.tick / DAY;
        for v in 0..self.villages.len() {
            let (there, grown) = (self.villages.number[v] >= 0, self.villages.grown[v]);
            let due = if there && now >= 0 && grown >= WATCHED_FROM {
                self.whose_watch(v, night * TURNS_A_NIGHT + turn)
            } else {
                None
            };
            for i in 0..self.agents.len() {
                if self.agents.on_watch[i] && self.agents.village[i] == v as i32 && Some(i) != due {
                    self.agents.on_watch[i] = false;
                    if self.agents.goal[i] == GUARD {
                        self.agents.got_on[i] = self.tick - DAY; // it looks up, and is asked what it does now
                    }
                }
            }
            let Some(i) = due else { continue };
            let a = &self.agents;
            let busy = a.ordered[i]
                || a.job[i] >= 0
                || a.bears[i] >= 0
                || matches!(a.goal[i], ATTACK | ANSWER_FIRE | SOUND_ALARM) && a.asleep[i] <= 0;
            if busy || a.goal[i] == GUARD && a.on_watch[i] {
                continue;
            }
            let Some(h) = self.storehouse(v) else { continue };
            let tower = self.core_of(v, 3).filter(|&h| self.homes.sound[h]);
            let at = self.homes.tile[tower.unwrap_or(h)] as usize;
            self.agents.asleep[i] = 0;
            self.begin_goal(i, GUARD, at, None);
            self.agents.on_watch[i] = true;
            self.settle_mind(i, CALLED);
        }
    }

    /// Who of the guards of village v has this watch, if it is fit for it.
    fn whose_watch(&self, v: usize, number: i32) -> Option<usize> {
        let a = &self.agents;
        let fit = |&i: &usize| {
            a.energy[i] + a.broth[i] >= FIT_TO_WATCH * a.cap[i]
                && a.water[i] >= CANT_WAIT * WATER_FULL
                && a.hurt[i] < 0.35
                && a.sick[i] <= 0
                && a.pregnant[i] <= 0
                && a.age[i] >= ADULT
                && !self.is_below(i)
        };
        let mut guards: Vec<usize> = (0..a.len())
            .filter(|&i| {
                a.energy[i] > 0.0 && a.village[i] == v as i32 && a.trade[i] == GUARDING as i8
            })
            .filter(fit)
            .collect();
        guards.sort_by_key(|&i| a.uid[i]);
        let n = guards.len() as i32;
        // With one, every other watch is its own, and not the same half each night.
        if n == 1 && (number + number / TURNS_A_NIGHT) % TURNS_A_NIGHT != 0 {
            return None;
        }
        (n > 0).then(|| guards[(number % n) as usize])
    }

    // ---- For whoever looks ----

    /// What part of its day it is for everybody, once a tick.
    pub(crate) fn note_parts(&mut self) {
        for i in 0..self.agents.len() {
            self.agents.part[i] = self.part_of_day(i);
        }
    }

    fn part_of_day(&self, i: usize) -> u8 {
        let a = &self.agents;
        if a.energy[i] <= 0.0 {
            return FREE;
        }
        if a.asleep[i] > 0 {
            return SLEEPS;
        }
        if a.on_watch[i] && a.goal[i] == GUARD {
            return KEEPS_WATCH;
        }
        if self.is_at_work(i) || a.sent[i] {
            return AT_ITS_WORK;
        }
        if self.turn(i) == Turn::Rests {
            return ON_A_BREAK;
        }
        if matches!(a.goal[i], FEED | COURT) {
            return WITH_THEIRS;
        }
        let sits = matches!(a.goal[i], IDLE | VISIT | MEAL);
        let mut near = false;
        if sits {
            self.crowd.each(a.x[i], a.y[i], WITH_FAMILY, |j| {
                near |= j != i
                    && a.energy[j] > 0.0
                    && a.house[j] == a.house[i]
                    && a.house[i] >= 0
                    && self.apart2(i, j) <= WITH_FAMILY * WITH_FAMILY;
            });
        }
        if near {
            WITH_THEIRS
        } else {
            FREE
        }
    }
}
