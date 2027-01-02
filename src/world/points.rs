//! What a village can afford. Its knowledge is used up by what it opens, and it can have only so many steps, more the further it has
//! grown. So its head planner has to think: open something now, or save for a step that lies deeper. The patient look further ahead,
//! the bold take what they can have, the careful keep something back, and nobody saves while a great trouble is at the door.
//! What there is, its prices and places stand in constants/planners.rs. How much each step is worth to somebody is in judge.rs.

use super::judge::*;
use crate::constants::*;
use crate::simulation::World;

/// What a planner has in mind: the step that it wants in the end, what it opens now for that, what it is worth to it, and the trouble.
#[derive(Clone, Copy, Debug)]
pub struct InMind {
    pub wants: usize,
    pub buys: Option<usize>,
    pub gives_up: Option<usize>,
    pub worth: f64,
    pub trouble: usize,
    pub presses: bool,
}

impl World {
    /// Do villages pay for what they open?
    pub fn pays_for_steps(&self) -> bool {
        self.has_planners && self.points && self.locks
    }

    /// Knowledge that village v has in hand.
    pub fn points_of(&self, v: usize) -> f64 {
        self.villages.lore[v] - self.villages.spent[v]
    }

    /// What step k costs village v. The first that it chooses is free.
    pub fn price_of(&self, v: usize, k: usize) -> f64 {
        if self.villages.chose[v] == 0 || OPENINGS[k].makes.is_some() {
            0.0
        } else {
            PRICES[OPENINGS[k].level - 1]
        }
    }

    /// The steps that village v has chosen and that take one of its places. What all have from the start takes none.
    fn steps_in_place(&self, v: usize) -> impl Iterator<Item = usize> + '_ {
        (0..N_OPENINGS).filter(move |&k| !OPENINGS[k].free && OPENINGS[k].makes.is_none() && self.villages.ways[v] >> k & 1 == 1)
    }

    /// How many steps village v can have, and how many it has.
    pub fn places_of(&self, v: usize) -> (usize, usize) {
        let has = self.steps_in_place(v).count();
        let most = if self.any_steps { N_OPENINGS } else { self.villages.places[v].max(STEPS_AT_MOST[0] as i32) as usize };
        (most, has)
    }

    /// Has village v something that works already, and no hall, which gives room for more?
    pub(super) fn wants_more_places(&self, v: usize) -> bool {
        self.pays_for_steps() && self.villages.plan[v] < 0 && self.places_of(v).1 > 0
    }

    /// The most steps that village v could have by what stands of its center.
    pub(super) fn places_by_center(&self, v: usize) -> usize {
        let small = (self.villages.stage[v] > 0) as usize;
        let rooms = |h: usize| self.center_at(h).map_or(0, |c| c.stands().filter(|p| p.kind != HALL).count());
        let by = match self.hall_of(v) {
            Some(h) if self.has_centers => 2 + rooms(h),
            _ if self.has_centers => small,
            _ => self.villages.stage[v].max(0) as usize,
        };
        STEPS_AT_MOST[by.min(STEPS_AT_MOST.len() - 1)]
    }

    /// Rooms beside its hall that village v lacks for its next stage.
    pub fn rooms_short(&self, v: usize) -> usize {
        let hall = self.hall_of(v).is_none() as i32;
        if self.by_stages() { self.lacks_for_next(v).map_or(0, |l| (l.rooms - hall).max(0) as usize) } else { 0 }
    }

    /// Is something with these clans for village v? For a camp is what all can have.
    pub fn is_for_clan(&self, v: usize, clans: u8) -> bool {
        usize::try_from(self.villages.clan[v]).map_or(clans == ALL_CLANS, |c| clans >> c & 1 == 1)
    }

    /// The steps that village v could come to at its stage, whether or not it can pay for them yet.
    fn steps_left(&self, v: usize) -> Vec<usize> {
        let mut left = self.ways_left(v);
        left.retain(|&k| {
            let way = &OPENINGS[k];
            let gone = |&k: &usize| self.villages.in_vain[v] >> k & 1 == 1;
            let room = || self.hall_of(v).is_some_and(|h| self.part_fits(h, way.part.unwrap()).is_some());
            self.opens_way(v, k)
                && if way.makes.is_some() { self.villages.clan[v] < 0 } else { self.is_for_clan(v, way.clans) }
                && !self.comes_before(v, k).iter().any(gone)
                // What lies under another part gets its room with that.
                && (way.part.is_none() || !way.after.is_empty() && self.hall_of(v).is_some() || self.has_centers && room())
                && (k != STONE_HALL_WAY || self.hall_of(v).is_some())
        });
        left
    }

    /// What has to be opened before step k, the first first, as far as village v lacks it.
    pub fn comes_before(&self, v: usize, k: usize) -> Vec<usize> {
        let mut all = vec![];
        for &j in OPENINGS[k].after {
            if self.villages.ways[v] >> j & 1 == 0 {
                all.extend(self.comes_before(v, j));
                all.push(j);
            }
        }
        all
    }

    /// What the head planner i of village v has in mind, seen as this much of a person, with the advice of the others or without.
    pub fn has_in_mind(&self, i: usize, v: usize, who: Person, heeds: bool) -> Option<InMind> {
        let left = self.steps_left(v);
        let own = self.judges(i, v, &left, who);
        let all = if heeds { self.advised(i, v, &own, who) } else { own };
        let a = &self.agents;
        let traits = self.heads_like.unwrap_or([a.bold[i], a.patient[i], a.careful[i]]);
        // From -1 for none of it to 1.
        let trait_of = |n: usize| if who[n] { 2.0 * traits[n] - 1.0 } else { 0.0 };
        let ahead = LOOKS_AHEAD * (1.5 * trait_of(1) - 0.7 * trait_of(0)).exp();
        let keeps = KEEPS_BACK * trait_of(2).max(0.0);
        let (have, old) = (self.points_of(v), (self.tick - self.villages.since[v]).max(DAY / 2));
        let gains = (self.villages.lore[v] / old as f64).max(1e-3);
        let (places, has) = self.places_of(v);
        let free = self.villages.chose[v] == 0;
        let price = |k: usize| if OPENINGS[k].makes.is_some() { 0.0 } else { PRICES[OPENINGS[k].level - 1] };
        let can = |k: usize| free || price(k) == 0.0 || have - price(k) >= keeps;
        let in_mind = |wants, buys, worth, trouble| InMind { wants, buys, gives_up: None, worth, trouble, presses: false };
        let mut best: Option<(f64, InMind)> = None;
        // A village that fills its last places with something else would never have the rooms that its next stage asks for.
        // The same goes for more places: only rooms bring those.
        let more = self.has_centers && !self.any_steps && places < STEPS_AT_MOST[STEPS_AT_MOST.len() - 1] && self.hall_of(v).is_some();
        let short = self.rooms_short(v).max(more as usize);
        let grows = self.lacks_for_next(v).is_some_and(|l| l.grown == 0);
        for &(k, worth, trouble) in &all {
            let before = self.comes_before(v, k);
            let rooms = before.iter().chain([&k]).filter(|&&j| OPENINGS[j].part.is_some()).count();
            let left = places.saturating_sub(has + before.len() + 1);
            let center = OPENINGS[k].makes.is_some();
            if worth < WORTH_A_PLAN || !center && (has + before.len() + 1 > places || left + rooms < short) {
                continue;
            }
            let worth = worth * if grows && short > 0 && rooms > 0 { LETS_IT_GROW } else { 1.0 };
            let first = before.first().copied().unwrap_or(k);
            let cost = price(k) + before.iter().map(|&j| price(j)).sum::<f64>() + keeps - if free { price(first) } else { 0.0 };
            let value = worth * (-((cost - have).max(0.0) / gains) / ahead).exp();
            if best.is_none_or(|b| value > b.0) {
                best = Some((value, in_mind(k, Some(first).filter(|&j| can(j)), worth, trouble)));
            }
        }
        let Some((_, best)) = best else { return self.would_swap(v, &all, i, who, have - keeps) };
        if best.buys.is_some() {
            return Some(best);
        }
        // Hunger, robbers and fire don't wait.
        let seen = self.troubles_weighed(i, v);
        let now = all
            .iter()
            .filter(|&&(k, worth, c)| {
                worth >= WORTH_A_PLAN
                    && matches!(c, T_HUNGER | T_EMPTY | T_ROBBERS | T_FIRES)
                    && seen[c] >= PRESSES
                    && self.comes_before(v, k).is_empty()
                    && has < places
                    && have >= price(k)
            })
            .max_by(|p, q| p.1.total_cmp(&q.1).then(q.0.cmp(&p.0)));
        Some(now.map_or(best, |&(k, worth, c)| InMind { presses: true, ..in_mind(k, Some(k), worth, c) }))
    }

    /// Once all places are taken a village can still give up a step for a far better one, and pays twice for that.
    fn would_swap(&self, v: usize, all: &[(usize, f64, usize)], i: usize, who: Person, have: f64) -> Option<InMind> {
        let has: Vec<usize> = self.steps_in_place(v).collect();
        if has.len() < self.places_of(v).0 {
            return None;
        }
        let last = |&k: &usize| !has.iter().any(|&j| OPENINGS[j].after.contains(&k));
        let ends: Vec<usize> = has.iter().copied().filter(last).collect();
        let worst = self.judges(i, v, &ends, who).into_iter().min_by(|p, q| p.1.total_cmp(&q.1).then(p.0.cmp(&q.0)))?;
        let &(k, worth, trouble) = all
            .iter()
            .filter(|c| self.comes_before(v, c.0).is_empty() && !OPENINGS[c.0].after.contains(&worst.0))
            .max_by(|p, q| p.1.total_cmp(&q.1).then(q.0.cmp(&p.0)))?;
        let cost = SWAPS_AT * PRICES[OPENINGS[k].level - 1];
        (worth >= WORTH_A_PLAN && worth > WORTH_A_SWAP * worst.1).then_some(InMind {
            wants: k,
            buys: Some(k).filter(|_| have >= cost),
            gives_up: Some(worst.0),
            worth,
            trouble,
            presses: false,
        })
    }

    /// The same with what made the difference to it, as the three numbers of `villages.why`.
    pub fn makes_up_its_mind(&self, i: usize, v: usize) -> Option<(InMind, [i32; 3])> {
        let who = if self.by_person { WHOLE_PERSON } else { ANYBODY };
        let mind = self.has_in_mind(i, v, who, true)?;
        let same = |who: Person, heeds: bool| {
            self.has_in_mind(i, v, who, heeds).is_some_and(|m| (m.wants, m.buys) == (mind.wants, mind.buys))
        };
        let traits = [self.agents.bold[i], self.agents.patient[i], self.agents.careful[i]];
        let without = |n: usize| {
            let mut who = WHOLE_PERSON;
            who[n] = false;
            !same(who, true)
        };
        let made = if mind.presses {
            BY_PRESSING
        } else if !same(who, false) {
            BY_ADVICE
        } else if self.by_person && !same(ANYBODY, true) {
            let less = |n: usize| if traits.get(n).is_some_and(|&t| t < 0.5) { LESS } else { 0 };
            (0..5).find(|&n| without(n)).map_or(BY_NEED, |n| n as i32 + BY_BOLDNESS + less(n))
        } else {
            BY_NEED
        };
        Some((mind, [mind.trouble as i32, made, self.agents.uid[i]]))
    }

    /// Village v pays for step k, in place of `gives_up` if it has to.
    pub(super) fn pays_for(&mut self, v: usize, k: usize, gives_up: Option<usize>) {
        let price = self.price_of(v, k) * if gives_up.is_some() { SWAPS_AT } else { 1.0 };
        self.villages.spent[v] += price;
        if let Some(clan) = OPENINGS[k].makes {
            self.villages.clan[v] = clan as i32;
            // The first step that it chooses after that is still free.
            self.villages.chose[v] -= 1;
        }
        if let Some(j) = gives_up {
            self.villages.ways[v] &= !(1 << j);
        }
    }

    /// The part of its center that village v has opened and that doesn't stand: that of its plan first.
    pub(super) fn part_to_add(&self, v: usize) -> Option<u8> {
        let plan = usize::try_from(self.villages.plan[v]).ok();
        let open = (0..N_OPENINGS).filter(|&k| self.villages.ways[v] >> k & 1 == 1);
        plan.into_iter().chain(open).filter_map(|k| OPENINGS[k].part).find(|&part| !self.has_part(v, part))
    }

    /// Is step k something that has to be put up?
    pub(super) fn is_built(&self, k: usize) -> bool {
        k == STONE_HALL_WAY || OPENINGS[k].part.is_some() || !OPENINGS[k].cores.is_empty()
    }

    /// Ticks that village v gives its plan: twice as many once something of it stands.
    pub(super) fn plan_lasts(&self, v: usize, k: usize) -> i32 {
        let begun = OPENINGS[k].cores.iter().any(|&c| self.core_of(v, c).is_some())
            || (OPENINGS[k].part.is_some() || k == STONE_HALL_WAY)
                && self.hall_of(v).is_some_and(|h| self.begun_part(h).is_some() || self.turning_part(h).is_some());
        PLAN_LASTS * if self.pays_for_steps() && begun { 2 } else { 1 }
    }

    /// Does any wall of the center of village v stand in stone?
    pub(super) fn has_stone_hall(&self, v: usize) -> bool {
        self.center(v).is_some_and(|c| c.parts.iter().any(|p| p.made == OF_STONE))
    }
}
