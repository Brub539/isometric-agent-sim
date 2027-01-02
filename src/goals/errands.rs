//! The parts that many jobs have in common: going somewhere, fetching a load, free hands, a sharp tool, a
//! fire. Each says what to do next, or None when nothing is left to do of it.

use super::*;
use crate::agent::hands::Source;
use crate::agent::weapons::Craft;
use crate::world::mines::Ware;
use crate::world::passage::Who;

/// Tiles from which one sees a heap that is worth fetching, and a fire that is worth going to.
const HEAPS_SEEN: f64 = 8.0;
const FIRES_SEEN: f64 = 12.0;
/// In `agents.seeks`, beside the wares: an edge for its tool.
pub(super) const SHARPER: u8 = 4;
/// Bumping into something for so many ticks in a row means there is no way.
const BUMPS: u8 = 6;

/// Which limit holds where this is won. Coal and what comes from below lie in heaps, where nobody waits for a turn.
fn for_ware(ware: Ware) -> Option<usize> {
    [AT_TREES, AT_ROCK, AT_ORE, AT_ROCK].get(ware as usize).copied()
}

impl World {
    pub(crate) fn now_does(&mut self, i: usize, step: u8) {
        self.agents.goal_step[i] = step;
    }

    /// i goes about making this and nothing else. Can it, here and now?
    pub(super) fn wants_to_make(&mut self, i: usize, what: Craft) -> bool {
        self.agents.makes[i] = 1 + what as u8;
        self.craft(i, self.tile(i)) == Some(what)
    }

    /// The thing that i is on the way to, for what it does next, and which limit holds there.
    fn heads_for(&self, i: usize, there: usize) -> Option<usize> {
        let a = &self.agents;
        match a.goal_step[i] {
            FETCHES_WOOD => return Some(AT_TREES),
            FETCHES_STONE | SHARPENS => return Some(AT_ROCK),
            FETCHES_ORE => return Some(AT_ORE),
            // An ox takes no place at a bed, though it may stand on one that somebody is at.
            FETCHES_TEAM => return None,
            FETCHES_FOOD if self.home_on(there).is_none() => return self.food_use(there),
            _ => {}
        }
        match a.goal[i] {
            MEAL if self.home_on(there).is_none() => self.food_use(there),
            GATHER if a.goal_did[i] == 0 && self.home_on(there).is_none() => self.food_use(there),
            TEND => self.use_of(i, FARM, there),
            SETTLE | MASON => self.use_of(i, BUILD, there),
            _ => None,
        }
    }

    /// Takes one of the places at the thing that i goes to, once it is near. False if all are taken, as far as i
    /// can see from where it is.
    fn has_place_ahead(&mut self, i: usize, there: usize) -> bool {
        if !self.has_limits {
            return true;
        }
        let Some(what) = self.heads_for(i, there) else { return true };
        let ((x, y), (tx, ty)) = (self.map.grid.place(self.ground(i)), self.map.grid.place(there));
        if (x - tx).abs().max((y - ty).abs()) <= KEPT_FROM {
            return self.take_place(i, what, there) || self.is_dying_for(i, what);
        }
        (self.tick + i as i32) % LOOKS_UP != 0
            || self.has_room(i, what, there)
            || self.is_dying_for(i, what)
            || !self.clear_view(self.ground(i), there)
    }

    /// Whoever set out for something in the open and finds all places there taken turns to another of its kind close by:
    /// the next bed, plant or heap. What it is at then is that.
    pub(super) fn finds_it_full(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.has_limits || !matches!(self.agents.goal[i], TEND | MEAL | GATHER) || self.home_on(at).is_some() {
            return None;
        }
        let goal = self.agents.goal[i];
        if goal == GATHER && self.agents.goal_did[i] > 0 {
            return None; // it goes by what it sees from there on
        }
        let what = if goal == TEND { self.use_of(i, FARM, at) } else { self.food_use(at) }?;
        if self.has_room(i, what, at) || self.is_dying_for(i, what) {
            return None;
        }
        if !self.clear_view(self.tile(i), at) {
            return None;
        }
        match self.another_like(i, goal, at) {
            Some(n) => {
                (self.agents.goal_at[i], self.agents.goal_did[i]) = (n as i32, 0);
                None
            }
            None => Some(Do::Stuck),
        }
    }

    /// The nearest thing with a free place that does as well as the one on tile t.
    pub(crate) fn another_like(&self, i: usize, goal: u8, t: usize) -> Option<usize> {
        if goal == TEND {
            let level = self.map.level[t];
            return self.nearest_around(t, LOOKS_AROUND, |n| {
                let bed = self.is_field(n) && self.tiles.plant_at[n] >= 0 && self.plants.care[self.tiles.plant_at[n] as usize] < 0.9;
                (bed || self.map.level[n] == level && self.joins_field(n)) && self.use_of(i, FARM, n).is_some_and(|what| self.has_room(i, what, n))
            });
        }
        let looks = self.things[t].plant;
        self.nearest_around(t, LOOKS_AROUND, |n| {
            let thing = self.things[n];
            let alike = thing.leaves > 0.15 && (looks == crate::agent::views::NOTHING || thing.plant == looks) || thing.heap > 0.15;
            alike && self.home_on(n).is_none() && self.food_use(n).is_some_and(|what| self.has_room(i, what, n))
        })
    }

    /// The nearest place to tile t where this can be won and nobody has to wait for a turn.
    fn ware_with_room(&self, i: usize, ware: Ware, t: usize) -> Option<usize> {
        let what = for_ware(ware)?;
        self.nearest_around(t, LOOKS_AROUND, |n| {
            let wins = match ware {
                Ware::Wood => self.map.wood_at(n),
                Ware::Stone => self.map.mines[n] == crate::world::mines::BOULDERS || self.map.kind[n] == ROCK,
                Ware::Ore => self.map.mines[n] == crate::world::mines::IRON,
                Ware::Earth | Ware::Coal | Ware::Lode => false,
            };
            wins && self.home_on(n).is_none() && (self.has_place_at(i, what, n) || self.has_room(i, what, n))
        })
    }

    /// Where i goes for this: to `there`, or if it sees that others have all the places there, to the next one.
    fn or_beside(&self, i: usize, ware: Ware, there: usize) -> usize {
        let Some(what) = for_ware(ware) else { return there };
        let free = !self.has_limits || self.has_place_at(i, what, there) || self.has_room(i, what, there);
        if free || !self.clear_view(self.ground(i), there) {
            return there;
        }
        self.ware_with_room(i, ware, there).unwrap_or(there)
    }

    /// i stands at a thing where others have all the places. It goes on with another close by.
    pub(super) fn looks_elsewhere(&mut self, i: usize, act: u8) -> Do {
        let t = self.tile(i);
        let other = match act {
            HEW => {
                let Some(ware) = self.ware_at(i, t) else { return Do::Stuck };
                self.ware_with_room(i, ware, t)
            }
            EAT | TAKE | FARM => self.another_like(i, if act == FARM { TEND } else { GATHER }, t),
            _ => None,
        };
        match other {
            Some(n) => {
                if matches!(self.agents.goal[i], TEND | MEAL | GATHER) {
                    self.agents.goal_at[i] = n as i32;
                }
                self.go(i, n).unwrap_or(Do::Stuck)
            }
            None => Do::Stuck,
        }
    }

    /// To where i would rest: to its place at a fire, onto dry ground, or just beside others who rest there already.
    pub(super) fn go_to_rest(&mut self, i: usize, at: usize) -> Option<Do> {
        if !self.has_limits || self.home_on(at).is_some() || self.home_on(self.tile(i)).is_some() {
            return self.go(i, at);
        }
        let here = self.ground(i);
        let ((x, y), (ax, ay)) = (self.map.grid.place(here), self.map.grid.place(at));
        let far = (x - ax).abs().max((y - ay).abs());
        if self.tiles.fire[at] > 0 && far <= KEPT_FROM && !self.take_place(i, AT_FIRE, at) && here != at {
            return Some(Do::Stuck);
        }
        if far <= 1 && self.is_shore(here) {
            return None;
        }
        if self.swims(at) || self.tiles.wet[at] {
            // Nobody rests in the water who can see the shore.
            let shore = self.nearest_around(here, LOOKS_AROUND, |n| self.is_shore(n) && self.clear_view(here, n));
            return match shore {
                Some(n) if self.tile(i) != n => {
                    self.agents.goal_at[i] = n as i32;
                    self.go(i, n)
                }
                _ => None,
            };
        }
        self.go(i, at)
    }

    /// The next step to a tile on foot, or None when i is there.
    pub(super) fn walk_to(&mut self, i: usize, there: usize) -> Option<Do> {
        let there = self.heart(there);
        if !self.has_place_ahead(i, there) {
            return Some(Do::Stuck);
        }
        self.agents.goal_to[i] = there as i32;
        if self.tile(i) == there {
            self.agents.detour[i] = -1;
            self.agents.came[i] |= self.agents.goal_at[i] == there as i32;
            return None;
        }
        if let Some(next) = self.over_a_ladder(i, there) {
            return Some(next);
        }
        let here = self.ground(i);
        let (blocked, detour) = (self.agents.blocked[i], self.agents.detour[i]);
        self.agents.bumps[i] = if blocked { self.agents.bumps[i] + 1 } else { 0 };
        if self.agents.bumps[i] > BUMPS {
            (self.agents.bumps[i], self.agents.detour[i]) = (0, -1);
            return Some(Do::Stuck);
        }
        // It keeps to the way around that it has chosen until it is past.
        let chosen = usize::try_from(detour).ok().filter(|&d| !blocked && d != here);
        if let Some((step, _)) = chosen.and_then(|d| self.way_round(i, here, d, true)) {
            return Some(Do::Act(self.to_the_middle(i, here, step)));
        }
        if blocked || detour >= 0 {
            if let Some((step, past)) = self.way_round(i, here, there, false) {
                self.agents.detour[i] = past as i32;
                return Some(Do::Act(if blocked { step } else { self.to_the_middle(i, here, step) }));
            }
            self.agents.detour[i] = -1;
        }
        self.step_towards(i, there).map(Do::Act)
    }

    /// Ways are worked out for everybody and know nothing of homes that are shut or full. Whoever finds one in
    /// the way looks for a way around it through the few tiles about: the first step, and where that leads.
    /// `near`: only if it gets there through those.
    pub(super) fn way_round(&self, i: usize, here: usize, there: usize, near: bool) -> Option<(u8, usize)> {
        const R: i32 = 3;
        const SIDE: usize = (2 * R + 1) as usize;
        let (x, y) = self.map.grid.place(here);
        let cell = |cx: i32, cy: i32| (cy - y + R) as usize * SIDE + (cx - x + R) as usize;
        let mut steps = [(u16::MAX, 0u8); SIDE * SIDE];
        steps[cell(x, y)] = (0, 0);
        let (mut edge, mut best) = (vec![(x, y)], None::<(f64, u8, usize)>);
        while !edge.is_empty() {
            let mut next = vec![];
            for (cx, cy) in edge {
                let from = self.map.grid.tile(cx, cy).unwrap();
                let (n, first) = steps[cell(cx, cy)];
                for a in 1..AROUND {
                    let (nx, ny) = (cx + STEP_X[a], cy + STEP_Y[a]);
                    if (nx - x).abs() > R || (ny - y).abs() > R || steps[cell(nx, ny)].0 != u16::MAX {
                        continue;
                    }
                    let Some(to) = self.map.grid.tile(nx, ny) else { continue };
                    // Across a corner one gets only if both sides are free.
                    let corner = |cx: i32, cy: i32| self.map.grid.tile(cx, cy).is_some_and(|c| self.passes(from, c, Who::Person(i)));
                    let free = self.passes(from, to, Who::Person(i))
                        && (a % 2 == 1 || corner(nx, cy) || corner(cx, ny));
                    if !free {
                        continue;
                    }
                    let first = if n == 0 { a as u8 } else { first };
                    steps[cell(nx, ny)] = (n + 1, first);
                    if near {
                        if to == there {
                            return Some((first, to));
                        }
                        next.push((nx, ny));
                        continue;
                    }
                    next.push((nx, ny));
                    if to == there || (nx - x).abs() == R || (ny - y).abs() == R {
                        let left = if to == there { Some(0.0) } else { self.way(i, to, there).map(|w| w.0) };
                        let Some(left) = left else { continue };
                        let cost = n as f64 + 1.0 + left;
                        if best.is_none_or(|b| cost < b.0) {
                            best = Some((cost, first, to));
                        }
                    }
                }
            }
            edge = next;
        }
        best.map(|b| (b.1, b.2))
    }

    /// To where somebody stands, up to an arm's length.
    pub(super) fn go_to(&mut self, i: usize, j: usize, near: f64) -> Option<Do> {
        if self.apart2(i, j) <= near * near && !self.walled(self.tile(i), self.tile(j)) {
            return None;
        }
        let there = self.tile(j);
        self.agents.goal_at[i] = there as i32;
        if self.tile(i) == there {
            return None;
        }
        self.go(i, there)
    }

    /// Hands that carry food or water cannot carry a load: one eats it, lays it down or pours it out.
    pub(super) fn free_hands_for_work(&mut self, i: usize) -> Option<Do> {
        if self.agents.pail[i] > 0.0 {
            return Some(Do::Act(POUR));
        }
        if self.agents.held[i] <= 0.0 && self.agents.cask[i] {
            // Home with it, where it is of use.
            let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| h != self.tile(i));
            return Some(home.and_then(|h| self.go(i, h)).unwrap_or(Do::Act(CASK)));
        }
        if self.agents.held[i] <= 0.0 {
            return None;
        }
        let full = (self.agents.energy[i] + self.agents.broth[i]) / self.agents.cap[i];
        if full < 0.9 && self.can(i, EAT_HELD) {
            return Some(Do::Act(EAT_HELD));
        }
        let t = self.tile(i);
        if self.may_store(i, t) {
            return Some(Do::Act(LAY_BY));
        }
        // Something else lies here: a step further there is room.
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| h != t);
        match home {
            Some(h) => self.go(i, h),
            None if self.can(i, EAT_HELD) => Some(Do::Act(EAT_HELD)),
            None => Some(Do::Stuck),
        }
    }

    /// Carries at least so much of a load of this ware, or does the next thing for that.
    pub(super) fn fetch(&mut self, i: usize, ware: Ware, enough: f64) -> Option<Do> {
        if self.ware_of(i) == Some(ware) && self.agents.load[i] >= enough - 1e-6 {
            self.agents.seeks[i] = 0;
            return None;
        }
        if let Some(next) = self.free_hands_for_work(i) {
            return Some(next);
        }
        if self.ware_of(i).is_some_and(|w| w != ware) {
            return Some(Do::Act(PUT_DOWN));
        }
        self.agents.seeks[i] = match ware {
            Ware::Wood => 1,
            Ware::Stone => 2,
            Ware::Ore => 3,
            Ware::Earth => 5,
            Ware::Coal => 7,
            Ware::Lode => return Some(Do::Stuck),
        };
        self.now_does(i, [FETCHES_WOOD, FETCHES_STONE, FETCHES_ORE, WORKS, WALKS][ware as usize]);
        let t = self.tile(i);
        if self.can_win(i, t) {
            return Some(Do::Act(HEW));
        }
        if ware == Ware::Earth {
            return Some(if self.can_dig(i, t) { Do::Act(DIG) } else { Do::Stuck });
        }
        if ware == Ware::Coal {
            let pit = self.pit_with_coal(i).or(self.heap_near(i, ware, HEAPS_SEEN));
            return Some(pit.map_or(Do::Stuck, |n| self.go(i, n).unwrap_or(Do::Stuck)));
        }
        let list = match ware {
            Ware::Wood => &self.map.wood,
            Ware::Stone => &self.map.quarry,
            _ => &self.map.vein,
        };
        let mine = if ware == Ware::Wood { -1 } else { self.agents.mine[i] };
        let grown = usize::try_from(if list[t] >= 0 { list[t] } else { mine }).ok().filter(|&n| n != t);
        // From inside a large building the nearest trees can be those at its own wall.
        let grown = match grown {
            Some(n) if self.core_on(t).is_some() && self.heart(n) == t => {
                self.nearest_around(t, SITE_REACH, |n| self.home_on(n).is_none() && list[n] == n as i32)
            }
            grown => grown,
        };
        let ruin = || self.ruin_near(i, HEAPS_SEEN).filter(|_| ware == Ware::Wood);
        let heap = self.heap_near(i, ware, HEAPS_SEEN).or_else(ruin);
        let far = |n: usize| {
            let ((x, y), (nx, ny)) = (self.map.grid.place(t), self.map.grid.place(n));
            (x - nx).abs().max((y - ny).abs())
        };
        let there = match (heap, grown) {
            // To shoulder a load is quicker than to win one.
            (Some(h), Some(g)) => Some(if far(h) <= far(g) + 4 { h } else { g }),
            (h, g) => h.or(g),
        };
        // Where it is to go people know of some, if there is any.
        let known = || usize::try_from(self.agents.goal_at[i]).ok().and_then(|at| usize::try_from(list[at]).ok()).filter(|&n| n != t);
        match there.or_else(known).map(|n| self.or_beside(i, ware, n)) {
            Some(n) => self.go(i, n).or(Some(Do::Stuck)),
            None => Some(Do::Stuck),
        }
    }

    /// Has a tool at least so sharp, or does the next thing for that.
    pub(super) fn sharpen(&mut self, i: usize, enough: f64) -> Option<Do> {
        if self.agents.tool[i] >= enough {
            if self.agents.seeks[i] == SHARPER {
                self.agents.seeks[i] = 0;
            }
            return None;
        }
        self.agents.seeks[i] = SHARPER;
        self.now_does(i, SHARPENS);
        let t = self.tile(i);
        if self.stones_at(t) {
            if self.ware_of(i).is_some() {
                return Some(Do::Act(PUT_DOWN));
            }
            if let Some(next) = self.free_hands_for_work(i) {
                return Some(next);
            }
            return Some(if self.wants_to_make(i, Craft::Tool) { Do::Act(MAKE) } else { Do::Stuck });
        }
        match usize::try_from(self.map.stones[t]) {
            Ok(n) => self.go(i, n).or(Some(Do::Stuck)),
            Err(_) => Some(Do::Stuck),
        }
    }

    /// Stands at a fire that burns, with ore on its shoulder, or does the next thing for that: to a fire in
    /// sight, home if there is wood by the wall, or into the woods to light one.
    pub(super) fn find_forge(&mut self, i: usize) -> Option<Do> {
        let t = self.tile(i);
        if self.forge(t).is_some() {
            return None;
        }
        let far = |w: &World, n: usize| {
            let ((x, y), (nx, ny)) = (w.map.grid.place(t), w.map.grid.place(n));
            (((x - nx).pow(2) + (y - ny).pow(2)) as f64).sqrt()
        };
        let stacked = |w: &World, n: usize| w.home_on(n).is_some_and(|h| w.homes.what[h] == 0 && w.homes.wood[h] >= 1.0 && w.belongs(i, h));
        let mut best: Option<(f64, usize)> = None;
        let mut weigh = |cost: f64, n: usize| {
            if best.is_none_or(|b| (cost, n) < b) {
                best = Some((cost, n));
            }
        };
        for &f in &self.fires {
            let f = f as usize;
            let away = far(self, f);
            if away <= FIRES_SEEN && self.tiles.fire[f] > (6.0 * away) as i32 && self.may_enter(i, f) {
                weigh(away, f);
            }
        }
        if let Some(h) = usize::try_from(self.agents.home[i]).ok().filter(|&h| stacked(self, h)) {
            weigh(far(self, h) + 2.0, h);
        }
        if self.weather[0] <= 0 {
            if let Some(n) = usize::try_from(self.map.wood[t]).ok().and_then(|n| self.dry_wood(n)) {
                weigh(far(self, n) + 3.0, n);
            }
        }
        let Some((_, there)) = best else { return Some(Do::Stuck) };
        if there != t {
            self.now_does(i, CARRIES);
            return self.go(i, there);
        }
        self.now_does(i, LIGHTS_FIRE);
        Some(if self.can(i, KINDLE) { Do::Act(KINDLE) } else { Do::Stuck })
    }

    /// The nearest dry ground to a tile with wood at hand, to light a fire on: best where more stands than a
    /// few twigs, which the tries alone would use up.
    fn dry_wood(&self, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let grid = self.map.grid;
        let mut found: Option<(i32, usize)> = None;
        for (dx, dy) in (-3i32..=3).flat_map(|dy| (-3i32..=3).map(move |dx| (dx, dy))) {
            let Some(n) = grid.tile(x + dx, y + dy) else { continue };
            let dry = self.map.kind[n] > FRESH && self.map.wood_at(n) && self.tiles.work[n] < 0;
            if !dry || self.home_on(n).is_some() {
                continue;
            }
            let mut thick = self.tiles.trees[n];
            grid.sides(n, |s| thick = thick.max(self.tiles.trees[s]));
            let far = dx.abs().max(dy.abs()) + if thick < A_WOOD { 4 } else { 0 };
            if found.is_none_or(|f| far < f.0) {
                found = Some((far, n));
            }
        }
        found.map(|f| f.1)
    }

    /// The best food that i sees or has at home, for its size and how far that is.
    pub(crate) fn food_near(&self, i: usize, reach: f64) -> Option<usize> {
        let here = self.tile(i);
        let (x, y) = self.map.grid.place(here);
        let looks = self.agents.held_look[i];
        let sees = self.light() > 0.05;
        // What is brought to a store comes from the land, and not from another home.
        let gathers = self.agents.goal[i] == CARRY || self.is_cook(i);
        let reaps = self.has_chores && self.agents.goal[i] == GATHER && self.reaps(i) && (looks < 0 || self.agents.held_dry[i] > MOSTLY);
        let mut best: Option<(f64, usize)> = None;
        let cooks = self.is_cook(i);
        let mut weigh = |t: usize, much: f64, far: f64| {
            let much = if cooks { much * self.within_reach(i, t).map_or(1.0, |(_, food)| self.good_for_all(i, food.toxin)) } else { much };
            let worth = much.min(1.5) / (3.0 + far);
            if much > 0.08 && best.is_none_or(|b| worth > b.0) {
                best = Some((worth, t));
            }
        };
        let fits = |look: u8| look != crate::agent::views::NOTHING && (looks < 0 || looks == look as i8);
        self.each_in_view(here, |t| {
            let (tx, ty) = self.map.grid.place(t);
            let far = (((tx - x).pow(2) + (ty - y).pow(2)) as f64).sqrt();
            if far > reach || self.home_on(t).is_some_and(|h| gathers || !self.belongs(i, h)) {
                return;
            }
            let thing = self.things[t];
            if self.has_limits && self.taken(AT_PLANT, t) > 0 && self.home_on(t).is_none() && self.food_use(t).is_some_and(|what| !self.has_room(i, what, t)) {
                return;
            }
            if reaps && self.home_on(t).is_none() {
                // Who cuts grain goes from ear to ear, and to the fullest first.
                let much = self.grain_at(t);
                if sees && much > WORTH_A_WAY && (looks < 0 || self.agents.held_dry[i] > MOSTLY) && (t == here || self.grows_for_others(i, t) <= 0.0) {
                    weigh(t, much * 0.4, far);
                }
                return;
            }
            let grain = self.agents.held_dry[i] > MOSTLY && looks >= 0 && self.grain_on(t);
            if sees && (fits(thing.plant) || grain) {
                weigh(t, thing.leaves as f64, far);
            }
            if fits(thing.pile) {
                weigh(t, thing.heap as f64, far);
            }
        });
        best.map(|b| b.1)
    }

    /// Holds at least so much food, or does the next thing for that.
    /// Is there food within reach, or near by, that i may take to somebody?
    pub(super) fn finds_food(&self, i: usize, reach: f64) -> bool {
        self.may_take_here(i) || self.food_near(i, reach).is_some_and(|n| n != self.tile(i))
    }

    /// Is that within reach of i where it is, and not somebody else's?
    fn may_take_here(&self, i: usize) -> bool {
        let t = self.tile(i);
        let for_the_store = (self.agents.goal[i] == CARRY || self.is_cook(i)) && self.home_on(t).is_some();
        let there = self.within_reach(i, t).filter(|_| !self.has_had_its_share(i) && !self.others_larder(i, t) && !for_the_store);
        there.is_some_and(|(from, food)| from != Source::Hands && food.amount > 0.03 && self.good_for_all(i, food.toxin) > 0.0) && self.takes_food(i, there)
    }

    pub(super) fn fetch_food(&mut self, i: usize, enough: f64, reach: f64) -> Option<Do> {
        let room = self.arms_full(i);
        if self.agents.held[i] >= enough.min(0.95 * room) - 1e-6 && self.agents.held[i] > 0.0 {
            return None;
        }
        self.now_does(i, FETCHES_FOOD);
        let t = self.tile(i);
        if self.may_take_here(i) {
            if self.agents.load[i] > 0.0 {
                return Some(Do::Act(PUT_DOWN));
            }
            self.agents.goal_to[i] = -1;
            return Some(Do::Act(TAKE));
        }
        // Once it has made for some place it goes there before it looks around again.
        let goes = usize::try_from(self.agents.goal_to[i]).ok().filter(|&n| n != t);
        let goes = goes.filter(|&n| self.things[n].leaves + self.things[n].heap > 0.08);
        match goes.or_else(|| self.food_near(i, reach).filter(|&n| n != t)) {
            Some(n) => self.go(i, n).or(Some(Do::Stuck)),
            None if self.agents.held[i] > 0.1 => None,
            None => Some(Do::Stuck),
        }
    }
}
