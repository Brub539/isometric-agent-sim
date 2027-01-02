//! Going below: for a load of ore, to prop up what others dug, or to lay rails. Whoever is after anything else first
//! comes out again.

use super::*;
use crate::agent::weapons::Craft;
use crate::world::below::digging::OUTSIDE;
use crate::world::below::SHUT_IN;
use crate::world::mines::Ware;

/// Loads of wood that one brings along for props, rails and torches, and what is little enough to begin with.
const BRINGS: f64 = 1.0;
const ENOUGH: f64 = 0.45;
/// Blocks of soft rock on the way from which on the careful bring props.
const RISKY: u16 = 2;
/// In `agents.goal_had`: it has what it came for, or there is nothing to be had.
pub(super) const HEADS_OUT: f64 = 2.0;

impl World {
    pub(super) fn is_mining(goal: u8) -> bool {
        matches!(goal, MINE | SHORE_UP | LAY_TRACK)
    }

    /// The way in at tile `at` that i is after: where its seam lies behind, or else the first.
    fn door_at(&self, i: usize, at: usize) -> Option<usize> {
        let seam = self.agents.seam[i];
        let here = |d: &crate::world::below::ways::Door| d.tile as usize == at;
        let doors = &self.below.doors;
        let by_seam = doors.iter().position(|d| here(d) && seam >= 0 && d.finds.iter().flatten().any(|f| f.cell == seam));
        by_seam.or_else(|| doors.iter().position(here))
    }

    /// The seam that i would go for behind this way in, if nobody said which: whatever is nearest.
    fn some_seam(&self, i: usize, door: usize) -> i32 {
        let finds = &self.below.doors[door].finds[crate::world::below::ways::head_class(self.agents.pick_of[i])];
        finds.iter().filter(|f| f.cell >= 0).min_by_key(|f| f.ticks).map_or(-1, |f| f.cell)
    }

    pub(super) fn mine(&mut self, i: usize, at: usize) -> Do {
        if self.is_below(i) {
            return self.mine_below(i);
        }
        if self.agents.seam[i] <= -2 && self.agents.load[i] <= 0.0 {
            self.takes_cart(i, at);
            match (self.cart_of(i).map(|k| self.lines[k].cart.cell), self.door_at(i, at)) {
                // Somebody has left it below: that comes first.
                (Some(cell), Some(door)) if cell >= 0 => return self.go_in(i, at, door),
                (Some(_), _) if self.agents.goal_had[i] == HEADS_OUT => self.agents.goal_had[i] = 0.0,
                _ => {}
            }
        }
        if let Some(next) = self.roll(i, at) {
            return next;
        }
        if self.agents.lode[i] > 0 && self.agents.load[i] > 0.0 {
            return self.bring_ore(i);
        }
        if self.agents.goal_had[i] > 0.0 {
            return Do::Done;
        }
        if self.agents.seam[i] <= -2 {
            // It lies at the entrance already.
            if let Some(next) = self.free_hands_for_work(i) {
                return next;
            }
            if self.ware_of(i).is_some() {
                return Do::Act(PUT_DOWN);
            }
            if let Some(next) = self.go(i, at) {
                return next;
            }
            let there = self.ore_at(FIRST_LODE + (-2 - self.agents.seam[i]) as u8, at) >= 0.5;
            if there {
                return Do::Act(HANDLE);
            }
            if !self.miners {
                return Do::Stuck;
            }
            // Somebody else took it. Behind this way in there may be more.
            self.agents.seam[i] = -1;
        }
        let Some(door) = self.door_at(i, at) else { return Do::Stuck };
        let finds = &self.below.doors[door].finds;
        let known = |seam: i32| seam >= 0 && finds.iter().flatten().any(|f| f.cell == seam);
        if !known(self.agents.seam[i]) {
            // Others got there first, or there is a better way in by now: to more of the same, or to what else there is.
            let was = usize::try_from(self.agents.seam[i]).map_or(HOLLOW, |c| self.below.rock[c]);
            let class = crate::world::below::ways::head_class(self.agents.pick_of[i]);
            let same = was.checked_sub(FIRST_LODE).map_or(-1, |k| finds[class].get(k as usize).map_or(-1, |f| f.cell));
            self.agents.seam[i] = if same >= 0 { same } else { self.some_seam(i, door) };
        }
        let seam = self.agents.seam[i];
        if self.agents.iron[i].min(1.0) >= self.agents.pick_of[i] + 0.2 {
            self.agents.pick[i] = self.agents.pick[i].min(PICK_LEAST); // the old head comes off for a better one
        }
        let Some(find) = self.below.doors[door].finds.iter().flatten().find(|f| f.cell == seam && seam >= 0).copied() else {
            return Do::Stuck;
        };
        // First a pickaxe, then light, and whoever is careful brings props where they will be wanted.
        if self.agents.pick[i] < 2.0 * PICK_LEAST {
            if self.agents.tool[i] < PICK {
                if let Some(next) = self.sharpen(i, 0.9) {
                    return next;
                }
            }
            if !self.has_wood(i, ENOUGH) {
                return self.fetch_wood(i);
            }
        }
        if self.agents.pick[i] < 0.9 && self.agents.makes[i] == 1 + Craft::Pick as u8 || self.agents.pick[i] < 2.0 * PICK_LEAST {
            if self.wants_to_make(i, Craft::Pick) {
                return self.work(i, MAKE);
            }
            self.agents.makes[i] = 0;
        }
        let props = find.soft >= RISKY && self.agents.careful[i] > 0.4;
        let dark = self.agents.torch[i] < 0.5 * TORCH;
        if (props && !self.has_wood(i, ENOUGH)) || (dark && !self.has_wood(i, TORCH_WOOD)) {
            return self.fetch_wood(i);
        }
        if self.takes_cart(i, at) {
            if let Some(next) = self.roll(i, at) {
                return next;
            }
        }
        self.go_in(i, at, door)
    }

    /// Wood for a handle, for light and for props: off the pile of its village or of its home if that is nearer than any
    /// trees it knows of.
    fn fetch_wood(&mut self, i: usize) -> Do {
        if !self.miners {
            return self.fetch(i, Ware::Wood, BRINGS).unwrap_or(Do::Stuck);
        }
        let t = self.ground(i);
        let far = |n: usize| {
            let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(n));
            (x - u).abs().max((y - v).abs())
        };
        let trees = usize::try_from(self.map.wood[t]).map_or(i32::MAX, far);
        match self.woodpile_for(i).map(|h| self.homes.tile[h] as usize) {
            Some(n) if far(n) < trees && self.agents.load[i] <= 0.0 => {
                self.now_does(i, FETCHES_WOOD);
                if self.is_beside(t, n) {
                    return Do::Act(HANDLE);
                }
                self.go(i, n).unwrap_or(Do::Act(HANDLE))
            }
            _ => self.fetch(i, Ware::Wood, BRINGS).unwrap_or(Do::Stuck),
        }
    }

    /// The home with wood to spare that i may take some of for its work below.
    pub(crate) fn woodpile_for(&self, i: usize) -> Option<usize> {
        let store = self.village_of(i).and_then(|v| self.storehouse(v));
        let own = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        store.into_iter().chain(own).find(|&h| self.homes.wood[h] >= 1.0 + BRINGS)
    }

    /// To the way in, and through it, with whatever has to be dug away first.
    fn go_in(&mut self, i: usize, at: usize, door: usize) -> Do {
        self.now_does(i, if self.agents.load[i] > 0.0 { CARRIES } else { WALKS });
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if let Some(next) = self.free_hands_for_work(i) {
            return next;
        }
        let cell = self.below.doors[door].cell as usize;
        if self.below.rock[cell] != HOLLOW && !self.may_dig(cell) {
            // Somebody has built there since.
            self.below.doors[door].forget();
            return Do::Stuck;
        }
        self.agents.face[i] = cell as i32;
        self.now_does(i, DIGS);
        Do::Act(if self.below.rock[cell] == HOLLOW { INTO } else { CUT })
    }

    pub(super) fn step_or_cut(&mut self, i: usize, next: usize) -> Do {
        self.agents.face[i] = next as i32;
        let hollow = self.below.rock[next] == HOLLOW;
        self.now_does(i, if hollow { DEEP } else { DIGS });
        Do::Act(if hollow { INTO } else { CUT })
    }

    /// The first step to the nearest block that is right, and that block.
    pub(super) fn way_below(&self, i: usize, grade: f64, right: impl Fn(usize) -> bool) -> Option<(usize, usize)> {
        let mut found = None;
        self.explore(self.agents.below[i] as usize, grade, |c, _, first, _| {
            if right(c) {
                found = Some((first, c));
            }
            found.is_some()
        });
        found
    }

    fn grade(&self, i: usize) -> f64 {
        if self.agents.pick[i] >= PICK_LEAST { self.agents.pick_of[i] } else { -1.0 }
    }

    fn mine_below(&mut self, i: usize) -> Do {
        let c = self.agents.below[i] as usize;
        let lode = if self.agents.load[i] > 0.0 { self.agents.lode[i] } else { 0 };
        if self.goes_on(i) {
            return Do::Act(INTO);
        }
        // One load is what a back carries. Where rails lead all the way out a cart takes more.
        let fetches = self.agents.seam[i] <= -2;
        let done = fetches || self.agents.goal_had[i] == HEADS_OUT || self.grade(i) < 0.0;
        if let Some(next) = self.cart_below(i, lode, done) {
            return next;
        }
        let laden = lode > 0 && (self.tracks || !(self.agents.cart[i] < CART && self.rails_out(c)));
        if fetches || laden || self.agents.goal_had[i] > 0.0 && lode == 0 || self.grade(i) < 0.0 {
            self.agents.goal_had[i] = HEADS_OUT;
        }
        if self.agents.goal_had[i] == HEADS_OUT {
            return self.climb_out(i);
        }
        if self.wants_props(c) && self.has_wood(i, PROPS_WOOD) {
            self.now_does(i, SETS_PROPS);
            return Do::Act(SHORE);
        }
        let seam = usize::try_from(self.agents.seam[i]).ok().filter(|&s| self.below.rock[s] >= FIRST_LODE);
        let seam = seam.filter(|&s| lode == 0 || self.below.rock[s] == lode);
        // While it cuts at the seam it need not look for the way again.
        if seam.is_some_and(|s| self.agents.face[i] == s as i32 && self.agents.last_action[i] == CUT) {
            self.now_does(i, DIGS);
            return Do::Act(CUT);
        }
        let grade = self.grade(i);
        let next = match seam {
            Some(s) => self.way_below(i, grade, |d| d == s),
            None => {
                // It is worked out: more of the same may lie beside it.
                let kind = if lode > 0 { lode } else { self.agents.lode[i] };
                self.way_below(i, grade, |d| kind > 0 && self.below.rock[d] == kind && self.near_block(c, d))
            }
        };
        match next {
            Some((first, there)) => {
                self.agents.seam[i] = there as i32;
                self.step_or_cut(i, first)
            }
            None => {
                self.agents.goal_had[i] = HEADS_OUT;
                self.climb_out(i)
            }
        }
    }

    /// Is i between two blocks, with the next one still free? Then it goes on.
    fn goes_on(&mut self, i: usize) -> bool {
        let face = self.agents.face[i];
        let free = face == OUTSIDE || usize::try_from(face).is_ok_and(|c| self.below.hollow(&self.map, c) && self.below.water[c] == 0);
        let on = self.agents.steps_in[i] > 0.0 && self.agents.last_action[i] == INTO && free;
        if !on && self.agents.last_action[i] == INTO {
            self.agents.steps_in[i] = 0.0;
        }
        on
    }

    fn near_block(&self, c: usize, d: usize) -> bool {
        let ((t, z), (n, y)) = (self.below.place(c), self.below.place(d));
        let ((ax, ay), (bx, by)) = (self.map.grid.place(t), self.map.grid.place(n));
        (ax - bx).abs().max((ay - by).abs()).max((z - y).abs()) <= 3
    }

    /// The shortest way out of doors, and through fallen rock if there is no other.
    pub(super) fn climb_out(&mut self, i: usize) -> Do {
        let c = self.agents.below[i] as usize;
        self.now_does(i, if self.agents.load[i] > 0.0 { CARRIES } else { DEEP });
        if self.goes_on(i) {
            return Do::Act(INTO);
        }
        if self.below.opens_to(&self.map, c).is_some() {
            self.agents.face[i] = OUTSIDE;
            return Do::Act(INTO);
        }
        if let Some(next) = self.rails_from(i, c) {
            self.agents.face[i] = next as i32;
            return Do::Act(INTO);
        }
        let b = &self.below;
        if b.out[c] != SHUT_IN {
            let mut next = c;
            b.around(c, |d, _| {
                if b.out[d] < b.out[next] {
                    next = d;
                }
            });
            if next != c {
                self.agents.face[i] = next as i32;
                return Do::Act(INTO);
            }
        }
        // Shut in: with the bare hands if need be.
        let way = self.way_below(i, self.agents.pick_of[i].max(0.0), |d| self.below.out[d] != SHUT_IN);
        match way {
            Some((first, _)) => self.step_or_cut(i, first),
            None => Do::Act(REST),
        }
    }

    /// To where the ore on its shoulder is of use: metal to a fire, everything else home.
    fn bring_ore(&mut self, i: usize) -> Do {
        // Whoever is paid for it brings it to the store, and finds the coal for a better edge there.
        let store = self.works_for(i).and_then(|v| self.storehouse(v));
        let own = usize::try_from(self.agents.home[i]).ok().and_then(|h| self.home_on(h));
        if self.agents.load[i] >= 1.0 && World::is_metal(self.agents.lode[i]) {
            // Best of all in the smithy, where there is charcoal.
            let smithy = self.village_of(i).and_then(|v| self.core_of(v, 2)).map(|h| self.homes.tile[h] as usize);
            // Its village has somebody who makes more of it than an open fire does.
            let waits = smithy.filter(|&t| self.ironwork && self.agents.lode[i] == IRONSTONE && self.core_on(t).is_some_and(|h| self.is_sound(h, 2)));
            if let Some(there) = waits.filter(|_| self.agents.called_for[i] != IRON_WAY as i8) {
                self.now_does(i, CARRIES);
                if self.tile(i) == there || self.is_beside(self.ground(i), there) && !self.may_enter(i, there) {
                    return Do::Act(HANDLE);
                }
                if let Some(next) = self.go(i, there) {
                    return next;
                }
            }
            if let Some(there) = smithy.filter(|&t| self.hot_smithy(i, t).is_some()) {
                if self.tile(i) != there {
                    self.now_does(i, CARRIES);
                    if let Some(next) = self.go(i, there) {
                        return next;
                    }
                }
                if self.tile(i) == there && self.wants_to_make(i, Craft::Iron) {
                    return self.work(i, MAKE);
                }
            }
            if self.needs_smithy(i) {
                // It waits at the store until there is a smithy to work it in.
                return self.puts_by(i, self.village_of(i).and_then(|v| self.storehouse(v)).or(store));
            }
            let has_coal = |h: &usize| self.ore_at(COAL, self.homes.tile[*h] as usize) >= 1.0 && self.homes.wood[*h] >= 1.0;
            if let Some(h) = store.filter(has_coal).or(own.filter(has_coal)) {
                let there = self.homes.tile[h] as usize;
                if self.tile(i) != there && self.may_enter(i, there) {
                    self.now_does(i, CARRIES);
                    if let Some(next) = self.go(i, there) {
                        return next;
                    }
                }
            }
            if let Some(next) = self.find_forge(i) {
                return next;
            }
            if self.wants_to_make(i, Craft::Iron) {
                return self.work(i, MAKE);
            }
            return self.free_hands_for_work(i).unwrap_or(Do::Stuck);
        }
        self.puts_by(i, store)
    }

    /// Brings what came out of the ground to the store that it works for, or home.
    pub(super) fn puts_by(&mut self, i: usize, store: Option<usize>) -> Do {
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| self.home_on(h).is_some());
        let home = store.map(|h| self.homes.tile[h] as usize).or(home);
        let Some(home) = home else { return Do::Act(PUT_DOWN) };
        self.now_does(i, CARRIES);
        if self.is_beside(self.ground(i), home) && !self.may_enter(i, home) {
            return Do::Act(HANDLE);
        }
        self.go(i, home).unwrap_or(Do::Act(HANDLE))
    }

    /// Props under a weak roof, or rails along a trail, as far as one load of wood goes.
    pub(super) fn fit_mine(&mut self, i: usize, at: usize, act: u8) -> Do {
        let (wood, step) = if act == SHORE { (PROPS_WOOD, SETS_PROPS) } else { (RAILS_WOOD, LAYS_RAILS) };
        let right = |w: &World, c: usize| if act == SHORE { w.wants_props(c) } else { w.wants_rails(c) };
        if self.is_below(i) {
            if self.goes_on(i) {
                return Do::Act(INTO);
            }
            if !self.has_wood(i, wood) {
                return self.climb_out(i);
            }
            let c = self.agents.below[i] as usize;
            if right(self, c) {
                self.now_does(i, step);
                return Do::Act(act);
            }
            return match self.way_below(i, -1.0, |d| right(self, d)) {
                Some((first, _)) => self.step_or_cut(i, first),
                None => self.climb_out(i),
            };
        }
        if self.agents.goal_had[i] > 0.0 {
            return Do::Done;
        }
        let doors = &self.below.doors;
        let wants = |d: &crate::world::below::ways::Door| if act == SHORE { d.bare } else { d.trail };
        let Some(door) = doors.iter().position(|d| d.tile as usize == at && d.open && wants(d) > 0) else {
            return if act == RAIL { self.fit_track(i, at) } else { Do::Stuck };
        };
        if !self.has_wood(i, wood + TORCH_WOOD) {
            return self.fetch_wood(i);
        }
        self.go_in(i, at, door)
    }

    /// Makes the cart of the mine on tile `at`, and then its track, each tile where it is wanted next.
    fn fit_track(&mut self, i: usize, at: usize) -> Do {
        let Some(k) = self.line_at(i, at).filter(|_| self.tracks) else { return Do::Stuck };
        // Whoever works on a tile finishes it.
        let here = self.ground(i);
        let made = self.lines[k].cart.made >= 1.0;
        let begun = made && self.agents.last_action[i] == RAIL && self.tiles.rails[here] > PEGGED && self.tiles.rails[here] < 1.0;
        let next = match (made, begun) {
            (false, _) => Some((at, at)),
            (_, true) => Some((here, here)),
            _ => self.lacks_track(k, here),
        };
        let Some((there, stand)) = next else { return Do::Done };
        if !self.has_wood(i, if begun { 1e-3 } else { 2.0 * TRACK_WOOD / TRACK_WORK }) {
            return self.fetch_wood(i);
        }
        if let Some(next) = self.go(i, stand) {
            return next;
        }
        self.agents.aims[i] = there as i32;
        self.now_does(i, LAYS_RAILS);
        Do::Act(RAIL)
    }
}
