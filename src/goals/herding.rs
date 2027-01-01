//! How people keep animals: a pen near home, animals brought there on a rope, time spent with them, and the
//! one that is eaten. All of it is chosen like anything else that people do.

use super::offers::WORKS_FROM;
use super::*;
use crate::world::animals::FLEEING;
use crate::world::mines::Ware;

/// Ticks for which one follows an animal that won't be caught.
const FOLLOWS_FOR: i32 = 260;

impl World {
    /// Could i put animal k on a rope and bring it home?
    pub fn may_be_herded(&self, i: usize, k: usize) -> bool {
        let w = &self.animals;
        let housed = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t)).is_some_and(|h| self.belongs(i, h));
        let free = w.led[k] < 0 || w.led[k] == self.agents.uid[i];
        let at_home = self.is_our_animal(i, k) && self.is_at_home(i, k);
        let others = w.owner[k] >= 0 && !self.is_our_animal(i, k);
        self.circle.on && self.set.has(HERDS) && !others && housed && self.is_livestock(k) && w.food[k] > 0.0 && free && !at_home
    }

    /// Is this one game for i? What a family keeps it slaughters. To hunt what others keep is theft, as it is to empty their
    /// larder: nobody happens to do it, and only the starving set out for it.
    pub(crate) fn is_game(&self, i: usize, k: usize) -> bool {
        let led = self.drives && self.animals.led[k] >= 0 && self.animals.led[k] != self.agents.uid[i];
        self.animals.owner[k] < 0 && !led || self.agents.energy[i] + self.agents.broth[i] < STARVING * self.agents.cap[i]
    }

    /// Is animal k where it is to stay: in the pen, or without one near home?
    fn is_at_home(&self, i: usize, k: usize) -> bool {
        match self.pen_of(i).filter(|&p| self.pen_stands(p) >= 1.0) {
            Some(p) => self.pen_around(self.animal_tile(k)) == Some(p),
            None => {
                let (x, y) = self.map.grid.centre(self.agents.home[i].max(0) as usize);
                (self.animals.x[k] - x).hypot(self.animals.y[k] - y) <= RANGE
            }
        }
    }

    /// Is there anything to do of this at home, as far as i knows?
    pub(crate) fn could_husband(&self, i: usize, goal: u8, t: usize) -> bool {
        if !self.circle.on || !self.set.has(HERDS) || !self.set.has(WALLS) {
            return false;
        }
        match goal {
            MAKE_PEN => match self.pen_of(i) {
                Some(p) => self.next_rail(p, (self.agents.x[i], self.agents.y[i])).is_some(),
                None => self.home_on(t).is_some_and(|h| self.homes.strength[h] >= HUT && self.homes.no_pen[h] <= self.tick && !self.takes_no_more(OF_PENS, t)),
            },
            KEEP_ANIMALS => !self.herd_at_home(i).is_empty(),
            SLAUGHTER => self.to_slaughter(&self.herd_at_home(i)).is_some(),
            _ => false,
        }
    }

    /// Goes on with the fence until it is closed, or until patience runs out.
    pub(super) fn make_pen(&mut self, i: usize) -> Do {
        let pen = self.pen_at_work(i).or_else(|| if self.keeps_up(i) { None } else { self.lay_out_pen(i) });
        let Some(p) = pen else { return Do::Stuck };
        let Some(n) = self.rail_for(i, p) else { return Do::Done };
        // Where the trees are it takes a whole load, and then uses that up.
        let empty = self.agents.load[i] < self.rail_wood() - 1e-6 || self.ware_of(i) != Some(Ware::Wood);
        if empty || self.agents.seeks[i] == 1 {
            if let Some(next) = self.fetch(i, Ware::Wood, 1.0) {
                return next;
            }
        }
        self.now_does(i, CARRIES);
        // It goes on with a piece that it has begun.
        let begun = usize::try_from(self.agents.aims[i]).ok().filter(|&n| self.agents.laid[i] > 0.0 && self.may_set_rail(i, n));
        let n = begun.unwrap_or(n);
        if self.may_set_rail(i, n) {
            if self.agents.aims[i] != n as i32 {
                (self.agents.aims[i], self.agents.laid[i]) = (n as i32, 0.0);
            }
            self.now_does(i, WORKS);
            return Do::Act(SET_RAIL);
        }
        if self.at_hand(self.ground(i), n) {
            // Somebody or some animal stands there. It waits a moment.
            self.agents.goal_did[i] += 1;
            self.shoo(i, n);
            return if self.agents.goal_did[i] > FOLLOWS_FOR { Do::Stuck } else { Do::Act(REST) };
        }
        self.go(i, n).unwrap_or(Do::Stuck)
    }

    /// Follows the animal until it can be held, and leads it home.
    pub(super) fn bring_home(&mut self, i: usize, at: usize) -> Do {
        let Ok(a) = usize::try_from(self.agents.goal_row[i]) else { return Do::Stuck };
        let there = a < self.animals.len() && self.animals.uid[a] == self.agents.goal_who[i] && self.animals.food[a] > 0.0;
        if !there {
            return Do::Stuck;
        }
        if self.animals.led[a] == self.agents.uid[i] {
            self.now_does(i, LEADS);
            self.agents.got_on[i] = self.tick;
            let pen = self.pen_of(i).filter(|&p| self.pen_stands(p) >= 1.0);
            let goal = match pen {
                Some(p) => self.in_pen(p),
                None => match usize::try_from(self.agents.home[i]) {
                    Ok(home) => self.beside_home(home),
                    Err(_) => return Do::Stuck,
                },
            };
            if self.drives && self.tile(i) != goal {
                // Not over cliffs and through water, where it can't follow.
                let to = pen.and_then(|p| self.before_gate(p)).unwrap_or(goal);
                let near = self.gap_to(i, to) < 2.5;
                if !near && ((self.tick + i as i32) % LOOKS_FOR_WAY == 0 || self.agents.aims[i] < 0) {
                    self.agents.aims[i] = self.way_ahead(self.animal_tile(a), to, a).map_or(-1, |t| t as i32);
                }
                if let Some(t) = usize::try_from(self.agents.aims[i]).ok().filter(|&t| !near && t != self.tile(i)) {
                    self.agents.goal_at[i] = goal as i32;
                    return self.go(i, t).unwrap_or(Do::Act(REST));
                }
            }
            if self.is_at_home(i, a) && (pen.is_none() || self.tile(i) == goal || self.agents.blocked[i]) {
                return self.work(i, ROPES);
            }
            return self.go(i, goal).unwrap_or(Do::Act(REST));
        }
        if self.is_our_animal(i, a) && self.is_at_home(i, a) {
            return Do::Done;
        }
        if !self.may_be_herded(i, a) || self.tick - self.agents.goal_since[i] > FOLLOWS_FOR {
            return Do::Stuck;
        }
        // While it runs there is no holding it, but it tires sooner than whoever walks after it.
        if self.at_rope(i).is_some() && self.animals.mode[a] != FLEEING {
            return self.work(i, ROPES);
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        if self.sees(i, x, y, self.sight()).is_some() {
            let there = self.animal_tile(a);
            self.agents.goal_at[i] = there as i32;
            return self.go(i, there).unwrap_or(Do::Act(REST));
        }
        self.go(i, at).unwrap_or(Do::Stuck)
    }

    /// Free ground beside a home, or the home itself.
    pub fn beside_home(&self, home: usize) -> usize {
        self.nearest_around(home, 3, |n| n != home && self.map.kind[n] > FRESH && self.home_on(n).is_none() && self.work_on(n).is_none()).unwrap_or(home)
    }

    /// Spends a while among the animals of the family, and has milk where one gives any.
    pub(super) fn look_after(&mut self, i: usize) -> Do {
        if self.agents.goal_did[i] >= KEEPS_FOR {
            return Do::Done;
        }
        let herd = self.herd_at_home(i);
        let hungry = self.agents.gut[i] < 0.9 * GUT * self.agents.mass[i];
        if !(hungry && herd.iter().any(|&a| self.gives_milk(a))) && !herd.is_empty() {
            if let Some(next) = self.make_hay(i, herd.len()) {
                return next;
            }
        }
        let far = |a: usize| self.gap2(i, a);
        let nearest = |all: &mut dyn Iterator<Item = usize>| all.min_by(|&a, &b| far(a).total_cmp(&far(b)).then(a.cmp(&b)));
        let milch = nearest(&mut herd.iter().copied().filter(|&a| hungry && self.gives_milk(a)));
        // The wildest first: those are the ones that have to get used to people.
        let wildest = herd.iter().copied().filter(|&a| self.animals.calm[a] < TAME);
        let Some(a) = milch.or_else(|| nearest(&mut wildest.into_iter())).or_else(|| nearest(&mut herd.iter().copied())) else {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        };
        if milch == Some(a) && far(a) <= REACH * REACH && self.can(i, DRINK_UP) {
            return self.work(i, DRINK_UP);
        }
        if far(a) > if milch == Some(a) { REACH * REACH } else { (0.6 * USED_TO).powi(2) } {
            if let Some(next) = self.go(i, self.animal_tile(a)) {
                return next;
            }
        }
        self.now_does(i, WAITS);
        self.agents.goal_did[i] += 1;
        self.agents.got_on[i] = self.tick;
        Do::Act(REST)
    }

    /// Cuts grass while it stands high, and brings it to the stack, until there is enough for the winter.
    fn make_hay(&mut self, i: usize, animals: usize) -> Option<Do> {
        let stack = self.hay_place(i)?;
        let has = self.agents.hay[i];
        let full = has >= 0.95 * HAY_LOAD * self.agents.mass[i];
        let enough = self.tiles.hay[stack] + has >= HAY_EACH * animals as f64;
        if !full && !enough && self.agents.age[i] >= WORKS_FROM {
            if let Some(t) = self.meadow_near(stack, i) {
                if let Some(next) = self.free_hands_for_work(i) {
                    return Some(next);
                }
                self.now_does(i, WORKS);
                if self.tile(i) == t {
                    return Some(Do::Act(MOW));
                }
                if let Some(next) = self.go(i, t) {
                    return Some(next);
                }
            }
        }
        if has <= 0.0 {
            return None;
        }
        self.now_does(i, CARRIES);
        if self.tile(i) == stack {
            return Some(Do::Act(STACK_HAY));
        }
        Some(self.go(i, stack).unwrap_or(Do::Act(STACK_HAY)))
    }

    /// Picks the one that the family can best do without, brings it down and takes the meat.
    pub(super) fn slaughter(&mut self, i: usize) -> Do {
        if self.agents.goal_row[i] < 0 {
            let herd = self.herd_at_home(i);
            let Some(a) = self.to_slaughter(&herd) else { return Do::Stuck };
            let uid = self.animals.uid[a];
            (self.agents.goal_row[i], self.agents.goal_who[i], self.agents.stalks[i]) = (a as i32, uid, uid);
            self.agents.goal_at[i] = self.animal_tile(a) as i32;
        }
        self.chase(i)
    }
}
