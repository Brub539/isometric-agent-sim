//! Healers. A village that has opened that way sends somebody to whoever is badly ill or poisoned, as it sends its miners: the same ones
//! again, those who have had the illness and are safe from it first. What they do keeps off part of the harm for a while and helps
//! poison out of the body, the more the better they know the trade, and more with herbs. While nobody needs them they fetch those.
//! They are not proof against what they treat.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Is i on its round as a healer?
    pub fn is_healing(&self, i: usize) -> bool {
        self.healers && self.agents.sent[i] && self.agents.goal[i] == VISIT && self.trade(i) == Some(HEALCRAFT)
    }

    /// Where the wounds of j are heading if nobody does anything: 1 kills.
    pub fn danger(&self, j: usize) -> f64 {
        let a = &self.agents;
        let ill = a.sick[j] as f64 * SICK_HARM * (1.0 - 0.8 * a.genes[j][RESISTANCE]) * a.fever[j] * (a.sick[j] > 0) as u8 as f64;
        a.hurt[j] + ill + POISON_HARM * a.poison[j].powi(2) / (2.0 * POISON_OUT)
    }

    /// For how many ticks j lives on, as it is now.
    fn lasts(&self, j: usize) -> f64 {
        let a = &self.agents;
        let ill = if a.sick[j] > 0 { SICK_HARM * (1.0 - 0.8 * a.genes[j][RESISTANCE]) * a.fever[j] } else { 0.0 };
        (1.0 - a.hurt[j]) / (ill + POISON_HARM * a.poison[j].powi(2)).max(1e-9)
    }

    /// Is j ill or poisoned enough for a healer, and not looked after already?
    pub fn needs_healer(&self, j: usize) -> bool {
        let a = &self.agents;
        a.energy[j] > 0.0 && (a.sick[j] > COMES_AGAIN || a.poison[j] > 0.3) && self.tick >= a.cared_until[j] - COMES_AGAIN && self.danger(j) >= WORTH_A_CALL
    }

    /// Healers that village v has a use for.
    pub fn healers_wanted(&self, v: usize) -> usize {
        let grown = self.villages.grown[v].max(0) as usize;
        if grown < FEWEST_TO_HEAL { 0 } else { grown.div_ceil(self.healer_for) }
    }

    /// Village v sends its healers to those who are worst off, and for herbs when nobody is.
    pub fn send_healers(&mut self, v: usize) {
        if !self.healers || !self.has_way(v, HEALER_WAY) || self.light() < 0.1 {
            return;
        }
        let a = &self.agents;
        let ours: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32).collect();
        let has = |i: usize| self.trade(i) == Some(HEALCRAFT);
        let full = |i: usize| (a.energy[i] + a.broth[i]) / a.cap[i];
        let fit = |i: usize| {
            let busy = a.sent[i] || a.ordered[i] || a.job[i] >= 0 || a.asleep[i] > 0 || matches!(a.goal[i], ATTACK | RAID | FEED | WATER | MEAL | COLLECT | BURY | BURY_IN_BEAST | CARRY_OFF);
            let well = full(i) >= CALLED_WORKS_FROM && a.water[i] >= 0.5 * WATER_FULL && a.hurt[i] < 0.3 && a.sick[i] <= 0 && self.weary(i) < 0.8;
            a.age[i] >= ADULT && !busy && well && a.below[i] < 0 && !(a.failed[i] == VISIT && self.tick < a.failed_until[i])
        };
        // Nobody near is asked whose they are, as long as no other village looks after them.
        let store = self.villages.tile[v] as usize;
        let close = |j: usize| a.village[j] == v as i32 || a.village[j] < 0 && self.gap_to(j, store) <= HEALS_WITHIN;
        let mut sick: Vec<(f64, usize)> = (0..a.len()).filter(|&j| self.needs_healer(j) && close(j) && a.below[j] < 0).map(|j| (self.danger(j), j)).collect();
        let seen_to = |j: usize| ours.iter().any(|&i| self.is_healing(i) && self.goal_person(i) == Some(j));
        sick.retain(|&(_, j)| !seen_to(j));
        let have = ours.iter().filter(|&&i| has(i)).count();
        let mut free: Vec<usize> = ours.iter().copied().filter(|&i| has(i) && fit(i)).collect();
        let first = have == 0 && sick.is_empty();
        if have < self.healers_wanted(v) && (first || !sick.is_empty()) {
            // Somebody takes it up who has a gift for it, no small children and no other trade, best of all safe from what goes round.
            let new = |i: usize| fit(i) && matches!(self.trade(i), None | Some(FIELDWORK | HUNTING)) && a.children[i] < 2 && a.pregnant[i] <= 0 && !self.reaps(i);
            let good = |i: usize| a.practice[i][HEALCRAFT] + 0.3 * a.gift[i][HEALCRAFT] + 0.5 * (a.immune[i] > 0) as u8 as f64;
            if let Some(i) = ours.iter().copied().filter(|&i| new(i)).max_by(|&p, &q| good(p).total_cmp(&good(q)).then(q.cmp(&p))) {
                free.push(i);
                if first {
                    // One is there before anybody falls ill.
                    self.take_up_trade(i, HEALCRAFT);
                }
            }
        }
        // Bare hands do half as much: whoever has no herbs left fetches some first, if they grow close by.
        for i in std::mem::take(&mut free) {
            let t = (self.agents.herbs[i] < 1.0 && self.light() > 0.3).then(|| self.nearest_around(self.tile(i), HERBS_CLOSE, |n| self.has_herbs(n))).flatten();
            match t {
                Some(t) => self.goes_as_healer(i, t, None),
                None => free.push(i),
            }
        }
        // Those who would die of it first, and of those the nearest; nobody sets out for whom it would come too late.
        sick.retain(|&(_, j)| !free.contains(&j));
        while !sick.is_empty() && !free.is_empty() {
            let pairs = (0..free.len()).flat_map(|f| (0..sick.len()).map(move |s| (f, s)));
            let all = pairs.filter_map(|(f, s)| {
                let way = self.apart2(free[f], sick[s].1).sqrt();
                (self.lasts(sick[s].1) > TICKS_A_TILE / self.walks_at * way + TREATS_FOR).then_some((sick[s].0 < 1.0, way, f, s))
            });
            let Some((_, _, f, s)) = all.min_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)).then((p.2, p.3).cmp(&(q.2, q.3)))) else { break };
            let (i, (_, j)) = (free.swap_remove(f), sick.swap_remove(s));
            self.goes_as_healer(i, self.tile(j), Some(j));
        }
        for i in free {
            // Herbs at each home help at night too, and before a healer has come.
            if self.has_way(v, HERBS_WAY) && self.agents.herbs[i] > HERBS_CARRIED / 2.0 && self.trade(i) == Some(HEALCRAFT) {
                if let Some(t) = self.lacks_herbs(i, v) {
                    self.goes_as_healer(i, t, None);
                    continue;
                }
            }
            if self.agents.herbs[i] < HERBS_CARRIED / 2.0 && self.trade(i) == Some(HEALCRAFT) && self.light() > 0.3 {
                if let Some(t) = self.nearest_around(self.tile(i), HERBS_FROM, |n| self.has_herbs(n)) {
                    self.goes_as_healer(i, t, None);
                }
            }
        }
    }

    fn goes_as_healer(&mut self, i: usize, t: usize, who: Option<usize>) {
        if self.trade(i) != Some(HEALCRAFT) {
            self.take_up_trade(i, HEALCRAFT);
        }
        self.begin_goal(i, VISIT, t, who);
        (self.agents.sent[i], self.agents.beside[i]) = (true, 0);
        self.settle_mind(i, DONE);
    }

    /// The nearest home of village v that has used up most of its herbs, and that nobody is on the way to.
    fn lacks_herbs(&self, i: usize, v: usize) -> Option<usize> {
        let (a, t) = (&self.agents, self.tile(i));
        let taken = |n: i32| (0..a.len()).any(|j| j != i && a.goal_at[j] == n && self.is_healing(j));
        let lacks = (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.village[j] == v as i32).filter_map(|j| {
            let n = usize::try_from(a.home[j]).ok()?;
            let h = self.home_on(n).filter(|&h| self.homes.strength[h] >= WINDBREAK && self.homes.herbs[h] < 1.0)?;
            Some(self.homes.tile[h] as usize)
        });
        lacks.filter(|&n| !taken(n as i32)).min_by_key(|&n| (self.apart(t, n), n))
    }

    /// i leaves some of its herbs at home h.
    pub(crate) fn leaves_herbs(&mut self, i: usize, h: usize) {
        let some = (HERBS_AT_HOME - self.homes.herbs[h]).min(self.agents.herbs[i]).max(0.0);
        self.homes.herbs[h] += some;
        self.agents.herbs[i] -= some;
        self.agents.worked[i] = true;
        if let Some(v) = self.village_of(i) {
            self.villages.learnt[v][VISIT as usize] += 1.0;
        }
    }

    /// Whoever is badly off at home takes of the herbs there, or is given some by somebody who is awake.
    fn takes_at_home(&mut self, j: usize) {
        let Some(h) = usize::try_from(self.agents.home[j]).ok().and_then(|t| self.home_on(t)).filter(|&h| self.homes.herbs[h] >= 1.0) else { return };
        let at = self.homes.tile[h] as usize;
        let here = |k: usize| self.agents.energy[k] > 0.0 && self.agents.asleep[k] <= 0 && self.agents.age[k] >= HIRED_FROM && self.agents.home[k] == self.agents.home[j] && self.gap_to(k, at) <= KETTLE_REACH as f64;
        if self.gap_to(j, at) > KETTLE_REACH as f64 || !self.needs_healer(j) || !(0..self.agents.len()).any(here) {
            return;
        }
        self.homes.herbs[h] -= 1.0;
        (self.agents.cared[j], self.agents.cared_until[j]) = (TAKEN_AT_HOME, self.tick + TREATED_FOR);
    }

    /// Does a wild plant with healing leaves grow on tile t?
    fn has_herbs(&self, t: usize) -> bool {
        usize::try_from(self.tiles.plant_at[t]).is_ok_and(|f| {
            let seed = self.seed_of(f);
            seed.bitter >= HERB_BITTER && seed.toxin <= HERB_HARMLESS && self.food_on(f) > 2.0 * A_DOSE && !self.is_field(t)
        })
    }

    /// i picks for a tick. False if nothing grows here any more.
    pub(crate) fn takes_herbs(&mut self, i: usize, t: usize) -> bool {
        if !self.has_herbs(t) {
            return false;
        }
        let f = self.tiles.plant_at[t] as usize;
        self.pick(f, HERBS_A_TICK * A_DOSE);
        self.mark(t);
        self.agents.herbs[i] = (self.agents.herbs[i] + HERBS_A_TICK).min(HERBS_CARRIED);
        self.practise(i, HEALCRAFT);
        self.agents.worked[i] = true;
        true
    }

    /// Once a tick: who is done with whom it was treating.
    pub fn run_healers(&mut self) {
        if !self.healers {
            return;
        }
        for j in 0..self.agents.len() {
            if (self.agents.sick[j] > 0 || self.agents.poison[j] > 0.3) && self.agents.energy[j] > 0.0 {
                self.takes_at_home(j);
            }
        }
        for i in 0..self.agents.len() {
            if self.agents.beside[i] <= 0 {
                continue;
            }
            if !self.is_healing(i) {
                self.agents.beside[i] = 0;
            } else if self.agents.beside[i] as f64 * self.pace_at(i, HEALCRAFT) >= TREATS_FOR {
                if let Some(j) = self.goal_person(i) {
                    let mut who: Vec<(bool, f64, usize)> = vec![];
                    self.each_near(i, TREATS_AROUND, |k| who.push((k != j, -self.danger(k), k)));
                    who.retain(|&(_, _, k)| self.needs_healer(k) && !self.walled(self.tile(i), self.tile(k)));
                    who.sort_by(|p, q| (p.0, p.2).cmp(&(q.0, q.2)).then(p.1.total_cmp(&q.1)));
                    for (_, _, k) in who.into_iter().take(TREATS_AT_ONCE) {
                        self.has_treated(i, k);
                    }
                }
                self.agents.beside[i] = 0;
            }
        }
    }

    /// i has done for j what it can. Where its village keeps herbs at home it leaves some there too.
    fn has_treated(&mut self, i: usize, j: usize) {
        let home = usize::try_from(self.agents.home[j]).ok().and_then(|t| self.home_on(t));
        let keeps = self.village_of(i).is_some_and(|v| self.has_way(v, HERBS_WAY));
        if let Some(h) = home.filter(|&h| keeps && self.agents.herbs[i] >= 2.0 && self.gap_to(i, self.homes.tile[h] as usize) <= KETTLE_REACH as f64) {
            self.agents.herbs[i] -= 1.0; // the one for j
            self.leaves_herbs(i, h);
            self.agents.herbs[i] += 1.0;
        }
        let helps = between(CARE_HELPS, self.knack(i, HEALCRAFT));
        let a = &mut self.agents;
        let helps = if a.herbs[i] >= 1.0 {
            a.herbs[i] -= 1.0;
            helps
        } else {
            WITHOUT_HERBS * helps
        };
        (a.cared[j], a.cared_until[j]) = (helps, self.tick + TREATED_FOR);
        a.credit[i] += A_CURE_PAYS;
        self.good_turn(i, j, LIKES_ITS_HEALER);
        self.note(Kind::Treated, self.agents.uid[i], self.agents.uid[j], self.tile(j));
        if let Some(v) = self.village_of(i).filter(|_| self.has_planners) {
            let times = &mut self.villages.learnt[v][VISIT as usize];
            self.villages.lore[v] += 1.0 / (1.0 + *times as f64 / TEACHES_HALF_AFTER);
            *times += 1.0;
        }
    }
}
