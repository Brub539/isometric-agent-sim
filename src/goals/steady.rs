//! Whoever has a craft in a village keeps to it. Its own work comes before the small things that anybody could do, it leaves
//! other trades' work to those who have that trade or none, and its field to the farmers. A village does not turn somebody away
//! who knows the work because whoever plans there does not care for them, and while the best of a trade has its hands full the
//! next one is asked at once.
//!
//! A herder sees to the animals of all families of its village, so that each of them need not: it makes their pens and their
//! hay, tames and teaches their cattle and brings home what strays. Animals, pens and gear stay those of the family.

use super::*;
use crate::constants::CHOICES;

/// Which of this there is in a world. For trials: KEEPING=0 is a world without, and OWN_FIRST, NOT_OTHERS, EVEN_DISLIKED, ASKS_NEXT,
/// NO_BEDS, HERDERS and FEWER each with 1 or 0 a part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steady {
    /// Its own trade's work before what can wait.
    pub own: bool,
    /// No work of other trades.
    pub only: bool,
    /// A planner takes on whoever knows the work, liked or not.
    pub disliked: bool,
    /// While the best have their hands full the next is asked.
    pub next: bool,
    /// The fields are for the farmers.
    pub beds: bool,
    /// Herders, who look after the animals of all families around.
    pub herds: bool,
    /// Half as many water carriers and gravediggers, so that there is enough for each of them to do.
    pub few: bool,
}

impl Steady {
    pub fn told(setting: impl Fn(&str) -> Option<String>) -> Self {
        let on = |part: &str| setting(part).or_else(|| setting("KEEPING")).is_none_or(|v| v != "0");
        Steady {
            own: on("OWN_FIRST"),
            only: on("NOT_OTHERS"),
            disliked: on("EVEN_DISLIKED"),
            next: on("ASKS_NEXT"),
            beds: on("NO_BEDS"),
            herds: on("HERDERS"),
            few: on("FEWER"),
        }
    }

    /// All of it, or nothing.
    pub fn all(on: bool) -> Self {
        Steady { own: on, only: on, disliked: on, next: on, beds: on, herds: on, few: on }
    }
}

impl World {
    /// Would i rather do what its own trade asks for than what it has just set its mind on?
    pub(crate) fn rather_works(&self, i: usize) -> bool {
        if !self.keeping.own || !self.is_kept(i) || self.agents.job[i] >= 0 || self.is_off(i) {
            return false;
        }
        if self.can_wait_for_break(i) {
            return true;
        }
        let goal = self.agents.goal[i];
        let Some(other) = self
            .trade_in(goal)
            .or((goal == HANDIWORK).then_some(WOODWORK))
            .filter(|&t| Some(t) != self.trade(i))
        else {
            return false;
        };
        // A tool that it needs, water for its home, and a roof over its head don't wait.
        let roof = || {
            usize::try_from(self.agents.home[i])
                .ok()
                .and_then(|t| self.home_on(t))
                .is_some_and(|h| self.homes.strength[h] >= HUT)
        };
        other != HUNTING
            && !matches!(goal, TOOL | BRING_WATER | COOPER)
            && (goal != SETTLE || roof())
    }

    /// Is job k work of another trade than that of i, which i leaves to others, because its own trade asks for it too? What its
    /// village needs for its next step, and ripe grain, are everybody's.
    pub(crate) fn leaves_to_others(&self, i: usize, k: usize) -> bool {
        let (v, own) = (self.agents.village[i], self.trade(i));
        let other =
            |k: usize| self.trade_for(k).is_some_and(|t| Some(t) != own && t != STEWARDSHIP);
        if !self.keeping.only
            || !self.is_kept(i)
            || v != self.jobs.village[k]
            || self.jobs.step[k] >= 0
            || self.is_reaping(k)
            || !other(k)
        {
            return false;
        }
        let asked = |m: usize| {
            self.jobs.village[m] == v
                && self.trade_for(m) == own
                && self.is_open(m)
                && self.has_heard(i, m)
        };
        self.has_service(i) || (0..self.jobs.len()).any(asked)
    }

    /// Does i leave its beds to the farmers of its village?
    pub(crate) fn leaves_its_beds(&self, i: usize) -> bool {
        let a = &self.agents;
        // A herder without a village leaves them to the others of its family, if there are any.
        let family = || {
            (0..a.len()).any(|j| {
                j != i
                    && a.energy[j] > 0.0
                    && a.age[j] >= ADULT
                    && a.house[j] == a.house[i]
                    && a.trade[j] != HERDING as i8
            })
        };
        self.keeping.beds
            && !self.is_ripe()
            && (self.is_kept(i) || self.is_herder(i) && a.house[i] >= 0 && family())
    }

    /// Is i taken on for work by `by`, because it knows the trade, though `by` doesn't care for it?
    pub(crate) fn is_taken_on(&self, i: usize, by: usize, k: usize) -> bool {
        self.keeping.disliked
            && self.trade(i).is_some()
            && self.trade(i) == self.trade_for(k)
            && self.likes(by, i) >= HATES
    }

    /// Has everybody in the village who is better than i at this trade their hands full?
    pub(crate) fn better_ones_are_busy(&self, i: usize, v: i32, trade: usize) -> bool {
        let a = &self.agents;
        self.keeping.next
            && (0..a.len()).all(|j| {
                j == i
                    || a.energy[j] <= 0.0
                    || a.village[j] != v
                    || a.practice[j][trade] <= a.practice[i][trade]
                    || a.job[j] >= 0
                    || a.asleep[j] > 0
            })
    }

    /// Is i a herder? Then it sees to the animals of its village, or without one to those of its family.
    pub(crate) fn is_herder(&self, i: usize) -> bool {
        self.keeping.herds && self.agents.trade[i] == HERDING as i8
    }

    /// The house whose animals i sees to: its own, or as a herder just now that of others; and the home of that.
    pub fn farm_house(&self, i: usize) -> i32 {
        if self.agents.herds[i] >= 0 {
            self.agents.herds[i]
        } else {
            self.agents.house[i]
        }
    }

    pub(crate) fn farm_home(&self, i: usize) -> i32 {
        if self.agents.herds[i] >= 0 {
            self.agents.herds_at[i]
        } else {
            self.agents.home[i]
        }
    }

    /// i sets out for something else, and remembers whose animals it was at.
    pub(crate) fn leaves_herd(&mut self, i: usize, goal: u8) {
        let a = &mut self.agents;
        if a.herds[i] >= 0 && !at_animals(goal) {
            (a.herds_was[i], a.herds_was_at[i], a.herds[i]) = (a.herds[i], a.herds_at[i], -1);
        }
    }

    /// i goes back to whose animals it was called away from.
    pub(crate) fn turns_back_to_herd(&mut self, i: usize) {
        let a = &mut self.agents;
        if a.herds_was[i] >= 0 {
            (a.herds[i], a.herds_at[i], a.herds_was[i]) = (a.herds_was[i], a.herds_was_at[i], -1);
        }
    }

    /// The houses that keep cattle around i, where one of them lives and how many they have: that of i, and those of its village.
    fn farms_around(&self, i: usize) -> Vec<(i32, i32, usize)> {
        let (a, w) = (&self.agents, &self.animals);
        let mut kept = std::collections::BTreeMap::<i32, usize>::new();
        for k in (0..w.len()).filter(|&k| w.owner[k] >= 0 && w.food[k] > 0.0 && w.kind[k] == GRAZER)
        {
            *kept.entry(w.owner[k]).or_default() += 1;
        }
        let lives = |house: i32| {
            (0..a.len()).find(|&j| {
                a.energy[j] > 0.0
                    && a.house[j] == house
                    && a.home[j] >= 0
                    && (house == a.house[i] || a.village[i] >= 0 && a.village[j] == a.village[i])
            })
        };
        kept.into_iter()
            .filter_map(|(house, n)| lives(house).map(|j| (house, a.home[j], n)))
            .collect()
    }

    /// Does a herder see to the animals of i's family, so that i has no need to?
    pub(crate) fn leaves_its_herd(&self, i: usize) -> bool {
        if !self.keeping.herds || self.is_herder(i) {
            return self.is_herder(i);
        }
        let a = &self.agents;
        (0..a.len()).any(|j| {
            a.trade[j] == HERDING as i8
                && a.energy[j] > 0.0
                && (a.house[j] == a.house[i] && a.house[i] >= 0
                    || a.village[j] >= 0 && a.village[j] == a.village[i])
        })
    }

    /// Whoever sees to the animals of its family is the one who does so from then on, if it has no craft.
    pub(crate) fn may_become_herder(&mut self, i: usize, goal: u8) {
        if self.keeping.herds
            && goal != DRIVE
            && goal != SLAUGHTER
            && matches!(self.trade(i), None | Some(FIELDWORK))
            && self.agents.age[i] >= ADULT
        {
            self.take_up_trade(i, HERDING);
        }
    }

    /// The planner of village v sees to it that there is a herder for every few cattle of its families.
    pub(super) fn staff_herds(&mut self, v: usize, planner: usize) {
        if !self.keeping.herds {
            return;
        }
        let cattle: usize = self.farms_around(planner).iter().map(|f| f.2).sum();
        let a = &self.agents;
        let there = (0..a.len())
            .filter(|&i| {
                a.energy[i] > 0.0 && a.village[i] == v as i32 && a.trade[i] == HERDING as i8
            })
            .count();
        if cattle < 2 || there * CATTLE_FOR_ONE >= cattle {
            return;
        }
        if let Some(i) = self.whom_to_ask(v, planner, HERDING) {
            self.leaves_work(i);
            self.take_up_trade(i, HERDING);
        }
    }

    /// A herder who has done something goes on with what the next of the herds needs, the nearest first.
    pub(super) fn tends_herds(&mut self, i: usize, why: u8) -> bool {
        let a = &self.agents;
        let busy =
            !matches!(why, DONE | STUCK) && matches!(a.goal[i], MEAL | WATER | NAP | FEED | COURT);
        let free = a.job[i] < 0
            && !a.ordered[i]
            && a.boat[i] < 0
            && a.bears[i] < 0
            && a.pregnant[i] <= 0
            && !self.is_below(i);
        let well = a.energy[i] + a.broth[i] >= FIT_TO_SERVE * a.cap[i]
            && a.water[i] >= 0.3 * WATER_FULL
            && a.hurt[i] < 0.35
            && a.sick[i] <= 0
            && self.weary(i) < 0.7;
        let asks = a.ready[i] && a.mate[i] >= 0 && self.tick - a.chose[i] > self.asks;
        if !matches!(why, DONE | STUCK | RESTLESS | NEW_HOUR)
            || busy
            || !free
            || !well
            || asks
            || !self.is_time_for_work(i, a.today[i] >= A_DAY_OF_SERVICE)
            || self.light() < 0.3
        {
            return false;
        }
        if a.serves[i] && at_animals(a.goal[i]) && !matches!(why, DONE | STUCK) {
            return true;
        }
        let (x, y) = (a.x[i], a.y[i]);
        let far = |home: i32| {
            let (u, v) = self.map.grid.centre(home as usize);
            (u - x).hypot(v - y)
        };
        let mut farms = self.farms_around(i);
        farms.retain(|f| far(f.1) <= HERDS_WITHIN);
        farms.sort_by(|p, q| far(p.1).total_cmp(&far(q.1)).then(p.0.cmp(&q.0)));
        let was = (self.agents.herds[i], self.agents.herds_at[i]);
        for (house, home, _) in farms {
            let a = &self.agents;
            let taken = (0..a.len()).any(|j| {
                j != i
                    && a.energy[j] > 0.0
                    && a.goal_at[j] >= 0
                    && at_animals(a.goal[j])
                    && self.farm_house(j) == house
            });
            if taken {
                continue;
            }
            let own = house == self.agents.house[i];
            (self.agents.herds[i], self.agents.herds_at[i]) =
                if own { (-1, -1) } else { (house, home) };
            let Some((goal, at, who)) = self.next_on_farm(i) else { continue };
            if self.makes_ready(i) {
                return true;
            }
            self.begin_goal(i, goal, at, who);
            self.agents.serves[i] = true;
            return true;
        }
        (self.agents.herds[i], self.agents.herds_at[i]) = was;
        false
    }

    /// Everybody who is at the animals gets better at it, and whoever has it for a trade keeps it by that.
    pub(super) fn practise_herding(&mut self) {
        if !self.keeping.herds {
            return;
        }
        for i in 0..self.agents.len() {
            let a = &self.agents;
            if a.energy[i] > 0.0 && a.asleep[i] <= 0 && a.goal_at[i] >= 0 && at_animals(a.goal[i]) {
                self.practise(i, HERDING);
            }
        }
    }

    /// What i leaves to those whose trade it is is no choice for it.
    pub(super) fn leave_to_others(&self, i: usize, can: &mut [bool; CHOICES]) {
        let k = self.keeping;
        if k == Steady::default() || self.agents.age[i] < ADULT {
            return;
        }
        let craft = self.is_kept(i) || self.is_herder(i);
        let beds = craft && self.leaves_its_beds(i);
        let herds = k.herds && self.leaves_its_herd(i);
        let v = self.agents.village[i];
        let a = &self.agents;
        let watch = k.only
            && craft
            && self.trade(i) != Some(GUARDING)
            && (0..a.len())
                .any(|j| a.energy[j] > 0.0 && a.village[j] == v && a.trade[j] == GUARDING as i8);
        if !(beds || herds || watch) {
            return;
        }
        let not = |goal: u8| {
            beds && goal == TEND
                || watch && goal == GUARD
                || herds && matches!(goal, MAKE_PEN | BRING_ANIMAL | KEEP_ANIMALS | BREAK_IN)
        };
        for (c, &(goal, _)) in OPTIONS.iter().enumerate() {
            can[c] &= !not(goal);
        }
        for j in (0..ON_GROUND.len()).filter(|&j| not(ON_GROUND[j])) {
            (0..SITES).for_each(|n| can[site_choice(j, n)] = false);
        }
    }
}

/// Is this work with the animals of a family?
fn at_animals(goal: u8) -> bool {
    matches!(goal, MAKE_PEN | BRING_ANIMAL | KEEP_ANIMALS | SLAUGHTER | BREAK_IN | DRIVE)
}
