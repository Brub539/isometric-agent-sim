//! Daily chores that some do for all. A cook fills a basket in the store or on the land, holds it over a fire, and goes round
//! among those who are at work. A water carrier goes round with two pails on a yoke. A gravedigger sees to the dead of the
//! village, so that nobody else has to leave off for it. Who is fed and given water where they are need not walk for it.
//!
//! The planner of a village looks now and then whether there are enough of them, and asks somebody who has no trade, or is a
//! farmer like everybody, the young first. From then on it is their trade: they go to it by themselves for most of the light, for as
//! long as they are fit, and lose it like any other after two days without.

use super::*;
use crate::agent::hands::Food;

/// Which of this there is in a world. For trials: SERVICES=0 is a world without, and COOKS, WATERERS, DIGGERS and FULLDAYS each with 1
/// or 0 a part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Services {
    pub food: bool,
    pub water: bool,
    pub graves: bool,
    /// The village feeds those who have a trade, and they work at it for most of the day.
    pub days: bool,
}

impl Services {
    pub fn told(setting: impl Fn(&str) -> Option<String>) -> Self {
        let on =
            |part: &str| setting(part).or_else(|| setting("SERVICES")).is_none_or(|v| v != "0");
        Services {
            food: on("COOKS"),
            water: on("WATERERS"),
            graves: on("DIGGERS"),
            days: on("FULLDAYS"),
        }
    }

    /// All of it, or nothing.
    pub fn all(on: bool) -> Self {
        Services { food: on, water: on, graves: on, days: on }
    }

    fn has(&self, trade: usize) -> bool {
        [self.food, self.water, self.graves][trade - COOKING]
    }

    fn any(&self) -> bool {
        self.food || self.water || self.graves
    }
}

/// In `agents.seeks`, after the ticks that a basket has been over a fire: on the round with what it has.
const ON_ROUND: u8 = 100;

impl World {
    /// The service that i has for a trade, where there is such a thing.
    fn service_of(&self, i: usize) -> Option<usize> {
        self.trade(i).filter(|t| SERVICES.contains(t) && self.services.has(*t))
    }

    /// Is i on its round as a cook?
    pub(crate) fn is_cook(&self, i: usize) -> bool {
        self.agents.serves[i] && self.agents.goal[i] == FEED
    }

    /// Does its village see to it that i can give its day to its trade? Everybody is a farmer for themselves.
    pub(crate) fn is_kept(&self, i: usize) -> bool {
        self.services.days
            && self.agents.village[i] >= 0
            && self.trade(i).is_some_and(|t| t != FIELDWORK)
    }

    /// Has i a trade that is more than everybody's fields?
    fn has_craft(&self, i: usize) -> bool {
        self.trade(i).is_some_and(|t| t != FIELDWORK)
    }

    /// Eats out of its pouch and drinks out of its flask, without leaving off what it is at.
    pub(crate) fn has_lunch(&mut self, i: usize) {
        let a = &mut self.agents;
        if a.lunch[i] > 0.0
            && a.gut[i] < LUNCH_FROM * GUT * a.mass[i]
            && a.energy[i] + a.broth[i] < LUNCH_BELOW * a.cap[i]
        {
            let bite = a.lunch[i].min(LUNCH_BITE * a.mass[i]);
            a.lunch[i] -= bite;
            a.gut[i] += bite;
            a.broth[i] += bite * a.lunch_worth[i];
            a.poison[i] += bite * a.lunch_toxin[i];
        }
        if a.flask[i] > 0.0 && a.water[i] < SIPS_BELOW * WATER_FULL {
            let some = a.flask[i].min(WATER_FULL - a.water[i]);
            (a.water[i], a.flask[i]) = (a.water[i] + some, a.flask[i] - some);
        }
    }

    /// i fills the pouch of j from its basket.
    pub(crate) fn packs_lunch(&mut self, i: usize, j: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let some = food.amount.min(LUNCH * self.agents.mass[j] - self.agents.lunch[j]);
        if some <= 0.0 || self.agents.age[j] < HIRED_FROM {
            return;
        }
        // What it does to a body is what the same would do that is eaten at once.
        let a = &self.agents;
        let was = (a.gut[j], a.broth[j], a.poison[j]);
        self.swallow_cooked(j, food.portion(some), self.agents.cooked[i], None);
        let a = &mut self.agents;
        let (worth, toxin) = ((a.broth[j] - was.1) / some, (a.poison[j] - was.2) / some);
        (a.gut[j], a.broth[j], a.poison[j]) = was;
        let all = a.lunch[j] + some;
        a.lunch_worth[j] = (a.lunch_worth[j] * a.lunch[j] + worth * some) / all;
        a.lunch_toxin[j] = (a.lunch_toxin[j] * a.lunch[j] + toxin * some) / all;
        a.lunch[j] = all;
        self.use_held(i, some);
    }

    /// How good food with so much poison in it is for a cook: it knows its plants, and what is half as bad as the worst stays where
    /// it is.
    pub(crate) fn good_for_all(&self, i: usize, toxin: f64) -> f64 {
        if self.is_cook(i) {
            (1.0 - toxin / TOO_BITTER).max(0.0)
        } else {
            1.0
        }
    }

    /// How many times more than in its arms i has room for.
    pub(crate) fn basket(&self, i: usize) -> f64 {
        let a = &self.agents;
        let on = self.services.food && a.trade[i] == COOKING as i8;
        if on && (a.serves[i] || a.held[i] > HANDS * a.mass[i] * self.lightness(i)) {
            COOKS_BASKET
        } else {
            1.0
        }
    }

    /// Now and then the planner of each village looks whether enough people do this for the others, and asks one more.
    pub(crate) fn staff_services(&mut self) {
        if !self.services.any() {
            return;
        }
        for i in 0..self.agents.len() {
            let a = &mut self.agents;
            a.today[i] += (a.serves[i] && a.job[i] < 0 && a.asleep[i] <= 0) as i32;
        }
        self.practise_herding();
        if self.tick % STAFFS_EVERY != 0 || self.light() < 0.3 {
            return;
        }
        for v in 0..self.villages.len() {
            let planner =
                self.row_of(self.villages.planner[v]).filter(|&p| self.agents.asleep[p] <= 0);
            let Some(p) = planner
                .filter(|_| self.villages.number[v] >= 0 && self.villages.grown[v] >= SERVED_FROM)
            else {
                continue;
            };
            self.staff_herds(v, p);
            for (trade, one_for) in SERVICES.into_iter().zip(SERVE_ONE_FOR) {
                let one_for = if self.keeping.few && trade != COOKING { 2 * one_for } else { one_for };
                let a = &self.agents;
                let there = (0..a.len())
                    .filter(|&i| {
                        a.energy[i] > 0.0 && a.village[i] == v as i32 && a.trade[i] == trade as i8
                    })
                    .count() as i32;
                if !self.services.has(trade)
                    || there >= (self.villages.grown[v] + one_for / 2) / one_for
                {
                    continue;
                }
                if let Some(i) = self.whom_to_ask(v, p, trade) {
                    self.leaves_work(i);
                    self.take_up_trade(i, trade);
                }
            }
        }
    }

    /// Does i do this for the others? Then its village sends it nowhere else.
    pub(crate) fn has_service(&self, i: usize) -> bool {
        self.service_of(i).is_some() || self.is_herder(i)
    }

    /// Does i keep to what it does for its village, so that nobody sends it to other work? `to`: the trade of that work.
    pub(crate) fn stays_at_its_own(&self, i: usize, to: Option<usize>) -> bool {
        self.has_service(i) || self.is_kept(i) && self.trade(i) != to
    }

    /// Who of village v could do this for the others: whoever has no craft yet and has the longest before it, with a gift for it.
    pub(super) fn whom_to_ask(&self, v: usize, planner: usize, trade: usize) -> Option<usize> {
        let a = &self.agents;
        let fit = |i: &usize| {
            let i = *i;
            let free = matches!(self.trade(i), None | Some(FIELDWORK))
                && i != planner
                && a.job[i] < 0
                && !a.ordered[i]
                && a.called_for[i] < 0;
            let well = a.energy[i] >= FIT_TO_SERVE * a.cap[i] && a.hurt[i] < 0.35 && a.sick[i] <= 0;
            let light = trade != BURYING || a.pregnant[i] <= 0 && a.children[i] <= 0;
            a.energy[i] > 0.0
                && a.village[i] == v as i32
                && a.age[i] >= ADULT
                && free
                && well
                && light
        };
        let willing = |i: &usize| !self.standing || self.would_hire(planner, *i);
        let rank = |i: usize| a.age[i] as f64 / LIFE_YEAR as f64 - 3.0 * a.gift[i][trade];
        (0..a.len())
            .filter(fit)
            .filter(willing)
            .min_by(|&i, &j| rank(i).total_cmp(&rank(j)).then(i.cmp(&j)))
    }

    /// Has village v somebody who buries its dead?
    pub(crate) fn has_diggers(&self, v: usize) -> bool {
        let a = &self.agents;
        self.services.graves
            && (0..a.len()).any(|i| {
                a.energy[i] > 0.0 && a.village[i] == v as i32 && a.trade[i] == BURYING as i8
            })
    }

    /// Does a village look after the dead on tile t?
    pub fn dug_for(&self, t: usize) -> bool {
        self.services.graves
            && (0..self.villages.len())
                .any(|v| self.villages.number[v] >= 0 && self.lies_in(v, t) && self.has_diggers(v))
    }

    /// Sends the nearest gravedigger of the village in which body b lies to it, if one can go. True also if all of them are at others
    /// and it can wait until they are done.
    pub(crate) fn calls_digger(&mut self, b: usize, t: usize, goal: u8) -> bool {
        if !self.services.graves {
            return false;
        }
        let a = &self.agents;
        let (mut best, mut busy): (Option<(f64, usize)>, bool) = (None, false);
        for i in (0..a.len())
            .filter(|&i| a.energy[i] > 0.0 && a.trade[i] == BURYING as i8 && a.age[i] >= ADULT)
        {
            let near = self.village_of(i).is_some_and(|v| self.lies_in(v, t));
            if !near || a.asleep[i] > 0 {
                continue;
            }
            busy |= a.serves[i];
            let spare = !a.serves[i]
                && !a.ordered[i]
                && !matches!(a.goal[i], NAP | WATER | MEAL | FEED | ATTACK | RAID | COURT);
            let well = a.energy[i] > FED_FOR_IT * a.cap[i]
                && a.water[i] > 0.3 * WATER_FULL
                && a.hurt[i] < 0.35
                && a.sick[i] <= 0
                && a.bears[i] < 0
                && a.boat[i] < 0;
            let far = self.gap_to(i, t);
            if spare
                && well
                && !self.is_below(i)
                && a.today[i] < A_DAY_OF_SERVICE
                && best.is_none_or(|n| far < n.0)
            {
                best = Some((far, i));
            }
        }
        if let Some((_, i)) = best {
            self.begin_goal(i, goal, t, None);
            self.agents.serves[i] = true;
            self.settle_mind(i, CALLED);
            return true;
        }
        busy && self.bodies.rot[b] < DEAD_CAN_WAIT
    }

    fn lies_in(&self, v: usize, t: usize) -> bool {
        let ((x, y), (u, w)) =
            (self.map.grid.centre(self.villages.tile[v] as usize), self.map.grid.centre(t));
        (x - u).hypot(y - w) <= VILLAGE_REACH
    }

    /// Whoever does this for the others goes to it, or goes on with it, when it is done with something else. False if there is
    /// nobody to serve, or it is in no state for it: then it is asked what it wants, like everybody.
    pub fn serves_others(&mut self, i: usize, why: u8) -> bool {
        if self.is_herder(i) {
            return self.tends_herds(i, why);
        }
        if !self.services.any() || !matches!(why, DONE | STUCK | RESTLESS | NEW_HOUR) {
            return false;
        }
        let Some(trade) = self.service_of(i) else { return false };
        let a = &self.agents;
        let busy = !matches!(why, DONE | STUCK)
            && !a.serves[i]
            && matches!(a.goal[i], MEAL | WATER | NAP | FEED | COURT);
        let free = a.job[i] < 0
            && !a.ordered[i]
            && a.boat[i] < 0
            && a.bears[i] < 0
            && a.village[i] >= 0
            && !self.is_below(i);
        // A cook eats out of its basket, so that it need not be full to begin.
        let fit = if trade == COOKING { FIT_TO_COOK } else { FIT_TO_SERVE };
        let well = a.energy[i] + a.broth[i] >= fit * a.cap[i]
            && a.water[i] >= 0.3 * WATER_FULL
            && a.hurt[i] < 0.35
            && a.sick[i] <= 0
            && self.weary(i) < 0.7;
        let asks = a.ready[i] && a.mate[i] >= 0 && self.tick - a.chose[i] > self.asks;
        if busy || !free || !well || asks || !self.is_time_for_work(i, a.today[i] >= A_DAY_OF_SERVICE) || self.light() < 0.3 {
            return false;
        }
        if a.serves[i] && !matches!(why, DONE | STUCK) {
            return true; // on with the round
        }
        let goal = [FEED, BRING_WATER, BURY][trade - COOKING];
        let tried = a.failed[i] == goal
            || trade == BURYING && matches!(a.failed[i], BURY_IN_BEAST | CARRY_OFF);
        if tried && self.tick < a.failed_until[i] {
            return false;
        }
        let found = match trade {
            BURYING => self.body_for(i).map(|(goal, t)| (goal, t, None)),
            _ => self.whom_to_serve(i, goal).map(|j| (goal, self.tile(j), Some(j))),
        };
        let Some((goal, t, who)) = found else { return false };
        // It sees to itself first, but for what it has at hand in its work.
        if trade != WATERING && trade != COOKING && self.makes_ready(i) {
            return true;
        }
        self.begin_goal(i, goal, t, who);
        (self.agents.serves[i], self.agents.after[i], self.agents.missed[i]) =
            (true, self.tick, -1);
        true
    }

    /// The nearest of the dead of its village whom nobody sees to, and what the custom asks for.
    fn body_for(&self, i: usize) -> Option<(u8, usize)> {
        let a = &self.agents;
        let v = self.village_of(i)?;
        let taken = |b: usize| {
            (0..a.len()).any(|j| {
                j != i
                    && a.energy[j] > 0.0
                    && a.buries[j] == b as i32
                    && matches!(a.goal[j], BURY | BURY_IN_BEAST | CARRY_OFF)
            })
        };
        let open =
            self.unburied().filter(|&b| self.bodies.what[b] == A_PERSON && self.bodies.by[b] < 0);
        let near = open.map(|b| (self.lies_at(b), b)).filter(|&(t, _)| self.lies_in(v, t));
        let mut all: Vec<(f64, usize, usize)> =
            near.map(|(t, b)| (self.gap_to(i, t), t, b)).collect();
        all.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.2.cmp(&q.2)));
        all.into_iter()
            .filter(|n| !taken(n.2))
            .find_map(|(_, t, b)| self.custom_for(b, t).map(|goal| (goal, t)))
    }

    /// Could j do with what i brings it?
    fn can_use(&self, i: usize, goal: u8, j: usize) -> bool {
        let a = &self.agents;
        let there = a.energy[j] > 0.0
            && a.asleep[j] <= 0
            && !a.carried[j]
            && a.boat[j] < 0
            && !self.is_below(j);
        let needs = if goal == FEED {
            let room = GUT * a.mass[j] - a.gut[j];
            a.energy[j] + a.broth[j] < FEEDS_BELOW * a.cap[j]
                && room > 0.3 * GUT * a.mass[j]
                && a.age[j] >= NURSING
                && a.lunch[j] < 0.3 * LUNCH
        } else {
            a.water[j] < WATERS_BELOW * WATER_FULL && a.flask[j] < 0.3 * FLASK
        };
        // Nobody runs after those who are about to help themselves, or who wander off.
        let waits = !matches!(a.goal[j], EXPLORE | CHASE | DRIVE | RAID | ATTACK)
            && a.goal[j] != if goal == FEED { MEAL } else { WATER };
        i != j && there && needs && waits && a.village[j] == a.village[i]
    }

    /// Whom i brings food or water next: whoever needs it most for the way to them, those at work sooner, and nobody to whom another is
    /// on the way.
    fn whom_to_serve(&self, i: usize, goal: u8) -> Option<usize> {
        let a = &self.agents;
        let served = |j: usize| {
            (0..a.len()).any(|k| {
                k != i
                    && a.serves[k]
                    && a.goal[k] == goal
                    && a.goal_who[k] == a.uid[j]
                    && a.energy[k] > 0.0
            })
        };
        let worth = |j: usize| {
            let lacks = if goal == FEED {
                1.0 - (a.energy[j] + a.broth[j]) / a.cap[j]
            } else {
                1.0 - a.water[j] / WATER_FULL
            };
            let first = if self.has_craft(j) {
                WORKERS_FIRST * WORKERS_FIRST
            } else if self.is_at_work(j) {
                WORKERS_FIRST
            } else {
                1.0
            };
            // Whoever starves comes before all that.
            let first = if lacks > 1.0 - STARVES { STARVING_FIRST } else { first };
            lacks * first / (2.0 + self.apart2(i, j).sqrt())
        };
        let near = |j: &usize| self.apart2(i, *j) <= SERVES_WITHIN * SERVES_WITHIN;
        let mut all: Vec<(f64, usize)> = (0..a.len())
            .filter(near)
            .filter(|&j| a.uid[j] != a.missed[i] && self.can_use(i, goal, j))
            .map(|j| (worth(j), j))
            .collect();
        all.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        all.into_iter().map(|n| n.1).find(|&j| !served(j))
    }

    /// Whoever i is on the way to, or the next one.
    fn next_to_serve(&mut self, i: usize) -> Option<usize> {
        let goal = self.agents.goal[i];
        let now = self.goal_person(i).filter(|&j| {
            self.can_use(i, goal, j) && self.apart2(i, j) <= (1.5 * SERVES_WITHIN).powi(2)
        });
        if now.is_some() && self.tick - self.agents.after[i] > RUNS_AFTER {
            self.agents.missed[i] = self.agents.goal_who[i];
        }
        let j = match now.filter(|&j| self.agents.uid[j] != self.agents.missed[i]) {
            Some(j) => j,
            None => {
                let j = self.whom_to_serve(i, goal)?;
                self.agents.after[i] = self.tick;
                j
            }
        };
        let uid = self.agents.uid[j];
        (self.agents.goal_row[i], self.agents.goal_who[i], self.agents.meets[i]) =
            (j as i32, uid, uid);
        if self.apart2(i, j) <= SEES_THEM * SEES_THEM {
            self.agents.waits_at[j] = self.tick;
        }
        Some(j)
    }

    /// Does i stand still for a moment, because somebody comes up to it with food or water?
    pub(super) fn waits_for_them(&self, i: usize) -> bool {
        let a = &self.agents;
        self.tick - a.waits_at[i] <= 1
            && !a.serves[i]
            && !a.ordered[i]
            && a.bears[i] < 0
            && a.boat[i] < 0
            && !matches!(a.goal[i], ATTACK | RAID | ANSWER_FIRE | CHASE | COURT)
    }

    /// Food into the basket, over a fire if there is one, and round with it.
    pub(super) fn serves_food(&mut self, i: usize) -> Do {
        let a = &self.agents;
        // Who cooks eats too.
        let hungry =
            a.energy[i] + a.broth[i] < FEEDS_BELOW * a.cap[i] && a.gut[i] < 0.3 * GUT * a.mass[i];
        if hungry && a.held[i] > 0.0 && self.can(i, EAT_HELD) {
            return self.work(i, EAT_HELD);
        }
        if self.agents.seeks[i] == 0 {
            match self.fills_basket(i) {
                Some(Do::Stuck) | None if self.agents.held[i] > 0.1 => {
                    (self.agents.seeks[i], self.agents.cooked[i]) = (1, false)
                }
                None => return Do::Stuck,
                Some(next) => return next,
            }
        }
        if self.agents.seeks[i] < ON_ROUND {
            if let Some(next) = self.over_a_fire(i) {
                return next;
            }
            self.agents.seeks[i] = ON_ROUND;
            self.packs_lunch(i, i);
        }
        if self.agents.held[i] <= 0.05 {
            return Do::Done;
        }
        let Some(j) = self.next_to_serve(i) else { return Do::Done };
        self.now_does(i, CARRIES);
        if let Some(next) = self.go_to(i, j, REACH - 0.1) {
            return next;
        }
        self.work(i, GIVE)
    }

    /// As much as it can carry: out of the store if that has some to spare, or else what grows around.
    fn fills_basket(&mut self, i: usize) -> Option<Do> {
        let full = self.arms_full(i);
        if self.agents.held[i] >= 0.8 * full {
            return None;
        }
        if let Some(v) = self.village_of(i).filter(|&v| self.allowance(i, v) >= 1.0) {
            let t = self.villages.tile[v] as usize;
            if self.gap_to(i, t) <= 1.5 * SERVES_WITHIN {
                self.now_does(i, FETCHES_FOOD);
                if !self.waits_at_door(i, t) {
                    if let Some(next) = self.go(i, t) {
                        return Some(next);
                    }
                }
                let at = self.hands_at(i);
                if self.takes_food(i, self.within_reach(i, at)) {
                    return Some(Do::Act(if self.agents.load[i] > 0.0 { PUT_DOWN } else { TAKE }));
                }
            }
        }
        self.fetch_food(i, 0.8 * full, PICKS_WITHIN)
    }

    /// To the nearest fire with its basket, and there for as long as it takes.
    fn over_a_fire(&mut self, i: usize) -> Option<Do> {
        if self.fire_near(self.agents.x[i], self.agents.y[i]) {
            self.agents.seeks[i] += 1;
            if self.agents.seeks[i] > COOKS_FOR {
                self.agents.cooked[i] = true;
                return None;
            }
            self.now_does(i, WORKS);
            return Some(Do::Act(REST));
        }
        let t = self.nearest_around(self.tile(i), FIRE_WITHIN, |n| self.tiles.fire[n] > 0)?;
        self.now_does(i, CARRIES);
        self.go(i, t).filter(|next| *next != Do::Stuck)
    }

    /// Water onto its yoke, and round with it.
    pub(super) fn serves_water(&mut self, i: usize) -> Do {
        let low = self.agents.yoke[i] < TOO_LITTLE
            || self.agents.seeks[i] == 0 && self.agents.yoke[i] < YOKE - 1.0;
        if low {
            self.agents.seeks[i] = 0;
            let here = self.tile(i);
            if self.drinks_from(i, here).is_some() {
                if self.agents.water[i] < 0.9 * WATER_FULL {
                    return self.work(i, DRINK_UP);
                }
                return self.work(i, TAKE);
            }
            let shore = usize::try_from(self.agents.fills_at[i])
                .ok()
                .filter(|&n| self.drinks_from(i, n).is_some());
            let at = self.goal_person(i).map_or(here, |j| self.tile(j));
            let shore =
                shore.or_else(|| self.water_near(i, at)).or_else(|| self.water_near(i, here));
            self.agents.fills_at[i] = shore.map_or(-1, |n| n as i32);
            return shore.and_then(|n| self.go(i, n)).unwrap_or(Do::Stuck);
        }
        self.agents.seeks[i] = ON_ROUND;
        let Some(j) = self.next_to_serve(i) else { return Do::Done };
        self.now_does(i, CARRIES);
        if let Some(next) = self.go_to(i, j, REACH - 0.1) {
            return next;
        }
        self.work(i, GIVE)
    }

    /// Does i fill its pails where it stands?
    pub(crate) fn fills_yoke(&self, i: usize) -> bool {
        let a = &self.agents;
        a.serves[i]
            && a.goal[i] == BRING_WATER
            && a.yoke[i] < YOKE - 1.0
            && self.drinks_from(i, self.tile(i)).is_some()
    }

    pub(crate) fn fill_yoke(&mut self, i: usize) -> f64 {
        let Some(pool) = self.drinks_from(i, self.tile(i)) else { return 0.0 };
        let some = RUNS_IN.min(YOKE - self.agents.yoke[i]);
        self.draw(pool, some);
        self.agents.yoke[i] += some;
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Does i stand by somebody whom it brings water?
    pub(crate) fn pours_for_others(&self, i: usize) -> bool {
        let a = &self.agents;
        let by = |j: usize| self.apart2(i, j) < REACH * REACH;
        a.serves[i]
            && a.goal[i] == BRING_WATER
            && a.yoke[i] > 0.0
            && self.goal_person(i).is_some_and(by)
    }

    pub(crate) fn give_water(&mut self, i: usize) {
        let Some(j) = self.goal_person(i) else { return };
        let some = (WATER_FULL - self.agents.water[j]).min(self.agents.yoke[i]);
        let dry = (1.0 - self.agents.water[j] / WATER_FULL) as f32;
        let along = (FLASK - self.agents.flask[j]).min(self.agents.yoke[i] - some).max(0.0);
        self.agents.water[j] += some;
        self.agents.flask[j] += along;
        self.agents.yoke[i] -= some + along;
        self.good_turn(i, j, LIKES_FOOD * dry);
        self.agents.worked[i] = true;
    }

    /// So much of this food, of what i brings, j has use for.
    pub(crate) fn has_use_for(&self, j: usize, food: Food) -> f64 {
        let a = &self.agents;
        ((a.cap[j] - a.energy[j] - a.broth[j])
            / (PLANT_ENERGY * richness(food.look) * (1.0 + COOKED)))
            .max(0.02)
    }

    /// A tick at it makes one better at it, and keeps it one's trade.
    pub(super) fn practise_service(&mut self, i: usize) {
        if let Some(trade) = self.service_of(i) {
            self.practise(i, trade);
        }
    }
}
