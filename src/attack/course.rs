//! The course of an attack: who is called and comes, where each stands, when they strike, and when it is over.

use super::*;
use crate::world::animals::{CHASING, TURNED};

impl World {
    /// i goes for this, and calls others if it takes more than one. Says the row of the attack, or None if i thinks better of it.
    pub fn begin_attack(&mut self, i: usize, foe: Foe) -> Option<usize> {
        let (x, y) = self.foe_at(foe)?;
        // Others may be at it already.
        if let Some(q) = self.attack_on(foe).filter(|&q| self.attacks[q].as_ref().unwrap().fighters.len() < MOST_IN_ATTACK) {
            self.joins(q, i);
            return Some(q);
        }
        let needs = self.how_many_for(i, foe);
        let urgent = self.comes_at(i).is_some() || self.prowls(foe) && self.blows_left(i, foe) < CAN_DO_HARM && (x - self.agents.x[i]).hypot(y - self.agents.y[i]) < PROWLS_NEAR;
        let comes = if needs > 1 { self.who_helps(i, foe, needs - 1, urgent) } else { vec![] };
        if !urgent && comes.len() + 1 < needs && !self.dares(i, foe, comes.len() + 1) {
            self.attack_ends[End::CalledOff as usize] += 1;
            return None;
        }
        let step = if comes.is_empty() || urgent { Step::Fights } else { Step::Gathers };
        let (tick, uid) = (self.tick, self.agents.uid[i]);
        let attack = Attack { foe, leader: uid, step, since: tick, step_since: tick, fighters: vec![], seen: (x, y), seen_at: tick, struck_at: tick, needs, defends: false };
        let q = self.attacks.iter().position(|a| a.is_none()).unwrap_or(self.attacks.len());
        if q == self.attacks.len() {
            self.attacks.push(Some(attack));
        } else {
            self.attacks[q] = Some(attack);
        }
        self.joins(q, i);
        let t = self.ground(i);
        for j in comes {
            let (goal, who) = match foe {
                Foe::Animal(a, _) => (CHASE, a),
                Foe::Person(k, _) => (ATTACK, k),
            };
            let at = self.map.grid.tile(x.floor() as i32, y.floor() as i32).unwrap_or(t);
            self.begin_goal(j, goal, at, Some(who));
            self.agents.helps[j] = uid;
            self.settle_mind(j, DONE);
            self.joins(q, j);
        }
        Some(q)
    }

    fn attack_on(&self, foe: Foe) -> Option<usize> {
        self.attacks.iter().position(|a| a.as_ref().is_some_and(|a| a.foe == foe))
    }

    fn joins(&mut self, q: usize, i: usize) {
        let a = &self.agents;
        let role = if self.is_archer(i) { Role::Shoots } else { Role::Strikes };
        let fighter = Fighter { row: i, uid: a.uid[i], role, post: (a.x[i], a.y[i]), there: false, last: Move::Comes };
        self.agents.attack[i] = q as i32;
        self.attacks[q].as_mut().unwrap().fighters.push(fighter);
    }

    /// How many like i it takes to fell it at one go, or at least to come out of it without grave wounds.
    fn how_many_for(&self, i: usize, foe: Foe) -> usize {
        let blows = self.blows_left(i, foe).ceil().max(1.0) as usize;
        if blows == 1 {
            return 1;
        }
        // All at once, so that it has no time to run or to turn on anybody.
        let at_once = (2..=MOST_IN_ATTACK).find(|&n| n >= blows);
        at_once.unwrap_or_else(|| (2..MOST_IN_ATTACK).find(|&n| self.wounds_each(i, foe, n) <= 0.5 * self.nerve(i)).unwrap_or(MOST_IN_ATTACK))
    }

    /// What each of n like i would have to expect, as wounds.
    fn wounds_each(&self, i: usize, foe: Foe, n: usize) -> f64 {
        let rounds = (self.blows_left(i, foe) / n as f64).ceil().max(1.0) - 1.0;
        let shield = 1.0 - COVERS * self.agents.shield[i].min(1.0);
        rounds * self.bite_of(foe) * shield / (0.4 + 0.6 * self.agents.mass[i]) / n as f64
    }

    /// Would i go for it with so many, or rather let it be?
    fn dares(&self, i: usize, foe: Foe, n: usize) -> bool {
        self.agents.hurt[i] + self.wounds_each(i, foe, n) <= self.nerve(i) * DARES
    }

    /// Those around i who come when it calls, the nearest first. Where somebody is set upon already whoever is near and able comes,
    /// and otherwise whoever has time.
    fn who_helps(&self, i: usize, foe: Foe, most: usize, urgent: bool) -> Vec<usize> {
        let a = &self.agents;
        let mut all: Vec<(f64, usize)> = vec![];
        let reach = if urgent { HEARS_A_CRY } else { HEARS_A_CALL };
        self.crowd.each(a.x[i], a.y[i], reach, |j| {
            let far = self.apart2(i, j);
            if j != i && far <= reach * reach && foe != self.foe_person(j) && self.would_help(j, i, urgent) {
                all.push((far, j));
            }
        });
        all.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
        all.into_iter().take(most.min(MOST_IN_ATTACK - 1)).map(|(_, j)| j).collect()
    }

    /// Would j come along with i? It has to be fit for it, to have time, and to think well enough of i. And i calls nobody who ran
    /// from its side before.
    fn would_help(&self, j: usize, i: usize, urgent: bool) -> bool {
        let a = &self.agents;
        let fit = a.energy[j] > 0.25 * a.cap[j] && a.water[j] > 0.2 * WATER_FULL && a.hurt[j] < 0.5 * self.nerve(j);
        if a.age[j] < HIRED_FROM || a.asleep[j] > 0 || a.carried[j] || a.attack[j] >= 0 || a.plan[j] >= 0 || a.boat[j] >= 0 || a.pregnant[j] > 0 || self.is_below(j) || !fit {
            return false;
        }
        let ours = self.is_ours(i, a.house[j]) || a.village[i] >= 0 && a.village[i] == a.village[j];
        let fond = self.on_good_terms(j, i).max(if ours { COMES_FOR } else { 0.0 }) + self.likes(j, i).min(0.0);
        if self.likes(i, j) < DISLIKES && !urgent {
            return false;
        }
        let bold = self.agents.bold[j] as f32 - 0.5;
        if urgent {
            return fond + bold > 0.0 && (a.children[j] == 0 || fond > COMES_FOR);
        }
        fond + 0.5 * bold >= COMES_FOR && self.has_time_to_drive(j)
    }

    /// Whoever has an animal coming at them cries out, and those around know of it even where they can't see it. Who sleeps may wake.
    fn cry_out(&mut self) {
        let (mut heard, mut set_upon) = (vec![], vec![]);
        for a in 0..self.animals.len() {
            let w = &self.animals;
            if w.food[a] <= 0.0 || w.prey[a] < 0 || !matches!(w.mode[a], TURNED | CHASING) {
                continue;
            }
            let i = w.prey[a] as usize;
            let awake = self.agents.energy[i] > 0.0 && self.agents.asleep[i] <= 0;
            if awake && self.comes_at(i).is_some() {
                self.each_near(i, HEARS_A_CRY, |j| heard.push(j));
                if self.stands_up_to(i, a) {
                    set_upon.push((i, a));
                }
            }
        }
        for j in heard {
            if self.agents.energy[j] <= 0.0 {
                continue;
            }
            if self.agents.asleep[j] > 0 && self.rng.unit() < WAKES_AT_A_CRY {
                self.agents.asleep[j] = 0;
            }
            if self.agents.asleep[j] <= 0 {
                self.agents.cried_at[j] = self.tick;
            }
        }
        for (i, a) in set_upon {
            if self.agents.attack[i] < 0 {
                self.defends(i, a);
            }
        }
    }

    /// Does i leave what it is at because this is upon it? Not behind walls, and those who could do nothing to it had
    /// better run, but not from a wolf: nobody gets away from one.
    fn stands_up_to(&self, i: usize, a: usize) -> bool {
        let p = &self.agents;
        let able = p.attack[i] < 0 && p.age[i] >= HIRED_FROM && !p.carried[i] && p.boat[i] < 0 && !self.is_below(i);
        let it = self.foe_animal(a);
        let of_use = self.prowls(it) || self.blows_left(i, it) < CAN_DO_HARM;
        able && self.gap2(i, a) < STANDS_UP_FROM * STANDS_UP_FROM && of_use && !self.safe(i, true)
    }

    /// Nobody goes on drinking while a wolf has them by the leg. It is no hunt: it is over as soon as the animal leaves them be.
    fn defends(&mut self, i: usize, a: usize) {
        let t = self.animal_tile(a);
        self.begin_goal(i, CHASE, t, Some(a));
        self.settle_mind(i, STARTLED);
        let foe = self.foe_animal(a);
        if let Some(on) = self.begin_attack(i, foe).and_then(|q| self.attacks[q].as_mut()).filter(|on| on.fighters[0].row == i) {
            on.defends = true;
        }
    }

    /// Everything about attacks that goes by itself, once in a tick.
    pub(crate) fn see_to_attacks(&mut self) {
        if self.scripted && self.circle.on {
            self.cry_out();
        }
        for q in 0..self.attacks.len() {
            let Some(mut attack) = self.attacks[q].take() else { continue };
            match self.follow_attack(q, &mut attack) {
                None => self.attacks[q] = Some(attack),
                Some(end) => self.end_attack(attack, end),
            }
        }
    }

    fn follow_attack(&mut self, q: usize, on: &mut Attack) -> Option<End> {
        let Some(at) = self.foe_at(on.foe) else { return Some(End::Won) };
        self.who_has_left(q, on);
        if on.fighters.is_empty() {
            return Some(End::Left);
        }
        if on.fighters.iter().any(|f| self.sees_foe(f.row, on.foe)) {
            (on.seen, on.seen_at) = (at, self.tick);
        }
        let struck = on.fighters.iter().filter(|f| matches!(f.last, Move::Strikes | Move::Shoots)).count() > 0;
        if struck {
            on.struck_at = self.tick;
        }
        if self.has_had_enough(on.foe) && on.fighters.iter().all(|f| (self.agents.x[f.row] - at.0).hypot(self.agents.y[f.row] - at.1) > PROWLS_NEAR) {
            return Some(End::DrivenOff);
        }
        let close = |f: &Fighter| (self.agents.x[f.row] - at.0).hypot(self.agents.y[f.row] - at.1) < PROWLS_NEAR;
        if on.defends && (self.foe_runs(on.foe) || !on.fighters.iter().any(|f| close(f) || self.comes_at(f.row).is_some())) {
            return Some(End::DrivenOff);
        }
        let set = |on: &mut Attack, step: Step, tick: i32| (on.step, on.step_since) = (step, tick);
        match on.step {
            Step::Gathers => {
                self.give_posts(on);
                let n = on.fighters.len();
                let there = on.fighters.iter().filter(|f| f.there).count();
                let leads = on.fighters[0].row;
                let waits = between(WAITS_FOR_ALL, self.agents.patient[leads]) as i32;
                let late = self.tick - on.step_since > waits;
                // Once it is on to them there is nothing left to wait for.
                let knows = self.foe_runs(on.foe) || on.fighters.iter().any(|f| self.comes_at(f.row).is_some());
                if there == n || there >= on.needs || knows {
                    set(on, Step::Fights, self.tick);
                } else if late {
                    if !self.dares(leads, on.foe, there.max(1)) {
                        return Some(End::CalledOff);
                    }
                    set(on, Step::Fights, self.tick);
                }
            }
            Step::Fights if self.foe_runs(on.foe) => set(on, Step::Follows, self.tick),
            Step::Follows if !self.foe_runs(on.foe) && on.fighters.iter().any(|f| (self.agents.x[f.row] - at.0).hypot(self.agents.y[f.row] - at.1) < 2.5) => set(on, Step::Fights, self.tick),
            _ => {}
        }
        // The patient keep after it for longer.
        let patient = on.fighters.iter().map(|f| self.agents.patient[f.row]).fold(0.0, f64::max);
        let holds = between(KEEPS_AFTER_IT, patient) as i32;
        let lost = self.tick - on.seen_at > OUT_OF_ITS_SIGHT || on.step != Step::Gathers && self.tick - on.struck_at.max(on.step_since.min(on.struck_at + holds)) > holds;
        lost.then_some(End::GotAway)
    }

    /// Those who died, went or were called away are out of it. Whoever goes unhurt while the others fight on is remembered for it.
    fn who_has_left(&mut self, q: usize, on: &mut Attack) {
        let gone: Vec<Fighter> = {
            let a = &self.agents;
            let stays = |f: &Fighter| {
                a.uid[f.row] == f.uid && a.energy[f.row] > 0.0 && a.asleep[f.row] <= 0 && a.attack[f.row] == q as i32 && matches!(a.goal[f.row], CHASE | ATTACK) && a.goal_at[f.row] >= 0
            };
            let gone = on.fighters.iter().filter(|f| !stays(f)).copied().collect();
            on.fighters.retain(stays);
            gone
        };
        for f in gone {
            let lives = self.agents.uid[f.row] == f.uid && self.agents.energy[f.row] > 0.0;
            if !lives || on.step == Step::Gathers {
                continue;
            }
            let a = &self.agents;
            let needs = a.hurt[f.row] > 0.5 * self.nerve(f.row) || a.energy[f.row] < 0.25 * a.cap[f.row] || a.water[f.row] < 0.2 * WATER_FULL;
            // Only where the others are in for it.
            let hard = on.fighters.iter().any(|o| self.comes_at(o.row).is_some());
            if !needs && hard {
                self.ran_away += 1;
                for o in &on.fighters {
                    self.resent(o.row, f.row, 0.8, HATES_RUNNERS);
                }
            }
        }
    }

    /// Each goes to its own side of it, all around, and those with bows stay further off. Whoever has nothing better than its hands
    /// stands where it would run to.
    fn give_posts(&mut self, on: &mut Attack) {
        let (x, y) = on.seen;
        let side = |w: &World, f: &Fighter| (w.agents.y[f.row] - y).atan2(w.agents.x[f.row] - x);
        let armed = |w: &World, f: &Fighter| w.agents.spear[f.row] > 0.0 || w.agents.tool[f.row] > 0.3;
        let any = on.fighters.iter().any(|f| f.role != Role::Shoots && armed(self, f));
        for f in &mut on.fighters {
            if f.role != Role::Shoots {
                f.role = if any && !armed(self, f) { Role::Blocks } else { Role::Strikes };
            }
        }
        on.fighters[1..].sort_by(|a, b| side(self, a).total_cmp(&side(self, b)).then(a.row.cmp(&b.row)));
        let n = on.fighters.len();
        let first = side(self, &on.fighters[0]);
        for k in 0..n {
            let f = on.fighters[k];
            let out = match f.role {
                Role::Shoots => STANDS_TO_SHOOT,
                Role::Blocks => STANDS_TO_BLOCK,
                Role::Strikes => 0.85 * self.blow_reach(f.row),
            };
            // Nobody walks past it to get to a better side.
            let own = side(self, &f);
            let even = first + std::f64::consts::TAU * k as f64 / n as f64;
            let turn = (even - own + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            let to = own + turn.clamp(-SPREADS, SPREADS);
            let post = (x + out * to.cos(), y + out * to.sin());
            let (u, v) = (self.agents.x[f.row], self.agents.y[f.row]);
            let near = (u - x).hypot(v - y) <= out + 0.2;
            let f = &mut on.fighters[k];
            (f.post, f.there) = (post, near);
        }
    }

    fn end_attack(&mut self, on: Attack, end: End) {
        self.attack_ends[end as usize] += 1;
        let fought = matches!(end, End::Won | End::DrivenOff) || on.fighters.iter().any(|f| self.agents.hurt[f.row] > 0.0);
        for f in &on.fighters {
            self.agents.attack[f.row] = if end == End::Won { NO_ATTACK } else { LOST };
            if end == End::Won && on.fighters.len() > 1 {
                // Everybody gets as much as the next.
                let t = self.map.grid.tile(on.seen.0.floor() as i32, on.seen.1.floor() as i32);
                self.agents.goal_had[f.row] = t.map_or(0.0, |t| self.tiles.pile[t]) / on.fighters.len() as f64;
            }
            for o in on.fighters.iter().filter(|o| o.row != f.row && fought) {
                self.good_turn(f.row, o.row, LIKES_WHO_STOOD);
            }
        }
    }

    /// Whose is what i has brought down? Theirs who were in it together: a family's or a village's, or anybody's.
    pub(crate) fn kill_of(&self, i: usize) -> crate::world::owners::Whose {
        use crate::world::owners::Whose;
        let house = self.agents.house[i];
        let Some(q) = self.attack_of(i) else { return Whose::House(house) };
        let all = &self.attacks[q].as_ref().unwrap().fighters;
        if all.iter().all(|f| self.agents.house[f.row] == house) {
            return Whose::House(house);
        }
        let v = self.agents.village[i];
        match usize::try_from(v) {
            Ok(v) if all.iter().all(|f| self.agents.village[f.row] == v as i32) => Whose::Village(self.villages.number[v]),
            _ => Whose::Nobody,
        }
    }
}
