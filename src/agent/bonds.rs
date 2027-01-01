//! A master and a helper. Whoever goes along for a while with somebody who is better at a trade, or is at the same work
//! beside them, becomes their helper, if neither dislikes the other: it learns faster, may go in and eat at the master's, and the master works faster with
//! a hand more. It is over when there is nothing more to learn, when they no longer work together, when they fall out,
//! or when the master dies, and then the helper takes over. Nobody is told to begin or to stay.

use crate::constants::*;
use crate::world::council::trade_of;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// The trade that i is good at: its own, or the one that it left and is still best at.
    pub fn trade_of(&self, i: usize) -> Option<usize> {
        let skill = &self.agents.practice[i];
        if let Some(own) = self.trade(i).filter(|&own| skill[own] >= SKILLED) {
            return Some(own);
        }
        let best = (0..TRADES).max_by(|&a, &b| skill[a].total_cmp(&skill[b]).then(b.cmp(&a)))?;
        (skill[best] >= SKILLED).then_some(best)
    }

    /// The row of i's master.
    pub fn master_of(&self, i: usize) -> Option<usize> {
        let (a, uid) = (&self.agents, self.agents.master[i]);
        let row = usize::try_from(a.master_row[i]).ok().filter(|_| uid >= 0)?;
        (a.uid[row] == uid && a.energy[row] > 0.0).then_some(row)
    }

    pub fn helpers_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let a = &self.agents;
        (0..a.len()).filter(move |&j| a.master[j] == a.uid[i] && a.energy[j] > 0.0)
    }

    /// Could i learn anything of this trade from j?
    pub fn could_teach(&self, j: usize, i: usize, trade: usize) -> bool {
        let skill = &self.agents.practice;
        skill[j][trade] >= SKILLED && skill[j][trade] >= skill[i][trade] + BETTER
    }

    /// Is j at a craft that i can't do a part of, but could hand things for and learn from?
    pub fn may_hand(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        let craft = matches!(a.goal[j], COOPER | SMITH | TOOL | SPEAR_MAKING | BOW_MAKING);
        self.trades
            && craft
            && a.asleep[j] <= 0
            && trade_of(a.goal[j]).is_some_and(|t| self.could_teach(j, i, t))
    }

    /// May i go into home h and eat there, because its master lives there?
    pub fn boards_at(&self, i: usize, h: usize) -> bool {
        self.agents.master[i] >= 0
            && self.master_of(i).is_some_and(|m| self.agents.home[m] == self.homes.tile[h] as i32)
    }

    /// Who is at the same trade beside i, and so much better that i learns by looking: its master, or the best of those
    /// whom it knows.
    fn works_beside(&self, i: usize) -> Option<usize> {
        let trade = trade_of(self.agents.goal[i]).filter(|_| self.trades)?;
        let mine = self.master_of(i);
        let mut best = (0.0, None);
        self.each_near(i, TEACHES_FROM, |j| {
            let a = &self.agents;
            let same = a.asleep[j] <= 0 && trade_of(a.goal[j]) == Some(trade);
            if !same
                || mine.is_some_and(|m| m != j)
                || mine.is_none() && !(self.could_teach(j, i, trade) && self.knows(i, j) >= KNOWN)
            {
                return;
            }
            if best.1.is_none() || a.practice[j][trade] > best.0 {
                best = (a.practice[j][trade], Some(j));
            }
        });
        best.1
    }

    fn within_teaching(&self, i: usize, j: usize) -> bool {
        self.apart2(i, j) <= TEACHES_FROM * TEACHES_FROM && self.agents.asleep[j] <= 0
    }

    /// Does i learn this trade beside its master now?
    pub fn is_taught(&self, i: usize, trade: usize) -> bool {
        self.agents.learns[i] == trade as i32
            && self.master_of(i).is_some_and(|m| self.within_teaching(i, m))
    }

    /// How much faster i works for the hands of its helpers.
    pub fn with_a_hand(&self, i: usize) -> f64 {
        if !self.trades {
            return 1.0;
        }
        let mut hand = false;
        self.each_near(i, TEACHES_FROM, |j| {
            let a = &self.agents;
            hand |= a.master[j] == a.uid[i]
                && (a.helps[j] == a.uid[i] || a.goal_at[j] == a.goal_at[i])
                && a.asleep[j] <= 0;
        });
        1.0 + if hand { HELPING_HAND } else { 0.0 }
    }

    /// Once in a while: who goes along with whom, who learns from it, and what is over.
    pub(crate) fn keep_ties(&mut self) {
        let every = self.every(TALK_EVERY);
        if self.tick % every != 0 {
            return;
        }
        let ticks = every as f64;
        let much = (ticks / TALK_EVERY as f64) as f32;
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 {
                continue;
            }
            if self.agents.master[i] >= 0 {
                self.check_tie(i);
            }
            if self.agents.asleep[i] > 0 {
                continue;
            }
            let along = self.helped(i).filter(|&j| self.within_teaching(i, j));
            let Some(j) = along.or_else(|| self.works_beside(i)) else { continue };
            let Some(trade) = trade_of(self.agents.goal[j]) else { continue };
            self.thank(j, i, much * LIKES_HELP);
            self.thank(i, j, 0.5 * much * LIKES_HELP);
            if !self.trades {
                continue;
            }
            let mine = self.master_of(i);
            if mine == Some(j) {
                self.agents.together_at[i] = self.tick;
                self.thank(i, j, much * LIKES_HELP);
                let only_hands = self.agents.goal[i] == VISIT;
                if only_hands && self.agents.learns[i] == trade as i32 {
                    let skill = &mut self.agents.practice[i][trade];
                    *skill += ticks * BY_HANDING * (1.0 - *skill) / TRADE_IN;
                }
            } else if mine.is_none() {
                self.try_out(i, j, trade, ticks);
            }
        }
    }

    /// i has gone along with j for so many ticks more.
    fn try_out(&mut self, i: usize, j: usize, trade: usize, ticks: f64) {
        let uid = self.agents.uid[j];
        if self.agents.age[i] < crate::goals::offers::WORKS_FROM
            || self.agents.master[j] == self.agents.uid[i]
            || !self.could_teach(j, i, trade)
        {
            return;
        }
        if self.agents.tries[i] != uid {
            (self.agents.tries[i], self.agents.tried_for[i]) = (uid, 0.0);
        }
        self.agents.tried_for[i] += ticks;
        let gets_on = !self.standing || self.likes(i, j) >= 0.0 && self.likes(j, i) >= 0.0;
        if self.agents.tried_for[i] < TRIAL || !gets_on || self.helpers_of(j).count() >= HELPERS {
            return;
        }
        let a = &mut self.agents;
        (a.master[i], a.master_row[i], a.learns[i]) = (uid, j as i32, trade as i32);
        (a.together_at[i], a.tries[i], a.tried_for[i]) = (self.tick, -1, 0.0);
        self.take_up_trade(i, trade);
        self.note(Kind::Bound, self.agents.uid[i], uid, self.tile(i));
    }

    /// Is it over between i and its master?
    fn check_tie(&mut self, i: usize) {
        let Some(m) = self.master_of(i) else { return self.untie(i, Kind::Parted) };
        let trade = self.agents.learns[i].max(0) as usize;
        let (mine, theirs) = (self.agents.practice[i][trade], self.agents.practice[m][trade]);
        if mine >= SKILLED && (mine >= MASTER || mine >= theirs) {
            self.untie(i, Kind::Learnt);
        } else if self.tick - self.agents.together_at[i] > APART_FOR
            || self.standing && self.likes(i, m).min(self.likes(m, i)) < 0.0
        {
            self.untie(i, Kind::Parted);
        }
    }

    fn untie(&mut self, i: usize, how: Kind) {
        self.note(how, self.agents.uid[i], self.agents.master[i], self.tile(i));
        let a = &mut self.agents;
        (a.master[i], a.master_row[i], a.learns[i]) = (-1, -1, -1);
    }

    /// i dies. Its best helper gets the edge of its tool, and some of what people thought of it.
    pub(crate) fn leave_craft(&mut self, i: usize) {
        if !self.trades {
            return;
        }
        let skill = |j: usize| self.agents.practice[j][self.agents.learns[j].max(0) as usize];
        let helpers: Vec<usize> = self.helpers_of(i).collect();
        let Some(&heir) = helpers.iter().max_by(|&&a, &&b| skill(a).total_cmp(&skill(b))) else {
            return;
        };
        let worth = |k: usize| self.agents.tool[k] * (1.0 + self.agents.iron[k]);
        if worth(i) > worth(heir) {
            (self.agents.tool[heir], self.agents.iron[heir]) =
                (self.agents.tool[i], self.agents.iron[i]);
        }
        for k in 0..self.agents.len() {
            let liked = self.likes(k, i);
            if liked > 0.0 && k != heir && k != i && self.agents.energy[k] > 0.0 {
                self.thank(k, heir, SUCCEEDS * liked);
            }
        }
        helpers.into_iter().for_each(|j| self.untie(j, Kind::Parted));
    }
}
