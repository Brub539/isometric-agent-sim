//! Going with a cart: into the mine with an empty one, out with a full one, and along the track to the store. Whoever has
//! an ox at hand that can pull has it do the last part.

use super::*;
use crate::goals::mining::HEADS_OUT;
use crate::world::below::SHUT_IN;

impl World {
    /// i is about to go into the mine on tile `at`, or to fetch what lies there. Does it take the cart of its village along?
    pub(super) fn takes_cart(&mut self, i: usize, at: usize) -> bool {
        if !self.tracks || self.agents.rolls[i] >= 0 || self.agents.leads[i] >= 0 {
            return false;
        }
        let Some(k) = self.line_at(i, at) else { return false };
        let (cart, whole) = (&self.lines[k].cart, self.is_whole(k));
        if cart.made < 1.0 || cart.by >= 0 {
            return false;
        }
        let fetches = self.agents.seam[i] <= -2;
        if cart.cell < 0 {
            let (me, (x, y), (u, v)) = ((self.agents.x[i], self.agents.y[i]), self.cart_at(k), self.map.grid.centre(at));
            let round = (x - me.0).hypot(y - me.1) + (x - u).hypot(y - v);
            let at_it = (x - me.0).hypot(y - me.1) <= CART_DETOUR;
            let near = at_it && round <= (me.0 - u).hypot(me.1 - v) + CART_DETOUR;
            if fetches && !whole || !fetches && !near || cart.along > 0.5 && !whole {
                return false;
            }
        } else if fetches && !self.rails_lead_out(cart.cell as usize, at) {
            return false;
        }
        let uid = self.agents.uid[i];
        self.lines[k].cart.by = uid;
        self.agents.rolls[i] = k as i32;
        true
    }

    /// The next thing to do out of doors for i, which goes with a cart. None: on with what it is about without it.
    pub(super) fn roll(&mut self, i: usize, at: usize) -> Option<Do> {
        let k = self.cart_of(i)?;
        if self.lines[k].cart.by != self.agents.uid[i] || self.lines[k].mouth as usize != at || self.lines[k].cart.cell >= 0 {
            // It goes in to where the cart stands.
            return None;
        }
        let whole = self.is_whole(k);
        let (load, lode, along) = (self.lines[k].cart.load, self.lines[k].cart.lode, self.lines[k].cart.along);
        let lies = self.heap_for_cart(at, self.lines[k].village);
        if !whole {
            if load > 0.0 && along < 0.5 {
                return Some(self.at_the_cart(i, k));
            }
            if along > 0.5 || self.agents.goal_had[i] > 0.0 {
                self.leave_cart(k);
            }
            return None;
        }
        let more = lies.is_some_and(|(kind, some)| some >= 0.5 && (load <= 0.0 || kind == lode)) && load < self.cart_holds(i) - 0.5;
        if load > 0.0 && (along > 0.5 || !more) {
            return Some(self.push(i, k, 1.0));
        }
        if load <= 0.0 && self.agents.goal_had[i] > 0.0 {
            self.leave_cart(k);
            return None;
        }
        let worth = lies.is_some_and(|h| h.1 >= HEAP_FOR_A_CART) || self.agents.seam[i] <= -2;
        if worth && load <= 0.0 {
            if let Some(next) = self.fetch_ox(i, k) {
                return Some(next);
            }
        }
        if along > 0.5 {
            return Some(self.push(i, k, -1.0));
        }
        if more && worth {
            return Some(self.at_the_cart(i, k));
        }
        if self.agents.seam[i] <= -2 {
            // Somebody else took it.
            self.agents.seam[i] = -1;
        }
        // Behind an ox nobody goes in.
        if self.agents.leads[i] >= 0 {
            self.unhitch(i);
        }
        None
    }

    fn at_the_cart(&mut self, i: usize, k: usize) -> Do {
        self.now_does(i, LOADS);
        if self.has_cart_at_hand(i, k) {
            return Do::Act(HANDLE);
        }
        let (x, y) = self.cart_at(k);
        let there = self.map.grid.tile(x as i32, y as i32);
        there.and_then(|t| self.go(i, t)).unwrap_or(Do::Act(HANDLE))
    }

    /// Along the track, to the store (1) or to the mine (-1).
    fn push(&mut self, i: usize, k: usize, way: f64) -> Do {
        if !self.has_cart_at_hand(i, k) {
            return self.at_the_cart(i, k);
        }
        self.now_does(i, if way > 0.0 { CARRIES } else { WALKS });
        self.agents.got_on[i] = self.tick;
        self.lines[k].cart.way = way;
        let (last, along) = (self.lines[k].path.len() - 1, self.lines[k].cart.along);
        if way > 0.0 && along >= last as f64 - 0.5 {
            return self.at_the_cart(i, k);
        }
        let here = self.along_track(k, (self.agents.x[i], self.agents.y[i])).unwrap_or(along);
        let to = if way > 0.0 { (here + 0.5).floor() as usize + 1 } else { ((here + 0.5).floor() as usize).saturating_sub(1) };
        let t = self.lines[k].path[to.min(last)] as usize;
        self.go(i, t).unwrap_or_else(|| {
            // It is there. What an ox draws comes up behind it.
            self.lines[k].cart.along = (along + 0.4 * way).clamp(0.0, last as f64);
            Do::Act(REST)
        })
    }

    /// On the way to an ox that could pull the cart, if there is one near.
    fn fetch_ox(&mut self, i: usize, k: usize) -> Option<Do> {
        if self.agents.leads[i] >= 0 || self.tick < self.agents.by_hand[i] || self.lines[k].cart.along < 0.5 {
            return None;
        }
        let (x, y) = self.cart_at(k);
        let t = self.map.grid.tile(x as i32, y as i32)?;
        let p = self.team_at_hand(i, t, false).or_else(|| self.team_at_hand(i, t, true)).filter(|&p| self.teams.load[p] <= 0.0)?;
        let a = self.team_stands(p)?;
        if (self.animals.x[a] - x).hypot(self.animals.y[a] - y) > OX_NEAR {
            return None;
        }
        self.now_does(i, FETCHES_TEAM);
        if self.gap2(i, a) > 1.5 * 1.5 {
            return match self.go(i, self.animal_tile(a)) {
                None | Some(Do::Stuck) => {
                    self.agents.by_hand[i] = self.tick + GIVES_UP;
                    None
                }
                next => next,
            };
        }
        self.hitch(i, p, t).then_some(Do::Act(REST))
    }

    /// Below ground: with a load on its shoulder i goes to its cart as long as there is room in that, and so does whoever
    /// is done. None: on with the digging, or out.
    pub(super) fn cart_below(&mut self, i: usize, lode: u8, done: bool) -> Option<Do> {
        let k = self.cart_of(i)?;
        let (cell, load) = (self.lines[k].cart.cell, self.lines[k].cart.load);
        let here = self.agents.below[i];
        let room = lode > 0 && (load <= 0.0 || self.lines[k].cart.lode == lode) && load < PUSHED - 0.5;
        if cell < 0 || !room && !done {
            return None;
        }
        if here == cell {
            if room {
                self.now_does(i, LOADS);
                return Some(Do::Act(HANDLE));
            }
            return None;
        }
        match self.way_below(i, -1.0, |c| c as i32 == cell) {
            Some((first, _)) => Some(self.step_or_cut(i, first)),
            None => {
                // The roof has come down between the two.
                self.leave_cart(k);
                None
            }
        }
    }

    /// The next block on the way out for somebody with a cart: along the rails.
    pub(super) fn rails_from(&self, i: usize, c: usize) -> Option<usize> {
        let k = self.cart_of(i).filter(|&k| self.lines[k].cart.cell == c as i32)?;
        let b = &self.below;
        if b.out[c] == SHUT_IN || b.out[c] == 0 || !self.rails_lead_out(c, self.lines[k].mouth as usize) {
            return None;
        }
        let mut next = None;
        b.around(c, |d, _| {
            if next.is_none() && b.out[d] < b.out[c] && self.rails_lead_out(d, self.lines[k].mouth as usize) {
                next = Some(d);
            }
        });
        next
    }

    /// Does i go with a cart that has ore in it and can get it somewhere? One that it stands at below comes out empty too,
    /// for whoever waits for it at the entrance.
    pub(super) fn brings_a_cart(&self, i: usize) -> bool {
        let Some(k) = self.cart_of(i) else { return false };
        let cell = self.lines[k].cart.cell;
        if cell >= 0 && self.agents.below[i] == cell {
            return true;
        }
        let at_hand = self.is_below(i) && self.lines[k].cart.cell >= 0 || self.has_cart_at_hand(i, k) && self.is_whole(k);
        self.lines[k].cart.load > 0.0 && at_hand
    }

    /// From below it goes out with what it has.
    pub(super) fn heads_out(&mut self, i: usize) {
        if self.is_below(i) {
            self.agents.goal_had[i] = HEADS_OUT;
        }
    }
}
