//! What somebody in an attack does in this moment. Every one of them asks itself the same few things, in this order: have I had
//! enough, is it coming at me, is it coming at one of us, and can I get at it from here?

use super::*;
use crate::agent::senses::direction;
use crate::goals::*;

impl World {
    /// What i does next in the attack that it is in.
    pub fn next_in_attack(&mut self, i: usize) -> Do {
        let Some(q) = self.attack_of(i) else { return Do::Stuck };
        let on = self.attacks[q].as_ref().unwrap();
        let me = *on.fighters.iter().find(|f| f.row == i).unwrap();
        let (foe, step, seen) = (on.foe, on.step, on.seen);
        let others: Vec<usize> = on.fighters.iter().filter(|f| f.row != i).map(|f| f.row).collect();
        let (next, how) = self.thinks_it_over(i, me, foe, step, seen, &others);
        self.moves_made[how as usize] += 1;
        if let Some(f) = self.attacks[q].as_mut().and_then(|on| on.fighters.iter_mut().find(|f| f.row == i)) {
            f.last = how;
        }
        let shows = match how {
            Move::Comes => TAKES_PLACE,
            Move::Waits => WAITS_FOR_OTHERS,
            Move::Closes => crate::goals::WALKS,
            Move::Strikes | Move::Shoots => STRIKES,
            Move::Holds => HOLDS_SHIELD,
            Move::StepsAside | Move::StepsBack => GETS_ASIDE,
            Move::Helps => HELPS_OUT,
            Move::GoesAfter => GOES_AFTER,
            Move::BreaksOff => BREAKS_OFF,
        };
        self.now_does(i, shows);
        self.agents.got_on[i] = self.tick;
        if how == Move::BreaksOff {
            self.agents.attack[i] = LOST;
        }
        next
    }

    fn thinks_it_over(&mut self, i: usize, me: Fighter, foe: Foe, step: Step, seen: (f64, f64), others: &[usize]) -> (Do, Move) {
        let comes = self.comes_at(i);
        // Nobody outruns a wolf, or a bull that is upon them: whoever has one at its heels fights on, however hurt.
        let here = (self.agents.x[i], self.agents.y[i]);
        let prowler = self.prowls(foe) && (here.0 - seen.0).hypot(here.1 - seen.1) < PROWLS_NEAR && !self.has_had_enough(foe);
        if self.agents.hurt[i] > self.nerve(i) && comes.is_none() {
            if let Some(next) = self.strikes(i, foe).filter(|_| prowler) {
                return next;
            }
            return (self.away_from(i, seen), Move::BreaksOff);
        }
        if let Some((it, far)) = comes {
            if let Some(next) = self.meets_it(i, it, far, others) {
                return next;
            }
        }
        // Somebody of us is in for it: the bold and the fond go there, others see to themselves.
        let fond = |w: &World, j: usize| 0.5 * w.agents.bold[i] + w.likes(i, j).max(0.0) as f64 > HELPS_FROM;
        let hard = others.iter().filter_map(|&j| self.comes_at(j).filter(|_| fond(self, j)).map(|c| (c.0, self.foe_at(c.0).unwrap_or(seen))));
        let gap = |w: &World, p: (f64, f64)| (w.agents.x[i] - p.0).hypot(w.agents.y[i] - p.1);
        let near = hard.map(|(it, at)| (gap(self, at), it, at)).filter(|h| h.0 < COMES_TO_HELP).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, it, at)) = near {
            return self.strikes(i, it).map(|n| (n.0, Move::Helps)).unwrap_or_else(|| (self.step_to(i, at), Move::Helps));
        }
        if step == Step::Gathers {
            self.turn_to(i, seen);
            return if me.there { (Do::Act(REST), Move::Waits) } else { (self.step_to(i, me.post), Move::Comes) };
        }
        let bow = me.role == Role::Shoots;
        // With a spear one stays out of reach of hooves and tusks that do harm.
        let hurts = self.bite_of(foe) > MINDS_A_KICK && self.blows_left(i, foe) > 1.0;
        let far = gap(self, self.foe_at(foe).unwrap_or(seen));
        if hurts && far < KICK_REACH && (bow || self.blow_reach(i) > KICK_REACH + 0.3) && !self.foe_runs(foe) && self.agents.bold[i] < 0.8 {
            return (self.away_from(i, seen), Move::StepsBack);
        }
        if let Some(next) = self.strikes(i, foe) {
            return next;
        }
        let how = if step == Step::Follows { Move::GoesAfter } else { Move::Closes };
        (self.step_to(i, seen), how)
    }

    /// A blow or an arrow at it, if it is within reach and there is some point to it.
    fn strikes(&mut self, i: usize, foe: Foe) -> Option<(Do, Move)> {
        let by_arrow = self.can_reach(i, foe)?;
        if by_arrow && self.odds_at(i, foe) < WORTH_AN_ARROW {
            return None;
        }
        let act = self.go_for(i, foe);
        self.can(i, act).then_some((Do::Act(act), if by_arrow { Move::Shoots } else { Move::Strikes }))
    }

    /// It comes at i itself. Whoever can fell it does, one with a shield stands behind it, and others get out of the way of bulls and
    /// boars, which can't turn on the spot, and strike when those have to gather themselves. A wolf can only be fought.
    fn meets_it(&mut self, i: usize, it: Foe, far: f64, others: &[usize]) -> Option<(Do, Move)> {
        let at = self.foe_at(it)?;
        let falls = self.blows_left(i, it) <= 1.0 + others.len() as f64 * 0.5;
        if falls {
            if let Some(next) = self.strikes(i, it) {
                return Some(next);
            }
        }
        if self.agents.shield[i] > 0.1 {
            if let Some(next) = self.strikes(i, it).filter(|_| !others.is_empty() || self.agents.bold[i] > 0.5) {
                return Some(next);
            }
            self.turn_to(i, at);
            return Some((Do::Act(REST), Move::Holds));
        }
        if far < DODGES_AT && far > 0.3 && self.can_be_dodged(it) {
            if let Some(act) = self.aside(i, at) {
                return Some((act, Move::StepsAside));
            }
        }
        self.strikes(i, it)
    }

    /// Across the way that it comes, to the side that is free.
    fn aside(&mut self, i: usize, (x, y): (f64, f64)) -> Option<Do> {
        let (dx, dy) = (self.agents.x[i] - x, self.agents.y[i] - y);
        let sides = [(-dy, dx), (dy, -dx)];
        // By turns to either side, so that nobody is a habit.
        let k = (self.agents.uid[i] as usize + (self.tick / 20) as usize) % 2;
        [sides[k], sides[1 - k]].into_iter().find_map(|(u, v)| self.free_step(i, u, v)).map(Do::Act)
    }

    fn away_from(&mut self, i: usize, (x, y): (f64, f64)) -> Do {
        let (dx, dy) = (self.agents.x[i] - x, self.agents.y[i] - y);
        let turns = [0.0f64, 0.8, -0.8, 1.6, -1.6];
        let way = turns.into_iter().find_map(|turn| {
            let (s, c) = turn.sin_cos();
            self.free_step(i, dx * c - dy * s, dx * s + dy * c)
        });
        Do::Act(way.unwrap_or(REST))
    }

    /// A step that way, if the ground there can be walked.
    fn free_step(&self, i: usize, dx: f64, dy: f64) -> Option<u8> {
        if dx == 0.0 && dy == 0.0 {
            return None;
        }
        let way = direction(dx, dy);
        let (x, y) = (self.agents.x[i] + 0.5 * DX[way], self.agents.y[i] + 0.5 * DY[way]);
        let (here, there) = (self.ground(i), self.map.grid.tile(x.floor() as i32, y.floor() as i32)?);
        let open = self.passes(here, there, crate::world::passage::Who::Person(i)) && (self.swims(here) || !self.swims(there));
        open.then_some(way as u8)
    }

    /// On towards a point: straight if it is near and the way is free, and else as one walks to any place.
    fn step_to(&mut self, i: usize, (x, y): (f64, f64)) -> Do {
        let (dx, dy) = (x - self.agents.x[i], y - self.agents.y[i]);
        if dx.hypot(dy) < 2.5 {
            if dx.hypot(dy) < 0.15 {
                return Do::Act(REST);
            }
            if let Some(way) = self.free_step(i, dx, dy) {
                return Do::Act(way);
            }
        }
        let grid = self.map.grid;
        let t = grid.tile((x.floor() as i32).clamp(0, grid.w as i32 - 1), (y.floor() as i32).clamp(0, grid.h as i32 - 1)).unwrap();
        self.agents.goal_at[i] = t as i32;
        match self.go(i, t) {
            Some(Do::Act(act)) => Do::Act(act),
            _ => Do::Act(REST),
        }
    }
}
