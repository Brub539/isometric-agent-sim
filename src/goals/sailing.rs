//! Going by boat, and building, loading and unloading one: what comes next, tick by tick. Which boat, which shore
//! and whether at all is chosen elsewhere: by the mind, for the goals of its own that boats have, and by the
//! legs, which take a boat that lies there anyway where that is less trouble than walking or swimming.

use super::*;
use crate::agent::senses::{Near, Senses};
use crate::brain::notebook::Notebook;
use crate::world::mines::Ware;
use crate::world::owners::Right;
use crate::world::shores::Landing;

/// Tiles from which goods that came by boat are carried home.
const CARRIES_HOME: f64 = 30.0;
/// The share of what lies at home that one takes along.
const TAKES_ALONG: f64 = 0.5;
/// Loads of wood that make it worth going to a boat that is being built.
const LUMBER: f64 = 0.6;

impl World {
    pub(super) fn tiles_between(&self, t: usize, n: usize) -> f64 {
        let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(n));
        (((x - u).pow(2) + (y - v).pow(2)) as f64).sqrt()
    }

    /// Where i can stand on dry land beside boat b, the nearest to it; or the water that it floats on.
    pub(super) fn beside_boat(&self, i: usize, b: usize) -> usize {
        let t = self.boat_tile(b);
        if self.boats.parts[b][HULL] < 1.0 {
            return t;
        }
        let (grid, here, (x, y)) = (self.map.grid, self.ground(i), self.map.grid.place(t));
        let mut best = None;
        for a in 1..AROUND {
            let Some(n) = grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            let level = (self.map.level[n] - self.map.level[t]).abs();
            if self.map.footing_kind(n) <= FRESH
                || level > MAX_STEP as i8
                || self.tiles.work[n] >= 0
            {
                continue;
            }
            let far = self.tiles_between(here, n) + if a % 2 == 0 { 0.5 } else { 0.0 };
            if best.is_none_or(|k: (f64, usize)| far < k.0) {
                best = Some((far, n));
            }
        }
        best.map_or(t, |k| k.1)
    }

    /// The next step to boat b, or None when i can reach it.
    pub(super) fn go_to_boat(&mut self, i: usize, b: usize) -> Option<Do> {
        if self.beside(i, b) {
            return None;
        }
        let there = self.beside_boat(i, b);
        // Nobody swims out to sea after a boat that others took or that drifted off.
        let out = self.boats.parts[b][HULL] >= 1.0 && self.map.footing_kind(there) <= FRESH;
        if out && (self.boats.crew[b] > 0 || self.away_from_boat(i, b) > SWIMS_AFTER) {
            return Some(Do::Stuck);
        }
        self.walk_to(i, there)
    }

    /// The next thing to do to get ashore on tile `land` with boat b, or None when i stands there or near.
    pub(super) fn voyage(&mut self, i: usize, b: usize, land: usize) -> Option<Do> {
        self.agents.ashore[i] = land as i32;
        if self.agents.boat[i] != b as i32 {
            let near = self.tiles_between(self.ground(i), land) <= 1.5;
            if near {
                return None;
            }
            if let Some(next) = self.go_to_boat(i, b) {
                return Some(next);
            }
            if !self.beside(i, b) || self.seats_left(b) <= 0 {
                self.boats.missed[b][BENCH] += 0.5;
                return Some(Do::Stuck);
            }
            return Some(Do::Act(BOARD));
        }
        let t = self.boat_tile(b);
        let there = self.tiles_between(t, land) <= 1.5 && self.quay(i, b).is_some();
        if there {
            return Some(Do::Act(STEP_OUT));
        }
        match self.helmsman(b) {
            Some(j) if j != i => {
                // Somebody else steers. At the shore that this one goes to all get off.
                let lands = usize::try_from(self.boats.to[b]).is_ok_and(|to| to == t);
                if lands && self.quay(i, b).is_some() {
                    return Some(Do::Act(STEP_OUT));
                }
            }
            _ => {
                let Some(l) = self.landing_on(land) else { return self.put_in(i, b) };
                if self.water_way(t, l.water as usize, self.boats.parts[b][HULL]).is_none() {
                    return self.put_in(i, b);
                }
                (self.boats.helm[b], self.boats.to[b]) = (i as i32, l.water as i32);
                if self.boats.tied[b] {
                    if self.others_come(i, b) {
                        self.now_does(i, WAITS);
                        return Some(Do::Act(REST));
                    }
                    self.boats.tied[b] = false;
                }
            }
        }
        self.agents.got_on[i] = self.tick;
        Some(Do::Act(self.lends_a_hand(i, b)))
    }

    /// There is no way to where i wanted to go: off the boat, at the nearest shore.
    fn put_in(&mut self, i: usize, b: usize) -> Option<Do> {
        if self.quay(i, b).is_some() {
            return Some(Do::Act(STEP_OUT));
        }
        let t = self.boat_tile(b);
        let (l, _) = self.landing_near(self.shores.basin[t], t)?;
        if self.agents.ashore[i] == l.land as i32
            || self.water_way(t, l.water as usize, self.boats.parts[b][HULL]).is_none()
        {
            return Some(Do::Act(REST));
        }
        self.voyage(i, b, l.land as usize)
    }

    /// Is anybody on the way who wants to come along, and has i not waited long enough?
    pub(super) fn others_come(&mut self, i: usize, b: usize) -> bool {
        let a = &self.agents;
        let comes = |j: usize| {
            j != i
                && a.energy[j] > 0.0
                && a.boat[j] < 0
                && a.vessel[j] == self.boats.number[b]
                && (a.helps[j] == a.uid[i] || a.goal[i] == FISHING && a.goal[j] == FISHING)
                && self.away_from_boat(j, b) <= CREW_FROM
        };
        let some = self.seats_left(b) > 0 && (0..a.len()).any(comes);
        if self.boats.waits[b] < 0 {
            self.boats.waits[b] = self.tick;
        }
        some && self.tick - self.boats.waits[b] < WAITS_FOR_CREW
    }

    /// What there is to do for i in a boat under way: bail, row, or let the wind and the current do it.
    pub(super) fn lends_a_hand(&mut self, i: usize, b: usize) -> u8 {
        let water = self.boats.water[b];
        // One bails and the others row, unless it is about to go down.
        let bails = (0..self.agents.len())
            .filter(|&j| {
                j != i && self.agents.boat[j] == b as i32 && self.agents.last_action[j] == BAIL
            })
            .count();
        if water > 0.75
            || water > BAIL_FIRST && bails == 0
            || water > 0.08 && bails == 0 && self.goes_well(i, b)
        {
            self.now_does(i, WORKS);
            return BAIL;
        }
        if self.goes_well(i, b) || self.agents.age[i] < offers::WORKS_FROM {
            self.now_does(i, SAILS);
            return REST;
        }
        self.now_does(i, ROWS);
        ROW
    }

    /// Do wind and current bring boat b on well enough for i to rest?
    fn goes_well(&self, i: usize, b: usize) -> bool {
        let t = self.boat_tile(b);
        let Ok(to) = usize::try_from(self.boats.to[b]) else { return true };
        let able = self.able(b);
        let Some(next) = self.next_water(t, to, able.long).filter(|_| t != to) else {
            return false;
        };
        let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(next));
        let far = (((u - x).pow(2) + (v - y).pow(2)) as f64).sqrt().max(1.0);
        let way = ((u - x) as f64 / far, (v - y) as f64 / far);
        let (wind, stream) = (self.air.now, self.current(t));
        let pushed =
            way.0 * (stream.0 + WINDAGE * wind[0]) + way.1 * (stream.1 + WINDAGE * wind[1]);
        let patient = if self.set.has(NATURE) { self.agents.patient[i] } else { 0.5 };
        self.under_sail(&able, self.burdened(b), way) + pushed
            >= between(GOES_WELL, 1.0 - patient).min(GOES_WELL[0])
    }

    /// Is there a boat at hand with which the way to tile `there` is less trouble? The boat, and where to land.
    pub(super) fn by_boat(&self, i: usize, there: usize) -> Option<(usize, usize)> {
        let here = self.ground(i);
        if !self.boating
            || self.boats.len() == 0
            || self.tiles_between(here, there) < TOO_NEAR_TO_SAIL as f64
        {
            return None;
        }
        let b = self.boat_for(i)?;
        let v = &self.boats;
        let able = self.able(b);
        let free = v.parts[b][HULL] >= 1.0 && v.crew[b] < able.seats && self.helmsman(b).is_none();
        if !free
            || self.boat_right(i, b) == Right::Theirs
            || v.water[b] > 0.5
            || self.weather[0] > 0
            || self.away_from_boat(i, b) > CREW_FROM
        {
            return None;
        }
        let t = self.boat_tile(b);
        let (l, rest) = self.landing_near(self.shores.basin[t], there)?;
        if rest > 0.6 * self.tiles_between(here, there) {
            return None;
        }
        let on_foot = self.cost(i, here, there);
        // Walking to the boat, tying it up, and maybe coming back for it one day.
        let ashore = self.cost(i, here, self.beside_boat(i, b)) + 6.0 + 1.3 * rest;
        let least = 0.5 * self.tiles_between(t, l.water as usize) / HULL_SPEED * BASE_SPEED * self.walks_at;
        if (ashore + least) * WORTH_BOARDING >= on_foot {
            return None;
        }
        let (_, ticks, blown) = self.voyage_cost(b, t, l.water as usize)?;
        let all = ashore + self.ticks_in_grass(ticks, blown);
        (all * WORTH_BOARDING < on_foot).then_some((b, l.land as usize))
    }

    /// Ticks in a boat as tiles of level grass: half for the time and half for the effort, like any step on foot.
    fn ticks_in_grass(&self, ticks: f64, blown: bool) -> f64 {
        let pace = BASE_SPEED * self.walks_at * SPEED[GRASS as usize];
        let effort =
            if blown { 0.0 } else { ROW_COST / (WALK_COST * EFFORT[GRASS as usize] * pace) };
        0.5 * ticks * pace * (1.0 + effort)
    }

    /// The next step to a tile, on foot or by a boat that i took on the way, or None when i is there.
    pub(crate) fn go(&mut self, i: usize, there: usize) -> Option<Do> {
        // Whoever is at something with a boat keeps that one in mind, and walks the rest.
        let busy = needs_boat(self.agents.goal[i]) && self.agents.boat[i] < 0;
        if !self.boating || self.boats.len() == 0 || busy {
            return self.walk_to(i, there);
        }
        let to = self.heart(there);
        if let Some(b) = self.aboard(i) {
            if self.tile(i) == to {
                return None;
            }
            self.agents.goal_to[i] = to as i32;
            let t = self.boat_tile(b);
            let land = match usize::try_from(self.agents.ashore[i])
                .ok()
                .filter(|&n| self.landing_on(n).is_some())
            {
                // On the way there already.
                Some(n)
                    if self.agents.vessel[i] == self.boats.number[b]
                        && self.near_landing(b, n, to) =>
                {
                    n
                }
                _ => match self.landing_near(self.shores.basin[t], to) {
                    Some((l, _)) => l.land as usize,
                    None => return self.put_in(i, b),
                },
            };
            self.agents.vessel[i] = self.boats.number[b];
            return self.voyage(i, b, land);
        }
        if self.agents.goal_to[i] != to as i32 {
            // A new leg: legs look for the least trouble.
            let boats = self.by_boat(i, to);
            (self.agents.vessel[i], self.agents.ashore[i]) =
                boats.map_or((-1, -1), |(b, land)| (self.boats.number[b], land as i32));
        }
        self.agents.goal_to[i] = to as i32;
        if let (Some(b), Ok(land)) = (self.vessel(i), usize::try_from(self.agents.ashore[i])) {
            if self.tile(i) != to {
                match self.voyage(i, b, land) {
                    Some(Do::Stuck) | None => {
                        (self.agents.vessel[i], self.agents.ashore[i]) = (-1, -1)
                    }
                    next => {
                        self.agents.goal_to[i] = to as i32;
                        return next;
                    }
                }
            }
        }
        self.walk_to(i, there)
    }

    /// Is landing n still about as near to tile `to` as any?
    fn near_landing(&self, b: usize, n: usize, to: usize) -> bool {
        let best = self.landing_near(self.shores.basin[self.boat_tile(b)], to);
        best.is_some_and(|(_, far)| self.tiles_between(n, to) <= far + 2.0)
    }

    // The goals.

    /// To a shore, by boat.
    pub(super) fn sail(&mut self, i: usize, at: usize) -> Do {
        let Some(b) = self.vessel(i) else { return Do::Stuck };
        if self.agents.goal_did[i] > 0
            && self.agents.boat[i] < 0
            && self.agents.last_action[i] == STEP_OUT
        {
            return Do::Done;
        }
        self.voyage(i, b, at).unwrap_or(if self.agents.goal_did[i] > 0 {
            Do::Done
        } else {
            Do::Stuck
        })
    }

    /// The next part of a boat, or mending it.
    pub(super) fn build_boat(&mut self, i: usize, at: usize) -> Do {
        let known = self.vessel(i);
        if let Some(b) = known {
            let stands = self.boats.parts[b].iter().sum::<f64>() + self.boats.sound[b].floor();
            if self.agents.goal_did[i] > 0
                && (stands > self.agents.goal_had[i] || !self.wants_work(b))
            {
                return Do::Done;
            }
            if self.aboard(i).is_some() {
                return self.put_in(i, b).unwrap_or(Do::Stuck);
            }
        }
        if let Some(next) = self.sharpen_first(i, PICK) {
            return next;
        }
        let has = if self.ware_of(i) == Some(Ware::Wood) { self.agents.load[i] } else { 0.0 };
        let begun = self.agents.seeks[i] != 1 && has > 0.0;
        if has < 1e-6 || !begun && has < LUMBER {
            return self.fetch(i, Ware::Wood, 1.0).unwrap_or(Do::Stuck);
        }
        self.agents.seeks[i] = 0;
        self.now_does(i, CARRIES);
        let Some(b) = known else {
            if let Some(next) = self.walk_to(i, at) {
                return next;
            }
            if self.landing_on(at).is_none() {
                return Do::Stuck;
            }
            let b = self.lay_keel(i, at);
            self.agents.vessel[i] = self.boats.number[b];
            self.agents.goal_had[i] = 1.0;
            return Do::Act(SHIPWRIGHT);
        };
        if let Some(next) = self.go_to_boat(i, b) {
            return next;
        }
        self.now_does(i, WORKS);
        Do::Act(SHIPWRIGHT)
    }

    /// What it was before, to tell when a part is in.
    pub(super) fn boat_stands(&self, b: usize) -> f64 {
        self.boats.parts[b].iter().sum::<f64>() + self.boats.sound[b].floor()
    }

    /// Food, wood or stone into the boat: what there is at the chosen place, until there is no more room or no more of it.
    pub(super) fn load_boat(&mut self, i: usize, at: usize) -> Do {
        let Some(b) = self.vessel(i) else { return Do::Stuck };
        if self.aboard(i).is_some() {
            return Do::Act(STOW);
        }
        let did = self.agents.goal_did[i] > 0;
        let (able, cargo) = (self.able(b), self.cargo(b));
        let full = cargo + 0.3 >= able.room;
        let end = if did { Do::Done } else { Do::Stuck };
        let laden =
            |w: &World| w.agents.load[i] >= 0.95 || w.agents.held[i] >= 0.9 * w.arms_full(i);
        let home = self.home_on(at).filter(|&h| self.belongs(i, h));
        if !laden(self) {
            if full && self.agents.load[i] + self.agents.held[i] <= 0.0 && !self.agents.cask[i] {
                return end;
            }
            let food = self.things[at].leaves + self.things[at].heap > 0.08;
            let carries = self.agents.load[i] + self.agents.held[i] > 0.0;
            let next = if let Some(h) = home {
                self.fetch_from_home(i, at, h)
            } else if food && !carries && self.tiles_between(self.tile(i), at) > 3.0 {
                self.now_does(i, FETCHES_FOOD);
                self.go(i, at)
            } else if food || self.agents.held[i] > 0.0 && self.agents.goal_step[i] == FETCHES_FOOD {
                match self.fetch_food(i, f64::MAX, 5.0) {
                    Some(Do::Stuck) if self.agents.held[i] > 0.2 => None,
                    next => next,
                }
            } else if self.map.wood_at(at) {
                self.fetch(i, Ware::Wood, 1.0)
            } else if self.map.quarry[at] == at as i32 || self.map.kind[at] == ROCK || self.map.mines[at] == crate::world::mines::BOULDERS {
                self.fetch(i, Ware::Stone, 1.0)
            } else if carries {
                None
            } else {
                return end;
            };
            match next {
                Some(Do::Stuck)
                    if self.agents.load[i] + self.agents.held[i] > 0.0 || self.agents.cask[i] => {}
                Some(Do::Stuck) => return end,
                Some(next) => return next,
                None => {}
            }
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go_to_boat(i, b) {
            return next;
        }
        if full && !self.agents.cask[i] {
            self.boats.missed[b][HOLD_BELOW] += 1.0;
            // No room for it: it stays on the shore.
            return if self.agents.load[i] > 0.0 { Do::Act(PUT_DOWN) } else { Do::Done };
        }
        Do::Act(STOW)
    }

    /// A barrel, if one stands there, and food into it or into the arms, but never more than a part of what lies there.
    fn fetch_from_home(&mut self, i: usize, at: usize, h: usize) -> Option<Do> {
        let pile = self.tiles.pile[at];
        let held = self.agents.held[i];
        let more =
            held < TAKES_ALONG * (pile + held) && held < 0.95 * self.arms_full(i) && pile > 0.1;
        let cask = !self.agents.cask[i] && self.homes.barrels[h] >= 1.0 && held <= 0.0;
        if !more && held <= 0.0 {
            return if cask {
                self.walk_to(i, at).or(Some(Do::Act(CASK)))
            } else if self.agents.cask[i] {
                None
            } else {
                Some(Do::Stuck)
            };
        }
        if !more {
            return None;
        }
        if let Some(next) = self.walk_to(i, at) {
            return Some(next);
        }
        if self.agents.load[i] > 0.0 {
            return Some(Do::Act(PUT_DOWN));
        }
        if cask {
            return Some(Do::Act(CASK));
        }
        self.now_does(i, FETCHES_FOOD);
        if self.can(i, TAKE) {
            Some(Do::Act(TAKE))
        } else {
            None
        }
    }

    /// Out of the boat, and home if that is near.
    pub(super) fn unload_boat(&mut self, i: usize) -> Do {
        let Some(b) = self.vessel(i) else { return Do::Stuck };
        if self.aboard(i).is_some() {
            return self.put_in(i, b).unwrap_or(Do::Stuck);
        }
        let did = self.agents.goal_did[i] > 0;
        let t = self.tile(i);
        let salted = self.agents.salt[i] > 0.0 && self.salt_home(i, b).is_some();
        let laden = self.agents.load[i] > 0.0 || self.agents.held[i] > 0.0 || self.agents.cask[i] || salted;
        if laden {
            let home = usize::try_from(self.agents.home[i])
                .ok()
                .filter(|&h| self.tiles_between(self.boat_tile(b), h) <= CARRIES_HOME);
            self.now_does(i, CARRIES);
            let Some(h) = home else {
                // Far from home it goes on a heap by the shore.
                if self.agents.load[i] > 0.0 {
                    return Do::Act(PUT_DOWN);
                }
                if self.agents.held[i] > 0.0 && self.may_store(i, t) {
                    return Do::Act(LAY_BY);
                }
                return if self.agents.cask[i] {
                    Do::Act(CASK)
                } else if self.can(i, EAT_HELD) {
                    Do::Act(EAT_HELD)
                } else {
                    Do::Done
                };
            };
            if let Some(next) = self.walk_to(i, h) {
                return next;
            }
            if self.agents.held[i] > 0.0 {
                return if self.can(i, LAY_BY) { Do::Act(LAY_BY) } else { Do::Done };
            }
            if self.agents.cask[i] {
                return Do::Act(CASK);
            }
            if self.agents.load[i] <= 0.0 {
                return if self.wants_to_make(i, crate::agent::weapons::Craft::Salting) { Do::Act(MAKE) } else { Do::Done };
            }
            return if self.may_stack(i, t) { Do::Act(LAY_BY) } else { Do::Act(PUT_DOWN) };
        }
        if self.to_unload(i, b) < 0.05 {
            return if did { Do::Done } else { Do::Stuck };
        }
        if let Some(next) = self.go_to_boat(i, b) {
            return next;
        }
        Do::Act(UNSTOW)
    }

    /// What i would take out of boat b. Rods and bait stay in it, with their barrel, and so does salt that nobody at
    /// home needs.
    pub(super) fn to_unload(&self, i: usize, b: usize) -> f64 {
        let v = &self.boats;
        let salt = if self.salt_home(i, b).is_some() { v.lots[b][LOT_SALT] } else { 0.0 };
        v.wood[b] + v.stone[b] + v.ore[b] + v.food[b] + self.casks(b).food + salt
    }

    /// The home of i, if it is near boat b and has room for more salt.
    fn salt_home(&self, i: usize, b: usize) -> Option<usize> {
        let h = usize::try_from(self.agents.home[i]).ok().filter(|&h| self.tiles_between(self.boat_tile(b), h) <= CARRIES_HOME)?;
        self.home_on(h).filter(|&k| self.homes.salt[k] + 0.2 < SALT_ROOM)
    }

    // What a mind is told.

    /// The boat at hand and what it is like, or else the nearest shore to build one on; and some shores that it could
    /// go to, with how the wind lies on the way.
    pub fn sense_boats(&self, i: usize, book: &Notebook, out: &mut Senses) {
        if !self.boating || self.agents.age[i] < offers::WORKS_FROM {
            return;
        }
        let here = self.tile(i);
        let ours = |b: usize| self.boat_right(i, b) != Right::Theirs;
        let ice = self.ice_first(i);
        if let Some(t) = ice.filter(|_| !self.boat_for(i).is_some_and(ours)) {
            let near = self.offer(out, BOAT_AT, (i, here), t, t == here || self.clear_view(here, t));
            out.places[BOAT_AT][P_FISH] = near * self.ice_spot(i).map_or(0.0, |k| k.1.min(1.5) as f32);
            return;
        }
        let Some(b) = self.boat_for(i) else {
            if let Some(l) = self.landing_by(here).filter(|l| self.tiles.home[l.land as usize] < 0) {
                let near = self.offer(out, BOAT_AT, (i, here), l.land as usize, true);
                out.places[BOAT_AT][P_ACROSS] = near;
                out.places[BOAT_AT][P_FISH] = near * self.fish_from(l.water as usize, 1.0);
            }
            return;
        };
        let stand =
            if self.aboard(i).is_some() { self.boat_tile(b) } else { self.beside_boat(i, b) };
        let near = self.offer(
            out,
            BOAT_AT,
            (i, here),
            stand,
            stand == here || self.clear_view(here, stand),
        );
        let (able, v) = (self.able(b), &self.boats);
        let theirs = self.boat_right(i, b) == Right::Theirs;
        let place = &mut out.places[BOAT_AT];
        let done = v.parts[b][HULL] >= 1.0;
        place[P_BOAT] =
            near * if done { (0.4 + 0.12 * able.long) as f32 } else { (0.3 * v.begun[b]) as f32 };
        place[P_CARGO] = near * (self.cargo(b) / able.room.max(1.0)).min(1.0) as f32;
        place[P_FISH] = near * self.fish_from(self.boat_tile(b), able.long);
        if let Some((t, worth)) = self.ice_spot(i).filter(|_| ice.is_some()) {
            place[P_FISH] = crate::agent::places::nearness(self.cost(i, here, t)) * worth.min(1.5) as f32;
        }
        place[P_LACKS] = near * if done { 1.0 - v.sound[b] as f32 } else { 1.0 };
        place[if theirs { P_OTHERS_OWN } else { P_FAMILYS }] = near;
        if done
            && self.seats_left(b) + self.aboard(i).is_some() as i32 > 0
            && self.shores.basin[self.boat_tile(b)] >= 0
        {
            self.see_shores(i, b, theirs, book, out);
        }
    }

    /// Some shores of this water: the one nearest home, if that is some way off, and others drawn by lot.
    fn see_shores(&self, i: usize, b: usize, theirs: bool, book: &Notebook, out: &mut Senses) {
        let (here, t) = (self.tile(i), self.boat_tile(b));
        let all = &self.shores.ports[self.shores.basin[t] as usize];
        if all.is_empty() {
            return;
        }
        let mut lot = (self.agents.uid[i] as u64) << 32 ^ self.tick as u64 ^ 0x5EA5_1DE0_0000_0001;
        let mut draw = |n: usize| {
            lot = (lot ^ lot >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            lot = (lot ^ lot >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
            lot ^= lot >> 31;
            (lot % n as u64) as usize
        };
        let home = usize::try_from(self.agents.home[i]).ok();
        let first = home
            .and_then(|h| self.landing_near(self.shores.basin[t], h))
            .filter(|k| k.1 <= SEES_BOATS)
            .map(|k| k.0);
        let mut picked: Vec<Landing> = vec![];
        for l in first.into_iter().chain((0..3 * SHORES).map(|_| all[draw(all.len())])) {
            let apart = |k: &Landing| self.tiles_between(k.land as usize, l.land as usize) >= 6.0;
            if picked.len() < SHORES
                && self.tiles_between(t, l.land as usize) >= TOO_NEAR_TO_SAIL as f64
                && picked.iter().all(apart)
            {
                picked.push(l);
            }
        }
        out.near.truncate(SITES - picked.len());
        for l in picked {
            let Some((_, ticks, blown)) = self.voyage_cost(b, t, l.water as usize) else {
                continue;
            };
            let land = l.land as usize;
            let near = crate::agent::places::nearness(0.5 * self.ticks_in_grass(ticks, blown));
            let mut place = [0.0; PLACE];
            // What it is like there nobody sees from here, but the land shows from the water, and some know it.
            (place[P_NEAR], place[P_RECALLED], place[P_ACROSS]) =
                (near, !self.clear_view(here, land) as u8 as f32, 1.0);
            place[P_TAIL] = self.tail_wind(t, land).clamp(-1.5, 1.5) as f32;
            place[P_TREES] = near * self.tiles.trees[land] as f32;
            place[P_GRASS] = near * self.tiles.grass[land] as f32;
            place[P_OTHERS] = self.others_at(i, land);
            for old in book.food(self).filter(|old| self.tiles_between(old.tile, land) < 6.0) {
                place[P_FOOD_WAS] = place[P_FOOD_WAS].max(near * old.much);
                place[P_AGO] = old.ago;
            }
            place[P_HARM_WAS] = book.harm_near(self, land);
            place[P_MINE] =
                home.is_some_and(|h| self.tiles_between(h, land) <= SEES_BOATS) as u8 as f32;
            place[P_BOAT] = (0.4 + 0.12 * self.boats.parts[b][HULL]) as f32;
            place[P_OTHERS_OWN] = theirs as u8 as f32;
            out.near.push(Near { tile: l.land, place, can: [false, false, false, true, false] });
        }
    }
}
