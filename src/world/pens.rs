//! Pens, ropes and herds that belong to somebody. A pen is a ring of rails with a gate, near the home of whoever made
//! it. Rails stop cattle and boars. A wolf leaps them, so whoever wants to keep wolves out raises the rails to a
//! wall, or stays with the herd. A snake slips through.

use super::animals::{FLEEING, ROAMING};
use super::squares::{Plot, Why};
use super::Kind;
use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    /// With its fence.
    pub plot: Plot,
    /// The tile of its gate.
    pub gate: usize,
    /// The family whose it is.
    pub house: i32,
}

impl Pen {
    /// Is that on its fence? The corners need none: nothing gets through between two pieces that touch there.
    fn on_fence(self, (x, y): (i32, i32)) -> bool {
        let (ex, ey) = (x == self.plot.x || x == self.plot.x + self.plot.wide - 1, y == self.plot.y || y == self.plot.y + self.plot.deep - 1);
        self.plot.covers((x, y)) && ex != ey
    }

    pub fn is_inside(self, (x, y): (i32, i32)) -> bool {
        let p = self.plot;
        (p.x + 1..p.x + p.wide - 1).contains(&x) && (p.y + 1..p.y + p.deep - 1).contains(&y)
    }

    fn middle(self) -> (i32, i32) {
        self.plot.heart()
    }
}

impl World {
    /// Loads of wood in each piece of a pen: split rails, or hurdles of woven brush, which take half of that and hold cattle as
    /// well [real: wattle hurdles].
    pub fn rail_wood(&self) -> f64 {
        if self.drives { HURDLE } else { FENCE_RAIL }
    }

    /// The pen of i's family.
    pub fn pen_of(&self, i: usize) -> Option<usize> {
        self.pens.iter().position(|p| p.house >= 0 && p.house == self.agents.house[i])
    }

    /// The pen whose fence i is at: the one that it mends for its village, or that of its family.
    pub fn pen_at_work(&self, i: usize) -> Option<usize> {
        let mends = self.agents.goal[i] == MAKE_PEN && self.agents.goal_at[i] >= 0 && self.keeps_up(i);
        if mends { self.pen_around(self.agents.goal_at[i] as usize) } else { self.pen_of(i) }
    }

    /// The pen that tile t lies in.
    pub fn pen_around(&self, t: usize) -> Option<usize> {
        let place = self.map.grid.place(t);
        self.pens.iter().position(|p| p.house >= 0 && p.is_inside(place))
    }

    /// The pieces of its fence, the gate last.
    fn rails(&self, p: usize) -> Vec<usize> {
        let pen = self.pens[p];
        let ring = pen.plot.squares().filter(move |&s| pen.on_fence(s));
        let mut all: Vec<usize> = ring.filter_map(|(x, y)| self.map.grid.tile(x, y)).filter(|&t| t != pen.gate).collect();
        all.push(pen.gate);
        all
    }

    fn lacks_rail(&self, t: usize) -> bool {
        self.work_on(t).is_none_or(|k| self.works.wood[k] + self.works.stone[k] < WORN_RAIL * self.rail_wood())
    }

    /// The piece that comes next, from the one nearest to somebody at (x, y).
    pub fn next_rail(&self, p: usize, (x, y): (f64, f64)) -> Option<usize> {
        let far = |t: usize| {
            let (tx, ty) = self.map.grid.centre(t);
            (tx - x).hypot(ty - y) + if t == self.pens[p].gate { 100.0 } else { 0.0 }
        };
        self.rails(p).into_iter().filter(|&t| self.lacks_rail(t)).min_by(|&a, &b| far(a).total_cmp(&far(b)).then(a.cmp(&b)))
    }

    /// The piece that i sets next on the pen of its family: the nearest that nobody stands on and none of the others is at.
    pub fn rail_for(&self, i: usize, p: usize) -> Option<usize> {
        let (a, place) = (&self.agents, (self.agents.x[i], self.agents.y[i]));
        let busy = |t: usize| {
            (0..a.len()).any(|j| j != i && a.goal[j] == MAKE_PEN && a.goal_at[j] >= 0 && a.aims[j] == t as i32 && a.house[j] == a.house[i] && a.energy[j] > 0.0 && a.asleep[j] <= 0)
        };
        let far = |t: usize| {
            let (x, y) = self.map.grid.centre(t);
            // The gate comes last, and what somebody stands on or works at only if there is nothing else.
            let waits = if t == self.pens[p].gate { 100.0 } else { 0.0 } + if !self.may_raise(i, t) || busy(t) { 1000.0 } else { 0.0 };
            (x - place.0).hypot(y - place.1) + waits
        };
        let lacks = self.rails(p).into_iter().filter(|&t| self.lacks_rail(t));
        lacks.map(|t| (far(t), t)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, t)| t)
    }

    /// A house, its door or water has come to where the fence should go. Such a pen is given up, and its family may lay
    /// out another.
    fn is_spoilt(&self, p: usize) -> bool {
        let spoils = |t: usize| matches!(self.why_not(A_WALL, t, None), Why::Home | Why::Building | Why::Doorway | Why::Water);
        self.rails(p).into_iter().any(|t| self.lacks_rail(t) && spoils(t))
    }

    /// Whoever builds a fence drives off the animals that stand where the next piece goes.
    pub(crate) fn shoo(&mut self, i: usize, t: usize) {
        for a in 0..self.animals.len() {
            if self.animals.food[a] > 0.0 && self.animals.led[a] < 0 && self.animal_tile(a) == t {
                (self.animals.mode[a], self.animals.prey[a], self.animals.clock[a]) = (FLEEING, i as i32, SHOOED);
            }
        }
    }

    /// How much of its fence stands, from 0 to 1.
    pub fn pen_stands(&self, p: usize) -> f64 {
        let all = self.rails(p);
        all.iter().filter(|&&t| !self.lacks_rail(t)).count() as f64 / all.len() as f64
    }

    /// Is the piece on tile t part of a pen that is closed all around?
    pub fn closes_pen(&self, t: usize) -> bool {
        let place = self.map.grid.place(t);
        (0..self.pens.len()).any(|p| {
            self.pens[p].house >= 0 && self.pens[p].on_fence(place) && self.pen_stands(p) >= 1.0
        })
    }

    /// A tile in the middle of it.
    pub fn in_pen(&self, p: usize) -> usize {
        let (x, y) = self.pens[p].middle();
        self.map.grid.tile(x, y).unwrap()
    }

    /// Does a piece on tile t belong to the pen of somebody?
    pub(super) fn fences_pen(&self, t: usize) -> bool {
        let place = self.map.grid.place(t);
        self.pens.iter().any(|p| p.house >= 0 && p.on_fence(place))
    }

    /// Lays out a pen for the family of i near its home, where there is most grass and nobody's field, door or
    /// land is in the way. Nothing stands there yet.
    pub fn lay_out_pen(&mut self, i: usize) -> Option<usize> {
        let home = usize::try_from(self.agents.home[i]).ok()?;
        let h = self.home_on(home)?;
        if self.homes.no_pen[h] > self.tick {
            return None;
        }
        let Some(plot) = self.place_for_pen(i, home) else {
            self.homes.no_pen[h] = self.tick + NO_ROOM_FOR;
            return None;
        };
        let (hx, hy) = self.map.grid.place(home);
        let mut pen = Pen { plot, gate: 0, house: self.agents.house[i] };
        // The gate looks home.
        let far = |&(x, y): &(i32, i32)| (x - hx).pow(2) + (y - hy).pow(2);
        let (gx, gy) = plot.squares().filter(|&s| pen.on_fence(s)).min_by_key(far)?;
        pen.gate = self.map.grid.tile(gx, gy)?;
        let free = self.pens.iter().position(|p| p.house < 0);
        let p = free.unwrap_or(self.pens.len());
        if free.is_some() { self.pens[p] = pen } else { self.pens.push(pen) }
        self.takes_pen(plot, true);
        Some(p)
    }

    /// Each family looks around its home once in a while, and doesn't think of a pen where there is no room for one.
    pub fn look_for_pen_room(&mut self) {
        if !self.circle.on || !self.set.has(HERDS) || !self.set.has(WALLS) {
            return;
        }
        for h in ((self.tick % SIZES_UP) as usize..self.homes.len()).step_by(SIZES_UP as usize) {
            if self.homes.strength[h] < HUT || self.homes.what[h] > 0 || self.homes.no_pen[h] > self.tick + 1 {
                continue;
            }
            let home = self.homes.tile[h] as usize;
            let a = &self.agents;
            let Some(i) = (0..a.len()).find(|&i| a.energy[i] > 0.0 && a.home[i] == home as i32) else { continue };
            if self.pen_of(i).is_none() && self.place_for_pen(i, home).is_none() {
                self.homes.no_pen[h] = self.tick + NO_ROOM_FOR + 1;
            }
        }
    }

    /// Where a pen of i's family would go, beside that home.
    fn place_for_pen(&self, i: usize, home: usize) -> Option<Plot> {
        // The plan of a village keeps ground for it.
        if let Some(plot) = self.ground_for_pen(home) {
            return Some(plot);
        }
        let (hx, hy) = self.map.grid.place(home);
        let reach = if self.on_plan { PENS_WITHIN } else { PEN_WITHIN };
        let mut best: Option<(f64, Plot)> = None;
        // A small one where there is no room for a large one.
        let (sizes, within) = if self.drives { (&PEN_SIZES[..], reach.max(PEN_REACH)) } else { (&PEN_SIZES[..1], reach) };
        for (size, way) in sizes.iter().flat_map(|size| [(size, 0u8), (size, 1)]) {
            let [wide, deep] = if way == 0 { *size } else { [size[1], size[0]] };
            for y in hy - within - deep..=hy + within {
                for x in hx - within - wide..=hx + within {
                    let plot = Plot { x, y, wide, deep, way };
                    let (mx, my) = plot.heart();
                    let far = PEN_FAR * ((mx - hx).abs().max((my - hy).abs())) as f64;
                    // No place can be better than one full of grass.
                    let most = ((wide - 2) * (deep - 2)) as f64 - far;
                    if best.as_ref().is_some_and(|b| most <= b.0) {
                        continue;
                    }
                    let Some(grass) = self.room_for_pen(i, plot) else { continue };
                    let worth = grass as f64 - far;
                    if best.as_ref().is_none_or(|b| worth > b.0) {
                        best = Some((worth, plot));
                    }
                }
            }
        }
        best.map(|(_, plot)| plot)
    }

    /// How many tiles of grass would lie in this pen, or None where it can't be.
    fn room_for_pen(&self, i: usize, plot: Plot) -> Option<usize> {
        let pen = Pen { plot, gate: 0, house: 0 };
        let grid = self.map.grid;
        let mut grass = 0;
        if !self.has_ground_for_pen(plot) {
            return None;
        }
        for s in plot.squares() {
            let t = grid.tile(s.0, s.1)?;
            let theirs = self.holds_at(t).iter().any(|h| h.how >= 0.3 && !self.is_ours(i, h.family));
            // Nor where the dead lie.
            let graves = self.tiles.rest[t] || self.tiles.grave[t];
            if theirs || graves || self.is_field(t) || self.why_not(A_WALL, t, None) != Why::Free || self.map.kind[t] <= FRESH {
                return None;
            }
            // There is a way left between two pens.
            let beside = |p: &Pen| {
                [-1, 0, 1]
                    .iter()
                    .any(|dx| [-1, 0, 1].iter().any(|dy| p.plot.covers((s.0 + dx, s.1 + dy))))
            };
            if self.pens.iter().any(|p| p.house >= 0 && beside(p)) {
                return None;
            }
            for (dx, dy) in [(1, 0), (0, 1)] {
                let next = (s.0 + dx, s.1 + dy);
                let n = grid.tile(next.0, next.1).filter(|_| plot.covers(next));
                if n.is_some_and(|n| (self.map.height(n) - self.map.height(t)).abs() > WALKED) {
                    return None;
                }
            }
            grass += (pen.is_inside(s) && self.map.kind[t] == GRASS) as usize;
        }
        let inside = ((plot.wide - 2) * (plot.deep - 2)) as usize;
        (grass >= PEN_GRASS * inside / ((PEN[0] - 2) * (PEN[1] - 2)) as usize).then_some(grass)
    }

    /// Could i set a rail on tile n, on the pen of its family?
    pub fn may_set_rail(&self, i: usize, n: usize) -> bool {
        let Some(p) = self.pen_at_work(i) else { return false };
        let load = self.agents.load[i] >= self.rail_wood() - 1e-6 && self.ware_of(i) == Some(crate::world::mines::Ware::Wood);
        load && self.lacks_rail(n) && self.pens[p].on_fence(self.map.grid.place(n)) && self.at_hand(self.ground(i), n) && self.may_raise(i, n)
    }

    /// Sets one piece of the fence where i has chosen. Returns the energy it took.
    pub fn set_rail(&mut self, i: usize) -> f64 {
        let Some(n) = usize::try_from(self.agents.aims[i]).ok().filter(|&n| self.may_set_rail(i, n)) else { return 0.0 };
        self.agents.worked[i] = true;
        self.agents.laid[i] += LAYING[0];
        if self.agents.laid[i] < 1.0 {
            return WORK_COST;
        }
        self.agents.laid[i] = 0.0;
        self.agents.load[i] = (self.agents.load[i] - self.rail_wood()).max(0.0);
        let gate = self.pen_at_work(i).is_some_and(|p| self.pens[p].gate == n);
        // It belongs to those whose pen it is.
        let house = self.pen_at_work(i).map_or(-1, |p| self.pens[p].house);
        let theirs = (0..self.agents.len()).find(|&j| self.agents.energy[j] > 0.0 && self.agents.house[j] == house).unwrap_or(i);
        let owner = if self.keeps_up(i) { theirs } else { i };
        let new = self.work_on(n).is_none();
        self.pile_up(n, self.rail_wood(), 0.0, gate, Some(owner).filter(|_| new));
        if let Some(k) = self.work_on(n) {
            self.works.rails[k] = true;
        }
        self.clear_post(n);
        self.note(Kind::Raised, self.agents.uid[i], -1, n);
        WORK_COST
    }

    /// Pens of families that are gone, or of which nothing is left, are nobody's any more.
    pub(crate) fn forget_pens(&mut self) {
        self.hand_down_herds();
        if self.pens.is_empty() || self.tick % self.every(SOIL_EVERY) != 0 {
            return;
        }
        for p in 0..self.pens.len() {
            let house = self.pens[p].house;
            let lives = house >= 0 && (0..self.agents.len()).any(|i| self.agents.energy[i] > 0.0 && self.agents.house[i] == house);
            if house >= 0 && (!lives || self.is_spoilt(p)) {
                self.pens[p].house = -1;
                self.takes_pen(self.pens[p].plot, false);
            }
        }
        for a in 0..self.animals.len() {
            let house = self.animals.owner[a];
            if house >= 0 && !(0..self.agents.len()).any(|i| self.agents.energy[i] > 0.0 && self.agents.house[i] == house) {
                self.animals.owner[a] = -1;
            }
        }
    }

    // ---- Ropes ----

    /// Odds that i can hold animal a when it throws a rope around its neck.
    pub fn can_hold(&self, a: usize) -> f64 {
        let young = self.animals.age[a] < GROWN_AT;
        let known = self.drives && self.animals.owner[a] >= 0;
        if young || known || self.animals.calm[a] >= TAME { 1.0 } else if self.is_hemmed_in(a) { HOLDS_HEMMED_IN } else { HOLDS_WILD + (1.0 - HOLDS_WILD) * self.animals.calm[a] / TAME }
    }

    /// Whoever led it has something else to do. It ties the animal to the next tree or stake, and from then on that belongs to
    /// its family, and waits until one of them goes on with it.
    fn tie_up(&mut self, a: usize) {
        let (uid, i) = (std::mem::replace(&mut self.animals.led[a], -1), self.animals.led_row[a]);
        let g = &self.agents;
        let Some(i) = usize::try_from(i).ok().filter(|&i| self.drives && g.uid[i] == uid && g.energy[i] > 0.0 && g.house[i] >= 0) else { return };
        if self.animals.owner[a] < 0 {
            self.animals.owner[a] = g.house[i];
            self.animals.calm[a] = self.animals.calm[a].max(TIED_CALM);
            (self.animals.range_x[a], self.animals.range_y[a]) = (self.animals.x[a], self.animals.y[a]);
        }
    }

    /// The animal that i would put on a rope, or let go: the one that its goal is about, within reach.
    pub fn at_rope(&self, i: usize) -> Option<usize> {
        let a = usize::try_from(self.agents.goal_row[i]).ok()?;
        let there = self.agents.goal[i] == BRING_ANIMAL && a < self.animals.len() && self.animals.uid[a] == self.agents.goal_who[i];
        let alive = there && self.animals.food[a] > 0.0 && self.is_livestock(a);
        (alive && self.gap2(i, a) <= REACH * REACH).then_some(a)
    }

    /// Puts the animal on a rope, or lets it go where it is to stay.
    pub fn handle_rope(&mut self, i: usize) -> f64 {
        let Some(a) = self.at_rope(i) else { return 0.0 };
        self.agents.worked[i] = true;
        if self.animals.led[a] == self.agents.uid[i] {
            self.animals.led[a] = -1;
            self.animals.owner[a] = self.agents.house[i];
            self.animals.calm[a] = self.animals.calm[a].max(0.0);
            (self.animals.range_x[a], self.animals.range_y[a]) = (self.animals.x[a], self.animals.y[a]);
            self.note(Kind::Herded, self.agents.uid[i], -2 - a as i32, self.animal_tile(a));
            return WORK_COST;
        }
        self.robs_herd(i, a);
        if self.rng.unit() < self.can_hold(a) {
            self.take_by_rope(i, a);
        } else {
            (self.animals.mode[a], self.animals.prey[a]) = (FLEEING, i as i32);
            self.animals.clock[a] = STAMINA[self.animals.kind[a] as usize];
            self.fight_back(a, i);
        }
        WORK_COST
    }

    pub(crate) fn take_by_rope(&mut self, i: usize, a: usize) {
        (self.animals.led[a], self.animals.led_row[a]) = (self.agents.uid[i], i as i32);
        (self.animals.mode[a], self.animals.pressed[a]) = (ROAMING, -1);
    }

    /// Is i on its way home with an animal?
    pub fn has_on_rope(&self, i: usize) -> bool {
        let a = usize::try_from(self.agents.goal_row[i]).ok().filter(|&a| self.agents.goal[i] == BRING_ANIMAL && a < self.animals.len());
        a.is_some_and(|a| self.animals.led[a] == self.agents.uid[i])
    }

    /// The row of whoever has a on a rope.
    fn leader(&self, a: usize) -> Option<usize> {
        let i = usize::try_from(self.animals.led_row[a]).ok().filter(|_| self.animals.led[a] >= 0)?;
        let g = &self.agents;
        let same = g.uid[i] == self.animals.led[a] && g.energy[i] > 0.0 && g.asleep[i] <= 0;
        let brings = matches!(g.goal[i], BRING_ANIMAL | BREAK_IN) && g.goal_who[i] == self.animals.uid[a];
        (same && (brings || g.leads[i] >= 0)).then_some(i)
    }

    /// Does whoever leads a know the latch of that gate?
    pub(super) fn is_let_through(&self, a: usize, k: usize) -> bool {
        let led = self.leader(a).is_some_and(|i| self.knows_latch(super::passage::Who::Person(i), k));
        led || self.is_sent_through(a, self.works.tile[k] as usize) || self.is_driven_through(a, self.works.tile[k] as usize)
    }

    /// Walks behind whoever has it on a rope. Says whether anybody has.
    pub(super) fn follows_rope(&mut self, a: usize) -> bool {
        if self.animals.led[a] < 0 {
            return false;
        }
        let Some(i) = self.leader(a) else {
            self.tie_up(a);
            return false;
        };
        let (dx, dy) = (self.agents.x[i] - self.animals.x[a], self.agents.y[i] - self.animals.y[a]);
        let far = dx.hypot(dy);
        if far > ROPE_BREAKS {
            self.animals.led[a] = -1;
            return false;
        }
        self.animals.mode[a] = ROAMING;
        self.animals.calm[a] = (self.animals.calm[a] + if self.drives { GENTLED } else { ON_ROPE * SOOTHED }).min(1.0);
        if far > ROPE {
            let step = (1.3 * BASE_SPEED).min(far - 0.8 * ROPE);
            if self.drives && far > 1.8 * ROPE {
                let to = (self.agents.x[i], self.agents.y[i]);
                self.goes_near(a, to, ROPE, step);
            } else {
                self.go_round(a, dx / far * step, dy / far * step);
            }
        }
        true
    }

    // ---- Whose they are ----

    pub fn is_our_animal(&self, i: usize, a: usize) -> bool {
        self.animals.owner[a] >= 0 && self.animals.owner[a] == self.agents.house[i]
    }

    /// i lays hands on an animal of others. Those of them who see it think less of i, as of any thief.
    pub fn robs_herd(&mut self, i: usize, a: usize) {
        let house = self.animals.owner[a];
        if house < 0 || self.is_ours(i, house) || house == self.agents.house[i] || self.tick - self.agents.took_at[i] < OUTCRY {
            return;
        }
        let t = self.animal_tile(a);
        (self.agents.took_at[i], self.agents.took[i]) = (self.tick, t as i32);
        self.note(Kind::Pilfered, self.agents.uid[i], -1, t);
        let here = self.tile(i);
        let mut saw = vec![];
        self.each_near(i, self.sight(), |j| {
            if self.agents.house[j] == house && self.agents.asleep[j] <= 0 && self.clear_view(self.tile(j), here) {
                saw.push(j);
            }
        });
        for j in saw {
            let how = self.known.get(i, j);
            self.known.set(i, j, how * AFTER_THEFT);
            let g = &mut self.agents;
            (g.robbed_by[j], g.robbed_of[j]) = (g.uid[i], 1.0);
            g.vexed[j] = self.tick - g.robbed_at[j] > GETS_USED_TO;
            g.robbed_at[j] = self.tick;
        }
    }

    /// The animals of i's family around its home.
    pub fn herd_at_home(&self, i: usize) -> Vec<usize> {
        let Ok(home) = usize::try_from(self.agents.home[i]) else { return vec![] };
        let (x, y) = self.map.grid.centre(home);
        let mut all = vec![];
        self.game_near.each(x, y, HERD_REACH, |a| {
            let near = (self.animals.x[a] - x).hypot(self.animals.y[a] - y) <= HERD_REACH;
            if near && self.animals.food[a] > 0.0 && self.is_our_animal(i, a) {
                all.push(a);
            }
        });
        all.sort_unstable();
        all
    }

    /// The one that a family can best do without, once there are more than it breeds from: a grown one, and rather
    /// one that is quick and wary than one that is easy to keep. So herds that are kept grow tamer over time. One that is
    /// about to starve, as many are when the grass is gone in winter, goes first, however few there are.
    pub fn to_slaughter(&self, herd: &[usize]) -> Option<usize> {
        let w = &self.animals;
        // Those that have learnt to work are worth more alive.
        let grown = |&a: &usize| w.age[a] >= GROWN_AT && w.led[a] < 0 && w.taught[a] < BROKEN_IN;
        let thin = herd.iter().copied().filter(grown).filter(|&a| w.food[a] < WASTING);
        if let Some(a) = thin.min_by(|&a, &b| w.food[a].total_cmp(&w.food[b]).then(a.cmp(&b))) {
            return Some(a);
        }
        if herd.len() <= BREEDERS {
            return None;
        }
        let wild = |a: usize| {
            w.speed[a] + w.sight[a] + 0.4 * w.age[a] as f64 / self.circle.lives[w.kind[a] as usize]
        };
        herd.iter()
            .copied()
            .filter(grown)
            .max_by(|&a, &b| wild(a).total_cmp(&wild(b)).then(b.cmp(&a)))
    }

    /// How much animal a can pull, from 0 for a calf or a boar to 1 for one of the cattle that is full-grown and well fed.
    pub fn strength(&self, a: usize) -> f64 {
        if self.animals.kind[a] != GRAZER {
            return 0.0;
        }
        let big = ((self.animals.age[a] - GROWN_AT) as f64 / (GROWN_BIG - GROWN_AT as f64)).clamp(0.0, 1.0);
        big * (0.4 + 0.6 * (self.animals.food[a] / USUAL_STORES).min(1.0))
    }

    /// Is it kept from wolves: by a fire, or by enough people who are awake around it?
    pub(super) fn is_guarded(&self, a: usize) -> bool {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        if self.fire_near(x, y) {
            return true;
        }
        let mut n = 0;
        self.crowd.each(x, y, HUDDLE_REACH, |i| {
            let g = &self.agents;
            n += ((g.x[i] - x).hypot(g.y[i] - y) <= HUDDLE_REACH && g.energy[i] > 0.0 && g.asleep[i] <= 0 && g.age[i] >= WORKS_FROM) as usize;
        });
        n >= 2
    }
}
