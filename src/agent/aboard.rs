//! What people do with boats: step in and out, row, bail, build, load. The boat itself moves in world/boats.rs.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::boats::most_of;
use crate::world::mines::Ware;
use crate::world::owners::{Right, Whose};
use crate::world::Kind;

impl World {
    /// The row of the boat that i is in.
    #[inline(always)]
    pub fn aboard(&self, i: usize) -> Option<usize> {
        usize::try_from(self.agents.boat[i]).ok()
    }

    /// Is i in the water, and not in a boat on it?
    #[inline]
    pub fn in_water(&self, i: usize, t: usize) -> bool {
        self.agents.boat[i] < 0 && self.swims(t)
    }

    /// The boat that i has in mind, as long as it is there.
    pub fn vessel(&self, i: usize) -> Option<usize> {
        self.aboard(i).or_else(|| self.boat_row(self.agents.vessel[i]))
    }

    pub fn boat_right(&self, i: usize, b: usize) -> Right {
        self.right(i, Whose::from(self.boats.whose[b]))
    }

    pub(crate) fn away_from_boat(&self, i: usize, b: usize) -> f64 {
        let (dx, dy) = (self.boats.x[b] - self.agents.x[i], self.boats.y[b] - self.agents.y[i]);
        (dx * dx + dy * dy).sqrt()
    }

    /// Can i lay hands on boat b, or step into it: from the same tile or the next, and not over a cliff?
    pub(crate) fn beside(&self, i: usize, b: usize) -> bool {
        let (here, t) = (self.ground(i), self.boat_tile(b));
        let ((x, y), (u, v)) = (self.map.grid.place(here), self.map.grid.place(t));
        self.agents.boat[i] == b as i32
            || (x - u).abs().max((y - v).abs()) <= 1
                && (self.map.level[here] - self.map.level[t]).abs() <= MAX_STEP as i8
    }

    /// Does boat b lie where i gets at it: on land or beside it, or empty and not far out?
    pub fn at_the_shore(&self, i: usize, b: usize) -> bool {
        let t = self.boat_tile(b);
        let (grid, level) = (self.map.grid, self.map.level[t]);
        let (x, y) = grid.place(t);
        let dry = |n: usize| self.map.footing_kind(n) > FRESH && (self.map.level[n] - level).abs() <= MAX_STEP as i8;
        self.boats.parts[b][HULL] < 1.0
            || self.boats.crew[b] == 0 && self.away_from_boat(i, b) <= SWIMS_AFTER
            || self.seats_left(b) > 0 && (1..AROUND).any(|a| grid.tile(x + STEP_X[a], y + STEP_Y[a]).is_some_and(dry))
    }

    /// Is a boat of i out on the water, or too far off to see whether it is?
    pub fn boat_is_out(&self, i: usize) -> bool {
        (0..self.boats.len()).any(|b| {
            self.boats.number[b] >= 0
                && self.boat_right(i, b) != Right::Theirs
                && self.away_from_boat(i, b) <= KNOWS_BOATS
                && !self.at_the_shore(i, b)
        })
    }

    /// The nearest boat that i may use, and else the nearest that belongs to others and that nobody sits in.
    pub fn boat_for(&self, i: usize) -> Option<usize> {
        if let Some(b) = self.aboard(i) {
            return Some(b);
        }
        let mut best: Option<(bool, f64, usize)> = None;
        for b in (0..self.boats.len()).filter(|&b| self.boats.number[b] >= 0) {
            let theirs = self.boat_right(i, b) == Right::Theirs;
            let far = self.away_from_boat(i, b);
            let reach = if theirs { SEES_BOATS } else { KNOWS_BOATS };
            let taken = theirs && (self.boats.crew[b] > 0 || self.boats.parts[b][HULL] < 1.0);
            if far <= reach && !taken && self.at_the_shore(i, b) && best.is_none_or(|k| (theirs, far) < (k.0, k.1)) {
                best = Some((theirs, far, b));
            }
        }
        best.map(|k| k.2)
    }

    pub fn seats_left(&self, b: usize) -> i32 {
        self.able(b).seats - self.boats.crew[b]
    }

    /// Is there a seat for i in boat b, with all who are on their way to go out in it?
    pub fn seat_for(&self, i: usize, b: usize) -> bool {
        let a = &self.agents;
        let comes = |j: &usize| {
            *j != i && a.boat[*j] < 0 && a.vessel[*j] == self.boats.number[b] && matches!(a.goal[*j], SAIL | FISHING) && a.energy[*j] > 0.0
        };
        let others = (0..a.len()).filter(comes).count() as i32;
        // From far off one comes too late for a boat that others are about to take.
        let late = (others > 0 || self.boats.crew[b] > 0) && self.away_from_boat(i, b) > CREW_FROM;
        !late && self.seats_left(b) > others
    }

    /// Everything that hands do with a boat. Returns the energy it took.
    pub fn use_boat(&mut self, i: usize, act: u8) -> f64 {
        if act == CASK {
            return self.handle_cask(i);
        }
        let Some(b) = self.vessel(i) else {
            return if matches!(act, ANGLE | TWINE) { self.at_the_hole(i, act) } else { 0.0 };
        };
        if self.boats.number[b] < 0 || !self.beside(i, b) {
            return 0.0;
        }
        if self.boat_right(i, b) != Right::Theirs {
            self.boats.kept[b] = self.tick;
        }
        match act {
            BOARD => self.step_in(i, b),
            STEP_OUT => self.step_out(i, b),
            ROW => return self.row(i, b),
            BAIL => {
                self.boats.water[b] = (self.boats.water[b] - BAILS * self.agents.mass[i]).max(0.0);
                self.agents.worked[i] = true;
                return WORK_COST;
            }
            SHIPWRIGHT => return self.work_on_boat(i, b),
            STOW => self.stow(i, b),
            UNSTOW => self.unstow(i, b),
            _ => return self.use_tackle(i, b, act),
        }
        0.0
    }

    fn step_in(&mut self, i: usize, b: usize) {
        if self.agents.boat[i] >= 0 || self.boats.parts[b][HULL] < 1.0 {
            return;
        }
        if self.seats_left(b) <= 0 {
            self.boats.missed[b][BENCH] += 1.0;
            self.agents.blocked[i] = true;
            return;
        }
        let whose = Whose::from(self.boats.whose[b]);
        match self.right(i, whose) {
            Right::Theirs if self.boats.crew[b] == 0 => self.catch_thief(i, self.tile(i), whose),
            Right::Free => self.boats.whose[b] = Whose::House(self.agents.house[i]).code(),
            _ => {}
        }
        self.agents.boat[i] = b as i32;
        self.boats.crew[b] += 1;
        (self.agents.x[i], self.agents.y[i]) = (self.boats.x[b], self.boats.y[b]);
        self.agents.worked[i] = true;
        // Small children are lifted in after their parents.
        for j in 0..self.agents.len() {
            let small = self.agents.age[j] < crate::goals::offers::WORKS_FROM
                && self.agents.energy[j] > 0.0;
            if small
                && self.agents.boat[j] < 0
                && self.parent_of(i, j)
                && self.apart2(i, j) < 16.0
                && self.seats_left(b) > 0
            {
                self.agents.boat[j] = b as i32;
                self.agents.asleep[j] = 0;
                self.boats.crew[b] += !self.agents.carried[j] as i32;
            }
        }
    }

    /// The dry tile beside boat b that lies nearest to where i wants to go.
    pub fn quay(&self, i: usize, b: usize) -> Option<usize> {
        let t = self.boat_tile(b);
        if self.shores.basin[t] < 0 {
            return Some(t); // frozen in, or left dry
        }
        let (grid, (x, y)) = (self.map.grid, self.map.grid.place(t));
        let goal = usize::try_from(self.agents.ashore[i]).unwrap_or(t);
        let (gx, gy) = grid.place(goal);
        let near =
            (1..AROUND).filter_map(|a| grid.tile(x + STEP_X[a], y + STEP_Y[a])).filter(|&n| {
                let level = (self.map.level[n] - self.map.level[t]).abs();
                self.map.footing_kind(n) > FRESH
                    && level <= MAX_STEP as i8
                    && self.tiles.work[n] < 0
                    && self.may_enter(i, n)
            });
        near.min_by_key(|&n| {
            let (u, v) = grid.place(n);
            ((u - gx).pow(2) + (v - gy).pow(2), n)
        })
    }

    fn step_out(&mut self, i: usize, b: usize) {
        if self.agents.boat[i] != b as i32 {
            return;
        }
        let Some(n) = self.quay(i, b) else { return };
        let (cx, cy) = self.map.grid.centre(n);
        let mut out = vec![i];
        let grown = |w: &World, j: usize| w.agents.age[j] >= crate::goals::offers::WORKS_FROM;
        let others = |w: &World, j: usize| {
            j != i && w.agents.boat[j] == b as i32 && w.agents.energy[j] > 0.0
        };
        if !(0..self.agents.len()).any(|j| others(self, j) && grown(self, j)) {
            out.extend((0..self.agents.len()).filter(|&j| others(self, j)));
        }
        for (k, &j) in out.iter().enumerate() {
            self.agents.boat[j] = -1;
            // Not all on the same spot.
            let aside = 0.12 * (k % 5) as f64 - 0.24 * (k > 0) as u8 as f64;
            (self.agents.x[j], self.agents.y[j]) = (cx + aside, cy + 0.5 * aside);
            self.boats.crew[b] -= !self.agents.carried[j] as i32;
        }
        self.agents.worked[i] = true;
        if self.boats.helm[b] == i as i32 {
            self.boats.helm[b] = -1;
        }
        (self.boats.to[b], self.boats.waits[b]) = (-1, -1);
        // The careless forget the rope.
        let forgets = self.set.has(NATURE)
            && self.boats.crew[b] <= 0
            && self.rng.unit()
                < FORGETS_ROPE
                    * (1.0 - self.agents.careful[i]).max(0.0)
                    * (1.0 - self.agents.careful[i]);
        self.boats.tied[b] = !forgets;
        self.moor(b, n);
    }

    /// Lays boat b along the shore of the dry tile n, on water where no other boat lies, if there is any near.
    fn moor(&mut self, b: usize, n: usize) {
        let (grid, t) = (self.map.grid, self.boat_tile(b));
        let lies = |w: &World, m: usize| {
            (0..w.boats.len()).any(|o| o != b && w.boats.number[o] >= 0 && w.boat_tile(o) == m)
        };
        let (x, y) = grid.place(t);
        let mut best = None;
        for (dx, dy) in (-3i32..=3).flat_map(|dy| (-3i32..=3).map(move |dx| (dx, dy))) {
            let Some(m) = grid.tile(x + dx, y + dy) else { continue };
            if self.shores.basin[m] != self.shores.basin[t]
                || self.shores.basin[t] < 0
                || lies(self, m)
            {
                continue;
            }
            let mut dry = None;
            grid.sides(m, |s| {
                if self.map.kind[s] > FRESH && dry.is_none_or(|d| d != n) {
                    dry = Some(s);
                }
            });
            let Some(dry) = dry else { continue };
            let far = dx * dx + dy * dy;
            if best.is_none_or(|k: (i32, usize, usize)| (far, m) < (k.0, k.1)) {
                best = Some((far, m, dry));
            }
        }
        let Some((_, m, dry)) = best else { return };
        let ((cx, cy), (dx, dy)) = (grid.centre(m), grid.centre(dry));
        let (sx, sy) = (dx - cx, dy - cy);
        (self.boats.x[b], self.boats.y[b]) = (cx + 0.12 * sx, cy + 0.12 * sy);
        // Along the shore, whichever way it came.
        let along =
            if self.boats.bow_x[b] * -sy + self.boats.bow_y[b] * sx >= 0.0 { 1.0 } else { -1.0 };
        (self.boats.bow_x[b], self.boats.bow_y[b]) = (-sy * along, sx * along);
        (self.boats.speed[b], self.boats.sail[b]) = (0.0, 0.0);
        for i in 0..self.agents.len() {
            if self.agents.boat[i] == b as i32 {
                (self.agents.x[i], self.agents.y[i]) = (self.boats.x[b], self.boats.y[b]);
            }
        }
    }

    fn row(&mut self, i: usize, b: usize) -> f64 {
        if self.agents.boat[i] != b as i32 {
            return 0.0;
        }
        if self.boats.rowers[b] >= self.able(b).oars {
            self.boats.missed[b][BENCH] += 0.01;
            return 0.0;
        }
        let a = &mut self.agents;
        let tired = a.tired[i] * a.tired[i];
        self.boats.rowers[b] += 1;
        self.boats.pull[b] += a.mass[i] * (1.0 - 0.4 * tired) * (1.0 - 0.4 * a.hurt[i]);
        a.worked[i] = true;
        a.tired[i] = (a.tired[i] + TIRING).min(1.0);
        ROW_COST * a.mass[i]
    }

    // Building.

    /// The part that a boat gets next, or None when it has all that anybody has missed so far. The hull is first; after that
    /// the part that its people have missed the most on their trips.
    pub fn next_part(&self, b: usize) -> Option<usize> {
        let v = &self.boats;
        if let Ok(part) = usize::try_from(v.makes[b]) {
            return Some(part);
        }
        let long = v.parts[b][HULL];
        if long < 1.0 {
            return Some(HULL);
        }
        // Where there is no room for more of a part, a longer hull makes some.
        let mut want = v.missed[b];
        for part in [BENCH, MAST, HOLD_BELOW, ROOF] {
            if v.parts[b][part] >= most_of(part, long) {
                want[HULL] += std::mem::take(&mut want[part]);
            }
        }
        if v.parts[b][HULL] >= most_of(HULL, long) {
            want[HULL] = 0.0;
        }
        (0..BOAT_KINDS)
            .max_by(|&p, &q| want[p].total_cmp(&want[q]).then(q.cmp(&p)))
            .filter(|&p| want[p] > 0.5)
    }

    pub fn needs_mending(&self, b: usize) -> bool {
        self.boats.parts[b][HULL] >= 1.0 && self.boats.sound[b] < WORTH_MENDING
    }

    /// Is there anything to do on boat b for whoever has wood?
    pub fn wants_work(&self, b: usize) -> bool {
        self.needs_mending(b) || self.next_part(b).is_some()
    }

    /// Lays down a new boat of the family of i on the dry tile where it stands.
    pub fn lay_keel(&mut self, i: usize, t: usize) -> usize {
        let b = (0..self.boats.len())
            .find(|&b| self.boats.number[b] < 0)
            .unwrap_or_else(|| self.boats.push());
        self.boats.clear(b);
        let (x, y) = self.map.grid.centre(t);
        let v = &mut self.boats;
        (v.number[b], v.x[b], v.y[b], v.kept[b]) = (self.next_boat, x, y, self.tick);
        v.whose[b] = Whose::House(self.agents.house[i]).code();
        v.makes[b] = HULL as i32;
        self.next_boat += 1;
        // The bow to the water.
        if let Some(l) = self.landing_on(t) {
            let (wx, wy) = self.map.grid.centre(l.water as usize);
            (self.boats.bow_x[b], self.boats.bow_y[b]) = (wx - x, wy - y);
        }
        b
    }

    /// One tick of work on boat b, with the wood on the shoulder of i.
    fn work_on_boat(&mut self, i: usize, b: usize) -> f64 {
        let pace = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK);
        let good = 1.0 - WASTES * (1.0 - self.knack(i, WOODWORK));
        let mends = self.needs_mending(b);
        let Some(part) = (if mends { Some(HULL) } else { self.next_part(b) }) else { return 0.0 };
        let BoatPart { wood, work, .. } = BOAT_PARTS[part];
        let share = if mends { MENDS * self.boats.parts[b][HULL] } else { 1.0 };
        let left = if mends { 1.0 - self.boats.sound[b] } else { 1.0 - self.boats.begun[b] };
        // As much as one gets done in a tick, and as the wood is good for.
        let some = (pace / (work * share)).min(left);
        let takes = some * wood * share / good;
        let takes = takes.min(self.agents.load[i]);
        if takes <= 0.0 || !self.use_wood(i, takes) {
            return 0.0;
        }
        let done = takes * good / (wood * share);
        self.practise(i, WOODWORK);
        self.blunt(i, CARVING / 2.0);
        self.agents.worked[i] = true;
        if mends {
            self.boats.sound[b] = (self.boats.sound[b] + done).min(1.0);
            return WORK_COST;
        }
        self.boats.makes[b] = part as i32;
        self.boats.begun[b] += done;
        if self.boats.begun[b] >= 1.0 - 1e-6 {
            self.boats.parts[b][part] += 1.0;
            self.boats.missed[b][part] = 0.0;
            (self.boats.makes[b], self.boats.begun[b]) = (-1, 0.0);
            let first = part == HULL && self.boats.parts[b][HULL] == 1.0;
            let t = self.boat_tile(b);
            if first {
                self.launch(b);
            } else if part == HULL {
                // The new length is as sound as the old one was worn.
                let long = self.boats.parts[b][HULL];
                self.boats.sound[b] = (self.boats.sound[b] * (long - 1.0) + 1.0) / long;
            }
            self.note(
                if first { Kind::Launched } else { Kind::Refitted },
                self.agents.uid[i],
                -1,
                t,
            );
        }
        WORK_COST
    }

    /// Slides a new boat into the water beside it.
    pub fn launch(&mut self, b: usize) {
        let t = self.boat_tile(b);
        let Some(l) = self.landing_on(t) else { return };
        (self.boats.x[b], self.boats.y[b]) = self.map.grid.centre(l.water as usize);
        (self.boats.tied[b], self.boats.sound[b]) = (true, 1.0);
        self.moor(b, t);
    }

    // Goods.

    /// Puts what i carries into boat b, as far as there is room and i dares to heap it.
    fn stow(&mut self, i: usize, b: usize) {
        let able = self.able(b);
        let dares =
            1.0 + (HEAPED - 1.0) * if self.set.has(NATURE) { self.agents.bold[i] } else { 0.0 };
        let room = able.room * dares - self.cargo(b);
        if self.agents.cask[i] {
            if room < BARREL_LOAD {
                self.boats.missed[b][HOLD_BELOW] += 1.0;
                return;
            }
            self.agents.cask[i] = false;
            self.boats.barrels[b] += 1.0;
            self.agents.worked[i] = true;
        }
        let salt = self.agents.salt[i].min(self.salt_room(b) - self.boats.lots[b][LOT_SALT]);
        if salt > 0.0 {
            self.boats.lots[b][LOT_SALT] += salt;
            self.agents.salt[i] -= salt;
            self.agents.worked[i] = true;
        }
        if let Some(food) = self.in_hands(i) {
            // What fits into the barrels takes no room.
            let casks = (BARREL * self.casks(b).food - self.boats.food[b]).max(0.0);
            let room = (able.room * dares - self.cargo(b)).max(0.0);
            let some = food.amount.min(casks + room * FOOD_LOAD);
            if some > 0.0 {
                let now = self
                    .food_aboard(b)
                    .map_or(food.portion(some), |had| had.with(food.portion(some)));
                self.set_food(b, now);
                self.use_held(i, some);
                self.agents.worked[i] = true;
            }
        }
        if let Some(ware) = self.ware_of(i).filter(|&w| w != Ware::Earth) {
            let some = self.agents.load[i].min(able.room * dares - self.cargo(b));
            if some > 0.01 {
                let v = &mut self.boats;
                *match ware {
                    Ware::Wood => &mut v.wood[b],
                    Ware::Stone => &mut v.stone[b],
                    _ => &mut v.ore[b],
                } += some;
                self.agents.load[i] -= some;
                if self.agents.load[i] < 0.01 {
                    self.agents.load[i] = 0.0;
                }
                self.agents.worked[i] = true;
            }
        }
        if self.agents.load[i] > 0.0 || self.agents.held[i] > 0.0 {
            self.boats.missed[b][HOLD_BELOW] += 1.0;
        }
    }

    /// Is i in a boat with something to eat in it?
    pub fn eats_aboard(&self, i: usize) -> bool {
        self.aboard(i).is_some_and(|b| self.boats.food[b] > 0.0)
    }

    pub fn food_aboard(&self, b: usize) -> Option<Food> {
        let v = &self.boats;
        (v.food[b] > 0.0 && v.look[b] >= 0).then(|| Food {
            look: v.look[b] as u8,
            amount: v.food[b],
            toxin: v.toxin[b],
            bitter: v.bitter[b],
            dry: v.dry[b],
            foul: 0.0,
        })
    }

    pub(super) fn set_food(&mut self, b: usize, food: Food) {
        let v = &mut self.boats;
        (v.look[b], v.food[b], v.toxin[b], v.bitter[b]) =
            (food.look as i8, food.amount, food.toxin, food.bitter);
        v.dry[b] = food.dry;
    }

    /// Takes something out of boat b: food first, in its barrel if there is one and i is ashore, then loads.
    fn unstow(&mut self, i: usize, b: usize) {
        if self.agents.load[i] > 0.0 {
            return;
        }
        if self.agents.boat[i] < 0
            && !self.agents.cask[i]
            && self.agents.held[i] <= 0.0
            && self.boats.barrels[b] >= 1.0
            && self.casks(b).food >= 1.0
        {
            self.agents.cask[i] = true;
            self.boats.barrels[b] -= 1.0;
        }
        if let Some(food) = self.food_aboard(b) {
            let holds = self.agents.held_look[i];
            let pole = if food.look == A_FISH && !self.agents.cask[i] { ON_A_POLE } else { 1.0 };
            let room = pole * self.arms_full(i) - self.agents.held[i];
            if (holds < 0 || holds == food.look as i8) && room > 0.0 {
                let some = food.portion(food.amount.min(room));
                let cured = self.boats.cured[b] * some.amount / food.amount;
                self.boats.cured[b] -= cured;
                self.agents.brine[i] = cured / SALT_FOR;
                self.boats.food[b] -= some.amount;
                self.settle_cargo(b);
                self.hold_more(i, some, Whose::Nobody);
                self.agents.worked[i] = true;
            }
            return;
        }
        let salt = self.boats.lots[b][LOT_SALT].min(self.most_salt(i) - self.agents.salt[i]);
        if self.agents.held[i] <= 0.0 && salt > 0.0 {
            self.boats.lots[b][LOT_SALT] -= salt;
            self.agents.salt[i] += salt;
            self.agents.worked[i] = true;
            return;
        }
        if self.agents.cask[i] || self.agents.held[i] > 0.0 {
            return;
        }
        let v = &mut self.boats;
        for (ware, have) in [
            (Ware::Wood, &mut v.wood[b]),
            (Ware::Stone, &mut v.stone[b]),
            (Ware::Ore, &mut v.ore[b]),
        ] {
            if *have > 0.01 {
                let some = have.min(1.0);
                *have -= some;
                if *have < 0.01 {
                    *have = 0.0;
                }
                let a = &mut self.agents;
                (a.load[i], a.cut[i]) = (some, 0.0);
                (a.rock[i], a.ore[i], a.earth[i]) = (ware != Ware::Wood, ware == Ware::Ore, false);
                a.worked[i] = true;
                return;
            }
        }
    }

    /// Takes a barrel up at home, or sets down the one that i carries: at home it stands there again, and in the open
    /// it is left to fall apart.
    fn handle_cask(&mut self, i: usize) -> f64 {
        let t = self.tile(i);
        let home = self.home_on(t).filter(|&h| self.belongs(i, h));
        if self.agents.cask[i] {
            self.agents.cask[i] = false;
            if let Some(h) = home {
                // What salt there is in it stays with the food there.
                let salt = self.agents.salt[i].min(SALT_ROOM - self.homes.salt[h]).max(0.0);
                self.homes.salt[h] += salt;
                self.agents.salt[i] -= salt;
            }
            self.agents.salt[i] = self.agents.salt[i].min(SALT_ABOARD[0]);
            if let Some(h) = home.filter(|&h| self.homes.barrels[h] < BARRELS) {
                self.homes.barrels[h] = (self.homes.barrels[h] + 1.0).min(BARRELS);
            }
            self.agents.worked[i] = true;
        } else if let Some(h) =
            home.filter(|&h| self.homes.barrels[h] >= 1.0 && self.agents.load[i] <= 0.0)
        {
            self.homes.barrels[h] -= 1.0;
            self.agents.cask[i] = true;
            self.agents.worked[i] = true;
        }
        WORK_COST
    }
}
