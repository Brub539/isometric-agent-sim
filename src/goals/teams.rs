//! How cattle that a family keeps come to work: somebody teaches one to pull, and makes a plow and a sledge. And how a field is
//! tended and a harvest brought in with a team, by whoever has one at hand. Catching them, pens and hay are in herding.rs.

use super::*;
use crate::agent::weapons::Craft;
use crate::world::animals::{FLEEING, ROAMING};
use crate::world::goods::Spot;
use crate::world::mines::Ware;
use crate::world::teams::*;

/// What is still missing before the cattle of a family work all year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lacks {
    Teaching,
    Plow,
    Sledge,
}

/// Along a line, by the numbers of the steps.
const EAST: u8 = 1;
const WEST: u8 = 5;
/// Grain within reach of a sledge that makes it worth to fetch it.
const WORTH_A_SLEDGE: f64 = 8.0;
/// Tiles around the reaper within which it cuts for the sledge.
const CUTS_AROUND: f64 = 6.0;

impl World {
    /// The cattle of i's family that are big enough to work.
    fn oxen(&self, i: usize) -> Vec<usize> {
        let mut all = self.herd_at_home(i);
        all.retain(|&a| self.strength(a) > 0.1);
        all
    }

    /// What comes next for i, or None when nothing is missing, or when its family has no cattle.
    pub fn lacks(&self, i: usize) -> Option<Lacks> {
        let oxen = self.oxen(i);
        if oxen.is_empty() {
            return None;
        }
        let gear = self
            .team_of(self.agents.house[i])
            .map_or([0.0; 2], |p| [self.teams.plow[p], self.teams.sledge[p]]);
        let ready = oxen.iter().filter(|&&a| self.animals.taught[a] >= BROKEN_IN).count();
        if ready == 0 {
            Some(Lacks::Teaching)
        } else if self.harvests && gear[1] < WORN_GEAR && self.is_ripe() {
            // While there is grain to bring in that comes first.
            Some(Lacks::Sledge)
        } else if gear[0] < WORN_GEAR {
            Some(Lacks::Plow)
        } else if self.harvests && gear[1] < WORN_GEAR {
            Some(Lacks::Sledge)
        } else if ready < TEAM_HOLDS.min(oxen.len()) {
            Some(Lacks::Teaching)
        } else {
            None
        }
    }

    /// Where families see to their animals by themselves, those who are half grown do their share.
    fn teaches_from(&self) -> i32 {
        if self.farms {
            HIRED_FROM
        } else {
            ADULT
        }
    }

    /// Could i set about that now?
    pub(super) fn could_break_in(&self, i: usize) -> bool {
        if !self.drafts
            || !self.set.has(HERDS)
            || self.agents.age[i] < self.teaches_from()
            || self.light() < 0.2
        {
            return false;
        }
        match self.lacks(i) {
            None => false,
            Some(Lacks::Teaching) => self.pupil(i).is_some(),
            Some(Lacks::Plow | Lacks::Sledge) => {
                self.map.wood[self.tile(i)] >= 0 || self.has_wood(i, 0.05)
            }
        }
    }

    /// Does the next of these things, and that one only.
    pub(super) fn break_in(&mut self, i: usize) -> Do {
        let Some(what) = self.lacks(i) else { return Do::Done };
        let began = self.agents.goal_had[i] as u8;
        if began > 0 && began != 1 + what as u8 {
            return Do::Done;
        }
        self.agents.goal_had[i] = (1 + what as u8) as f64;
        match what {
            Lacks::Teaching => self.teach(i),
            Lacks::Plow => self.make_gear(i, Craft::Plow),
            Lacks::Sledge => self.make_gear(i, Craft::Sledge),
        }
    }

    fn make_it(&mut self, i: usize, what: Craft) -> Do {
        self.now_does(i, WORKS);
        if self.wants_to_make(i, what) {
            self.agents.got_on[i] = self.tick;
            Do::Act(MAKE)
        } else {
            Do::Stuck
        }
    }

    fn make_gear(&mut self, i: usize, what: Craft) -> Do {
        if self.agents.tool[i] < CARVES {
            if let Some(next) = self.sharpen(i, 0.6) {
                return next;
            }
        }
        if let Some(next) = self.fetch(i, Ware::Wood, 0.05) {
            return next;
        }
        self.now_does(i, CARRIES);
        if !self.is_by_home(i) {
            let Ok(home) = usize::try_from(self.agents.home[i]) else { return Do::Stuck };
            return self.go(i, self.beside_home(home)).unwrap_or(Do::Stuck);
        }
        self.make_it(i, what)
    }

    fn is_by_home(&self, i: usize) -> bool {
        usize::try_from(self.agents.home[i]).is_ok_and(|home| {
            let (x, y) = self.map.grid.centre(home);
            (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= BY_HOME
        })
    }

    /// The nearest of i's cattle that has still to learn, or the one it is teaching.
    fn pupil(&self, i: usize) -> Option<usize> {
        let w = &self.animals;
        let free = |a: usize| {
            w.taught[a] < BROKEN_IN
                && w.errand[a] == IDLES
                && (w.led[a] < 0 || w.led[a] == self.agents.uid[i])
        };
        let on_rope = |a: usize| w.led[a] != self.agents.uid[i];
        self.oxen(i).into_iter().filter(|&a| free(a)).min_by(|&a, &b| {
            (on_rope(a), -w.taught[a], self.gap2(i, a))
                .partial_cmp(&(on_rope(b), -w.taught[b], self.gap2(i, b)))
                .unwrap()
        })
    }

    /// Has it walk on a rope, and pull, and stop, until it knows what is wanted.
    fn teach(&mut self, i: usize) -> Do {
        let Some(a) = self.pupil(i) else { return Do::Stuck };
        (self.agents.goal_row[i], self.agents.goal_who[i]) = (a as i32, self.animals.uid[a]);
        if self.animals.led[a] == self.agents.uid[i]
            || self.gap2(i, a) <= REACH * REACH && self.animals.mode[a] != FLEEING
        {
            return self.make_it(i, Craft::Lesson);
        }
        let there = self.animal_tile(a);
        self.agents.goal_at[i] = there as i32;
        self.go(i, there).unwrap_or(Do::Act(REST))
    }

    /// Can i do this piece of work here and now?
    pub(crate) fn can_do_for_team(&self, i: usize, what: Craft) -> bool {
        match what {
            _ if !self.drafts => false,
            Craft::Plow | Craft::Sledge => {
                self.is_by_home(i) && self.agents.tool[i] >= CARVES && self.has_wood(i, 1e-3)
            }
            Craft::Lesson => self.taught_by(i).is_some(),
            _ => false,
        }
    }

    /// The animal that i is teaching, if it can lay hands on it.
    fn taught_by(&self, i: usize) -> Option<usize> {
        let a = usize::try_from(self.agents.goal_row[i]).ok()?;
        let same = a < self.animals.len()
            && self.animals.uid[a] == self.agents.goal_who[i]
            && self.animals.food[a] > 0.0;
        let near = same && self.gap2(i, a) <= ROPE_BREAKS * ROPE_BREAKS;
        (near && self.agents.goal[i] == BREAK_IN && self.is_our_animal(i, a)).then_some(a)
    }

    /// A tick of it. Returns the energy it took.
    pub(crate) fn work_for_team(&mut self, i: usize, t: usize, what: Craft) -> f64 {
        self.agents.worked[i] = true;
        if what == Craft::Lesson {
            let Some(a) = self.taught_by(i) else { return 0.0 };
            let w = &mut self.animals;
            (w.led[a], w.led_row[a], w.mode[a]) = (self.agents.uid[i], i as i32, ROAMING);
            let shown = self.oxen(i).into_iter().any(|b| self.animals.taught[b] >= BROKEN_IN);
            let faster = if shown { BESIDE_ANOTHER } else { 1.0 };
            let more = faster * self.pace_at(i, FIELDWORK) / TAUGHT_IN;
            self.practise(i, FIELDWORK);
            self.learns(a, more, self.agents.uid[i], t);
            return WORK_COST;
        }
        let p = self.begin_team(self.agents.house[i]);
        let some = (JOINERS * GEAR_WOOD).min(self.agents.load[i]);
        self.use_wood(i, some);
        let done = JOINERS * self.pace_at(i, WOODWORK);
        self.practise(i, WOODWORK);
        self.blunt(i, CARVING);
        let gear =
            if what == Craft::Plow { &mut self.teams.plow[p] } else { &mut self.teams.sledge[p] };
        *gear = (*gear + done).min(1.0);
        WORK_COST
    }

    /// Whoever sets out to tend a field where much waits for a plow takes a team there, if there is one at hand: it walks
    /// behind the plow, line after line, until nothing is left or the animals have to rest. None if this is work by hand.
    pub(super) fn tend_with_team(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.drafts || self.teams.house.is_empty() {
            return None;
        }
        let Ok(p) = usize::try_from(self.agents.leads[i]) else {
            return self.fetch_team(i, at, true);
        };
        let (goal_at, here, at) = (at, self.ground(i), self.works_around(i));
        let was = usize::try_from(self.agents.furrow[i]).ok();
        let next = was.filter(|&t| t != here && self.wants_plow(i, p, t));
        let next =
            next.or_else(|| self.next_furrow(i, p, at)).or_else(|| self.next_furrow(i, p, goal_at));
        // No line is left that is worth the way, or there is no way to it.
        let Some(t) = next.filter(|&t| was != Some(t) || self.tick <= self.teams.by[p]) else {
            self.unhitch(i);
            self.agents.goal_did[i] += 1;
            return Some(Do::Done);
        };
        if was != Some(t) {
            let ((x, y), (u, v)) = (self.map.grid.place(here), self.map.grid.place(t));
            self.teams.by[p] =
                self.tick + GETS_THERE[0] + GETS_THERE[1] * (x - u).abs().max((y - v).abs());
        }
        self.agents.furrow[i] = t as i32;
        self.agents.got_on[i] = self.tick;
        self.now_does(i, PLOWS);
        if t == here {
            // Across this very tile, along the line.
            let way = DX[self.agents.facing[i] as usize];
            let east =
                if way == 0.0 { self.agents.x[i] < self.map.grid.centre(t).0 } else { way > 0.0 };
            return Some(Do::Act(if east { EAST } else { WEST }));
        }
        Some(self.go(i, t).unwrap_or(Do::Done))
    }

    /// On the way to a team that is worth fetching, and out with it.
    fn fetch_team(&mut self, i: usize, at: usize, plow: bool) -> Option<Do> {
        // Whoever has begun by hand goes on by hand.
        if self.agents.goal_did[i] > 0 || self.tick < self.agents.by_hand[i] {
            return None;
        }
        let p = self.team_at_hand(i, at, plow)?;
        let worth = if plow {
            self.waits_for_plow(i, p, self.works_around(i)) || self.waits_for_plow(i, p, at)
        } else {
            self.grain_around(at) + self.heaped_on(at) > WORTH_A_SLEDGE || self.waits_for_more(p)
        };
        if !worth {
            return None;
        }
        if self.agents.load[i] > 0.0 {
            return Some(Do::Act(PUT_DOWN));
        }
        self.now_does(i, FETCHES_TEAM);
        let a = self.team_stands(p)?;
        if self.gap2(i, a) > 1.5 * 1.5 {
            // Whoever can't get to the animals does without them for a while, instead of giving up the work.
            return match self.go(i, self.animal_tile(a)) {
                None | Some(Do::Stuck) => {
                    self.agents.by_hand[i] = self.tick + GIVES_UP;
                    None
                }
                next => next,
            };
        }
        self.hitch(i, p, at).then_some(Do::Act(REST))
    }

    /// Ripe grain on the tiles around t that a sledge gets to.
    fn grain_around(&self, t: usize) -> f64 {
        if !self.harvests || !self.is_ripe() {
            return 0.0;
        }
        let (x, y) = self.map.grid.place(t);
        let reach = CUTS_AROUND as i32;
        let tiles =
            (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (x + dx, y + dy)));
        tiles.filter_map(|(x, y)| self.map.grid.tile(x, y)).map(|t| self.grain_at(t)).sum()
    }

    /// Whoever sets out to bring in ripe grain takes a sledge along, loads it, and sends it home. The animals know the way,
    /// and come back for more as long as somebody is there who cuts.
    pub(super) fn reap_with_team(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.drafts
            || self.teams.house.is_empty()
            || !self.harvests
            || !self.is_ripe()
            || self.home_on(at).is_some()
        {
            return None;
        }
        self.load_with_team(i, at)
    }

    /// Grain that lies out of doors on tile t.
    fn heaped_on(&self, t: usize) -> f64 {
        let food = self.tiles.pile_look[t] >= 0 && self.tiles.pile_look[t] != MEAT as i8;
        if food && self.home_on(t).is_none() {
            self.tiles.pile[t]
        } else {
            0.0
        }
    }

    /// Whoever is to bring food to a store from a field or a heap takes a sledge, if there is one at hand and it is worth
    /// it. It loads that, sends it to the store, and has done as many pieces of work as it would have been ways.
    pub(super) fn carry_with_team(&mut self, i: usize, laden: f64) -> Option<Do> {
        let food = self.agents.errand[i] == Good::Food as u8;
        if !self.drafts || self.teams.house.is_empty() || !food || !self.harvests {
            return None;
        }
        let leads = usize::try_from(self.agents.leads[i]).ok();
        if leads.is_none() && laden >= WORTH_CARRYING {
            return None;
        }
        let from = Spot::from(self.agents.errand_from[i]).and_then(|s| self.tile_of(s));
        let from = from.filter(|&t| self.home_on(t).is_none())?;
        let was = leads.map_or(0.0, |p| self.teams.load[p]);
        let next = self.load_with_team(i, from);
        if leads.is_some() && self.agents.leads[i] < 0 && was > 0.0 {
            self.brought_by_sledge(i, was);
            return Some(Do::Done);
        }
        next
    }

    fn load_with_team(&mut self, i: usize, at: usize) -> Option<Do> {
        let Ok(p) = usize::try_from(self.agents.leads[i]) else {
            let next = self.fetch_team(i, at, false);
            // It was not worth it, or the sledge is on its way: by hand.
            return next;
        };
        self.agents.got_on[i] = self.tick;
        if self.teams.load[p] >= SLEDGE - 0.5 {
            self.unhitch(i);
            self.agents.goal_did[i] += 1;
            return None;
        }
        self.now_does(i, LOADS);
        if self.agents.goal_did[i] == 0 {
            if let Some(next) = self.go(i, at) {
                return Some(next);
            }
        }
        match self.fetch_food(i, f64::MAX, CUTS_AROUND) {
            Some(Do::Act(act)) => {
                self.now_does(i, LOADS);
                Some(Do::Act(act))
            }
            _ => {
                self.unhitch(i);
                Some(Do::Done)
            }
        }
    }
}
