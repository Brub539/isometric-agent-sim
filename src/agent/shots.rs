//! Arrows: whom they can reach, the odds that they hit, and what they do. And what an animal does to
//! whoever strikes it from close by.

use super::hands::Food;
use super::senses::Senses;
use crate::constants::*;
use crate::simulation::World;
use crate::world::animals::{CHASING, FLEEING, TURNED};
use crate::world::owners::Whose;
use crate::world::Kind;

fn flag(b: bool) -> f32 {
    b as u8 as f32
}

impl World {
    /// Are i and j of one family, as far as can be told by looking?
    pub fn akin(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        a.line[j] == a.line[i] || a.father[j] == a.uid[i] || a.father[i] == a.uid[j]
    }

    /// Has i a bow and an arrow to shoot?
    pub fn is_archer(&self, i: usize) -> bool {
        self.agents.bow[i] > 0.0 && self.agents.arrows[i] >= 1.0
    }

    /// How well a bow made with so much care does, next to a sound one.
    fn made_well(&self, i: usize) -> f64 {
        POOR_BOW + (1.0 - POOR_BOW) * self.agents.bow[i].min(1.0)
    }

    /// Tiles that an arrow of i flies, and no further than i can see.
    pub fn range(&self, i: usize) -> f64 {
        (BOW_REACH * self.made_well(i)).min(self.sight())
    }

    /// The odds that an arrow of i hits something at a point: none where walls and hills hide it.
    fn odds(&self, i: usize, (x, y): (f64, f64), moves: bool) -> f64 {
        let Some(d2) = self.sees(i, x, y, self.range(i)) else { return 0.0 };
        let (t, u) = (self.ground(i), y as usize * self.set.w + x as usize);
        let shows = 1.0 - self.hidden(t, u);
        let stands = |t: usize| self.map.level[t] as f64 + self.footing(t);
        let above = stands(t) - stands(u);
        let far = (d2.sqrt() - HIGH_GROUND * above).max(0.0) / AIM_HALF;
        shows * AIM / (1.0 + far * far)
            * if moves { MOVING } else { 1.0 }
            * if self.in_cover(u) { SCREENED } else { 1.0 }
            * if self.weather[0] > 0 { BLOWN } else { 1.0 }
    }

    pub fn odds_at_person(&self, i: usize, j: usize) -> f64 {
        let walks = (1..=8).contains(&self.agents.last_action[j]);
        self.odds(i, (self.agents.x[j], self.agents.y[j]), walks)
    }

    pub fn odds_at_animal(&self, i: usize, a: usize) -> f64 {
        let runs = [CHASING, FLEEING].contains(&self.animals.mode[a]);
        self.odds(i, (self.animals.x[a], self.animals.y[a]), runs)
    }

    /// Whom i would shoot at: the stranger it last walked up to, or else the nearest one, if an arrow
    /// can get there.
    pub fn target(&self, i: usize) -> Option<usize> {
        if !self.is_archer(i) || !self.set.has(FIGHTING) {
            return None;
        }
        let mut found: Option<(bool, f64, usize)> = None;
        let a = &self.agents;
        self.crowd.each(a.x[i], a.y[i], self.range(i), |j| {
            let there = j != i && a.energy[j] > 0.0 && !a.carried[j] && !self.akin(i, j);
            let this = (a.uid[j] != a.meets[i], self.apart2(i, j), j);
            if there && found.is_none_or(|best| this < best) && self.odds_at_person(i, j) > 0.0 {
                found = Some(this);
            }
        });
        found.map(|(_, _, j)| j)
    }

    /// Whom i would strike or shoot at now, and whether it takes an arrow. An archer has an eye for
    /// strangers, before whoever happens to stand beside it.
    pub fn enemy(&self, i: usize) -> Option<(usize, bool)> {
        let near = self.foe(i);
        let met = near.filter(|&j| self.agents.uid[j] == self.agents.meets[i]);
        if met.is_none() {
            if let Some(j) = self.target(i) {
                let reach = self.blow_reach(i);
                let at_hand = self.apart2(i, j) < reach * reach && self.reaches(i, j);
                return Some((j, !at_hand));
            }
        }
        near.map(|j| (j, false))
    }

    pub(super) fn nearest_animal(
        &self,
        i: usize,
        reach: f64,
        fits: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let mut found: Option<(f64, usize)> = None;
        self.game_near.each(self.agents.x[i], self.agents.y[i], reach, |a| {
            let d2 = self.gap2(i, a);
            let near = d2 < reach * reach && self.animals.food[a] > 0.0 && !self.escapes_eye(a, d2);
            if near && found.is_none_or(|best| (d2, a) < best) && fits(a) {
                found = Some((d2, a));
            }
        });
        found.map(|(_, a)| a)
    }

    /// The nearest animal that a blow of i would reach.
    pub fn wild_neighbour(&self, i: usize) -> Option<usize> {
        let reach = self.blow_reach(i);
        let met = |a: usize| self.animals.uid[a] == self.agents.stalks[i];
        let met = self.nearest_animal(i, reach, |a| self.set.has(HERDS) && met(a));
        // Whoever hunts beside a pasture looks at what it strikes.
        met.or_else(|| self.nearest_animal(i, reach, |a| !self.drives || self.is_game(i, a)))
    }

    /// The animal that i can strike, or else shoot at, and whether it takes an arrow.
    pub fn game(&self, i: usize) -> Option<(usize, bool)> {
        self.wild_neighbour(i).filter(|&a| self.would_hunt(i, a)).map(|a| (a, false)).or_else(|| {
            let reach = if self.is_archer(i) { self.range(i) } else { return None };
            let open = |a: usize| self.would_hunt(i, a) && self.odds_at_animal(i, a) > 0.0 && (!self.drives || self.is_game(i, a) || self.animals.uid[a] == self.agents.stalks[i]);
            self.nearest_animal(i, reach, open).map(|a| (a, true))
        })
    }

    /// Is this act of i a shot, which is gone on with, and not a single blow?
    pub fn aims(&self, i: usize, act: u8) -> bool {
        act == HUNT && self.game(i).is_some_and(|(_, by_arrow)| by_arrow)
            || act == HIT && self.enemy(i).is_some_and(|(_, by_arrow)| by_arrow)
    }

    pub fn gap2(&self, i: usize, a: usize) -> f64 {
        let ex = self.animals.x[a] - self.agents.x[i];
        let ey = self.animals.y[a] - self.agents.y[i];
        ex * ex + ey * ey
    }

    /// The next arrow comes onto the string while an archer stands still.
    pub fn nock(&mut self, i: usize, act: u8) {
        let walks = (1..=8).contains(&act);
        self.agents.nocks[i] = (self.agents.nocks[i] - !walks as i32).max(0);
    }

    /// Draws, and lets fly as soon as the next arrow is on the string. Says how sound the arrow
    /// flies if it does.
    fn loose(&mut self, i: usize, at: (f64, f64)) -> Option<f64> {
        self.turn_to(i, at);
        self.agents.drawn[i] = true;
        if self.agents.nocks[i] > 0 {
            return None;
        }
        let well = self.made_well(i);
        let a = &mut self.agents;
        a.nocks[i] = NOCK;
        a.arrows[i] -= 1.0;
        a.bow[i] = (a.bow[i] - BOW_WEAR).max(0.0);
        a.worked[i] = true;
        Some(well)
    }

    /// Shoots at someone. Returns the energy it took.
    pub fn shoot(&mut self, i: usize, j: usize) -> f64 {
        let from = (self.agents.x[i], self.agents.y[i]);
        let odds = self.odds_at_person(i, j);
        let Some(well) = self.loose(i, (self.agents.x[j], self.agents.y[j])) else { return 0.0 };
        let (me, whom, t) = (self.agents.uid[i], self.agents.uid[j], self.tile(j));
        if self.rng.unit() >= odds {
            self.note(Kind::Missed, me, whom, t);
            return SHOT_COST;
        }
        let iron = 1.0 + IRON_POINTS * self.agents.tips[i];
        let wound = self.parry(j, ARROW * well * iron, from, me);
        self.agents.harmed[j] = me;
        self.agents.hit_at[j] = self.tick;
        (self.agents.hits_at[i], self.agents.hits[i]) = (self.tick, j as i32);
        self.feel_blow(i, j, wound);
        self.agents.asleep[j] = 0;
        self.agents.pierced[j] = true;
        if wound > 0.0 {
            self.note(Kind::Pierced, me, whom, t);
            self.agents.hurt[j] += wound;
            if self.agents.hurt[j] >= 1.0 {
                self.die(j, FOUGHT);
            }
        }
        SHOT_COST
    }

    /// Shoots at animal a. Returns the energy it took.
    pub fn shoot_animal(&mut self, i: usize, a: usize) -> f64 {
        let odds = self.odds_at_animal(i, a);
        let Some(well) = self.loose(i, (self.animals.x[a], self.animals.y[a])) else { return 0.0 };
        let hit = self.rng.unit() < odds;
        let kind = if hit { Kind::Pierced } else { Kind::Missed };
        self.note(kind, self.agents.uid[i], -2 - a as i32, self.animal_tile(a));
        if hit {
            let iron = 1.0 + IRON_POINTS * self.agents.tips[i];
            self.wound_animal(i, a, ARROW_IN_ANIMAL * well * iron);
        }
        SHOT_COST
    }

    /// Whoever brings an animal down leaves its meat where it falls. One that lives bolts.
    pub fn wound_animal(&mut self, i: usize, a: usize, wound: f64) {
        let kind = self.animals.kind[a] as usize;
        self.robs_herd(i, a);
        let ours = self.is_our_animal(i, a);
        self.animals.hurt[a] += wound;
        self.rouse(a, i as i32); // before the alarm, which leaves no herd calm
        self.alarm(a);
        if self.animals.hurt[a] >= TOUGH[kind] * self.grown(a) {
            self.fates[kind][ANIMALS + 2] += 1;
            let amount = MEAT_ON[kind] * self.grown(a) * self.fatness(a);
            self.animals.food[a] = 0.0;
            self.leave_carcass(a);
            let foul = if self.animals.sick[a] > 0 { 1.0 } else { 0.0 };
            let meat = Food { look: MEAT, amount, toxin: 0.0, bitter: 0.0, dry: 0.0, foul };
            self.lay_for(self.animal_tile(a), meat, Whose::House(self.agents.house[i]));
            self.note(if ours { Kind::Slaughtered } else { Kind::Hunted }, self.agents.uid[i], -1, self.animal_tile(a));
            self.may_leave_horn(i, a);
        } else if self.set.has(WEAPONS)
            && self.is_livestock(a)
            && !matches!(self.animals.mode[a], FLEEING | TURNED)
        {
            (self.animals.mode[a], self.animals.prey[a]) = (FLEEING, i as i32);
            self.animals.clock[a] = STAMINA[kind];
        }
    }

    /// Teeth and hooves, for whoever struck a living animal from within their reach.
    pub fn fight_back(&mut self, a: usize, i: usize) {
        let near = self.gap2(i, a) < KICK_REACH * KICK_REACH;
        if !self.set.has(WEAPONS) || self.animals.food[a] <= 0.0 || !near {
            return;
        }
        let wound = FIGHTS_BACK[self.animals.kind[a] as usize] * self.grown(a);
        let from = (self.animals.x[a], self.animals.y[a]);
        let wound = self.parry(i, wound, from, -2 - a as i32);
        self.agents.hurt[i] += wound / (0.4 + 0.6 * self.agents.mass[i]);
        if self.agents.hurt[i] >= 1.0 {
            self.die(i, KILLED);
        }
    }

    /// What i knows of its own weapons, and of those who could use theirs on it.
    pub(super) fn feel_arms(&self, i: usize, me: &mut [f32; SELF]) {
        if !self.set.has(WEAPONS) {
            return;
        }
        let a = &self.agents;
        me[S_SPEAR] = a.spear[i] as f32;
        me[S_BOW] = a.bow[i] as f32;
        me[S_SHIELD] = a.shield[i] as f32;
        me[S_ARROWS] = (a.arrows[i] / QUIVER) as f32;
        me[S_SHOT] = flag(a.pierced[i]);
        let (mut bows, mut foes, mut bare) = (0, 0, false);
        self.crowd.each(a.x[i], a.y[i], BOW_REACH, |j| {
            let d2 = self.apart2(i, j);
            let near = d2 < SPEAR_REACH * SPEAR_REACH;
            let bow = d2 <= BOW_REACH * BOW_REACH && self.is_archer(j);
            let there = (near || bow) && j != i && a.energy[j] > 0.0;
            if !there || a.age[j] < ADULT || self.akin(i, j) {
                return;
            }
            let reach = self.blow_reach(j);
            let foe = near && d2 < reach * reach && self.reaches(j, i);
            let bow = bow && self.odds_at_person(j, i) > 0.0;
            bows += bow as usize;
            foes += foe as usize;
            bare |= (bow || foe) && !self.covered(i, (a.x[j], a.y[j]));
        });
        me[S_BOWS] = (bows as f32 / 3.0).min(1.0);
        me[S_FOES] = (foes as f32 / 3.0).min(1.0);
        me[S_BARE] = flag(bare);
    }

    /// The weapons of j as i sees them.
    pub(super) fn see_arms(&self, i: usize, j: usize, near: f32, place: &mut [f32; PLACE]) {
        let a = &self.agents;
        let turned = self.covered(j, (a.x[i], a.y[i]));
        let marks = [
            (P_SPEAR, a.spear[j] > 0.0),
            (P_BOW, a.bow[j] > 0.0),
            (P_SHIELD, a.shield[j] > 0.0),
            (P_COVERED, turned),
        ];
        for (k, _) in marks.into_iter().filter(|m| m.1) {
            place[k] = place[k].max(near);
        }
    }

    /// The odds of an arrow of i at whoever and whatever is in each place, and weapons on the ground.
    pub(super) fn weigh_shots(&self, i: usize, out: &mut Senses, animal: usize) {
        if !self.set.has(WEAPONS) {
            return;
        }
        for q in 0..PLACES {
            let t = if q == 0 { Ok(self.tile(i)) } else { usize::try_from(out.goals[q]) };
            let Ok(t) = t else { continue };
            if self.arms_on(t).is_some() && out.places[q][P_RECALLED] == 0.0 {
                out.places[q][P_ARMS] = if q == 0 { 1.0 } else { out.places[q][P_NEAR] };
            }
            if q == 0 || !self.is_archer(i) {
                continue;
            }
            if let Ok(j) = usize::try_from(out.who[q]) {
                out.places[q][P_SHOT] = self.odds_at_person(i, j) as f32;
            } else if q == animal && out.prey >= 0 {
                out.places[q][P_SHOT] = self.odds_at_animal(i, out.prey as usize) as f32;
            }
        }
    }
}
