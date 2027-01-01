//! The plan by which several people move a herd, or hunt one: where it is, where it should go, the way between that the
//! herd itself can walk, and who stands where. One plan for the whole group, made by whoever calls it, and made anew
//! now and then as the herd moves. The animals do what they do anyway: they shy away from people.

use super::passage::Who;
use crate::constants::*;
use crate::simulation::World;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// What is to become of the herd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// Into a pen, to be kept.
    Keep,
    /// Nowhere: all around close in on it, and each leads one home on a rope.
    Rope,
    /// To some place that whoever watches has chosen, and no more than that.
    Place,
    /// To where others wait to kill.
    Kill,
}

/// How far a plan has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Somebody looks whether the herd is still where it was seen.
    Scouts,
    /// All go to their places, out of sight of the herd.
    Gathers,
    Drives,
    /// They have it where it can't get away, and close in on it from all sides.
    Closes,
}

/// Why there is no plan, or why one came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Why {
    Done,
    NotSeen,
    NoPen,
    PenFull,
    TooFar,
    NoWay,
    Dark,
    TooFew,
    Gone,
    NotInPlace,
    BrokeAway,
    TookTooLong,
}

/// What it costs a herd to get to one place from everywhere around.
#[derive(Clone, Debug)]
pub struct Ways {
    corner: (i32, i32),
    wide: i32,
    far: Vec<u16>,
}

impl Ways {
    fn cell(&self, (x, y): (i32, i32)) -> Option<usize> {
        let (dx, dy) = (x - self.corner.0, y - self.corner.1);
        let inside = dx >= 0 && dy >= 0 && dx < self.wide && dy < self.far.len() as i32 / self.wide;
        inside.then(|| (dy * self.wide + dx) as usize)
    }

    /// The cost from there, or None where no way leads from.
    pub fn from(&self, at: (i32, i32)) -> Option<u16> {
        self.cell(at).map(|c| self.far[c]).filter(|&far| far < u16::MAX)
    }
}

/// Whoever takes part: by row and uid, and where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub row: usize,
    pub uid: i32,
    pub post: (f64, f64),
    /// Holds the gate, or waits for the herd, and pushes nothing.
    pub waits: bool,
    /// Is it on its own side of the herd, and as good as there?
    pub ready: bool,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub aim: Aim,
    pub stage: Stage,
    /// The family for which it is, and who called the others.
    pub house: i32,
    pub caller: i32,
    /// The animals, by row and uid, their middle, how far they spread, and when somebody saw them last.
    pub herd: Vec<(usize, i32)>,
    pub spot: (f64, f64),
    pub spread: f64,
    pub seen: i32,
    /// Where they are to go: a tile, and the pen around it.
    pub to: usize,
    pub pen: Option<usize>,
    pub ways: Ways,
    pub hands: Vec<Hand>,
    /// How far the herd still has to go, the least that was so far, and when that was.
    pub left: u16,
    pub nearest: (u16, i32),
    pub since: i32,
    pub stage_since: i32,
    /// Where the herd was when it last got anywhere, and when that was.
    pub stood: ((f64, f64), i32),
    /// How many have got there, or are on a rope.
    pub got: usize,
}

impl World {
    pub fn may_drive(&self) -> bool {
        self.drafts && self.drives && self.circle.on && self.set.has(HERDS) && self.set.has(WALLS)
    }

    /// Every adult keeps in mind where it saw cattle last that belong to nobody.
    pub(crate) fn look_for_herds(&mut self) {
        if !self.may_drive() || self.tick % LOOKS_FOR_HERDS != 0 || self.light() < 0.2 {
            return;
        }
        for i in 0..self.agents.len() {
            let a = &self.agents;
            if a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.age[i] < HIRED_FROM || self.is_below(i) {
                continue;
            }
            if let Some(k) = self.cattle_in_view(i) {
                (self.agents.herd_at[i], self.agents.herd_seen[i]) =
                    (self.animal_tile(k) as i32, self.tick);
            }
        }
    }

    /// The wild cattle nearest to i that it sees.
    fn cattle_in_view(&self, i: usize) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        self.game_near.each(self.agents.x[i], self.agents.y[i], self.sight(), |k| {
            let d2 = self.gap2(i, k);
            if self.is_wild_cattle(k) && best.is_none_or(|b| (d2, k) < b) && self.makes_out(i, k) {
                best = Some((d2, k));
            }
        });
        best.map(|b| b.1)
    }

    /// Does it stay light for as long as a drive takes?
    fn is_day_enough(&self) -> bool {
        self.light() >= 0.35 && super::sunlight::brightness(self.tick + GETS_IN_PLACE[1]) > 0.3
    }

    fn is_wild_cattle(&self, k: usize) -> bool {
        let w = &self.animals;
        w.kind[k] == GRAZER && w.food[k] > 0.0 && w.owner[k] < 0 && w.led[k] < 0
    }

    fn makes_out(&self, i: usize, k: usize) -> bool {
        let seen = self.sees(i, self.animals.x[k], self.animals.y[k], self.sight());
        seen.is_some_and(|d2| !self.escapes_eye(k, d2))
    }

    /// Where i last saw cattle, or was told that there are some by those it lives with who are near: a tile, and when.
    pub fn herd_known(&self, i: usize) -> Option<(usize, i32)> {
        let a = &self.agents;
        let mut best = (a.herd_seen[i], a.herd_at[i]);
        self.crowd.each(a.x[i], a.y[i], CALL_REACH, |j| {
            if a.herd_seen[j] > best.0
                && a.energy[j] > 0.0
                && a.asleep[j] <= 0
                && self.is_ours(i, a.house[j])
                && self.apart2(i, j) <= CALL_REACH * CALL_REACH
            {
                best = (a.herd_seen[j], a.herd_at[j]);
            }
        });
        let fresh = best.1 >= 0 && self.tick - best.0 <= REMEMBERS_HERD;
        fresh.then_some((best.1 as usize, best.0))
    }

    /// The cattle around a tile that somebody of these sees, those nearest to it first.
    fn herd_by(&self, t: usize, eyes: &[usize], most: usize) -> Vec<(usize, i32)> {
        let (x, y) = self.map.grid.centre(t);
        let mut all: Vec<(f64, usize)> = vec![];
        self.game_near.each(x, y, 2.0 * ONE_HERD, |k| {
            let far = (self.animals.x[k] - x).hypot(self.animals.y[k] - y);
            if far <= 2.0 * ONE_HERD
                && self.is_wild_cattle(k)
                && self.animals.pressed[k] < 0
                && eyes.iter().any(|&i| self.makes_out(i, k))
            {
                all.push((far, k));
            }
        });
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Those that stand together with the first.
        let Some(&(_, first)) = all.first() else { return vec![] };
        let gap = |j: usize, k: usize| {
            (self.animals.x[j] - self.animals.x[k]).hypot(self.animals.y[j] - self.animals.y[k])
        };
        let mut herd = vec![first];
        for &(_, k) in &all[1..] {
            if herd.len() < most && herd.iter().any(|&j| gap(j, k) <= ONE_HERD) {
                herd.push(k);
            }
        }
        herd.into_iter().map(|k| (k, self.animals.uid[k])).collect()
    }

    /// How many more a pen takes.
    pub fn room_in_pen(&self, p: usize) -> usize {
        let inside = (0..self.animals.len()).filter(|&k| {
            self.animals.food[k] > 0.0 && self.pen_around(self.animal_tile(k)) == Some(p)
        });
        let plot = self.pens[p].plot;
        let room = (PEN_ROOM as i32 * (plot.wide - 2) * (plot.deep - 2) + 10) / 20;
        (room as usize).saturating_sub(inside.count())
    }

    /// The closed pen with room for cattle that is nearest to tile t: of i's family, or else of those it lives with.
    fn pen_to_fill(&self, i: usize, t: usize) -> Result<usize, Why> {
        let (x, y) = self.map.grid.centre(t);
        let far = |p: usize| {
            let (u, v) = self.map.grid.centre(self.pens[p].gate);
            (u - x).hypot(v - y)
        };
        let theirs = |p: &usize| {
            self.pens[*p].house >= 0
                && self.is_ours(i, self.pens[*p].house)
                && self.pen_stands(*p) >= 1.0
        };
        let closed: Vec<usize> = (0..self.pens.len()).filter(theirs).collect();
        if closed.is_empty() {
            return Err(Why::NoPen);
        }
        let own = |p: usize| self.pens[p].house != self.agents.house[i];
        let free = closed.into_iter().filter(|&p| self.room_in_pen(p) > 0);
        let best = free.min_by(|&p, &q| own(p).cmp(&own(q)).then(far(p).total_cmp(&far(q))));
        let p = best.ok_or(Why::PenFull)?;
        if far(p) <= HERD_WITHIN {
            Ok(p)
        } else {
            Err(Why::TooFar)
        }
    }

    /// The tile before the gate of pen p, on the outside.
    pub fn before_gate(&self, p: usize) -> Option<usize> {
        let pen = self.pens[p];
        let (gx, gy) = self.map.grid.place(pen.gate);
        [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().find_map(|(dx, dy)| {
            let out = (gx + dx, gy + dy);
            let straight = pen.is_inside((gx - dx, gy - dy));
            self.map.grid.tile(out.0, out.1).filter(|_| straight && !pen.plot.covers(out))
        })
    }

    /// What it costs cattle to get to tile `to` from all around, as far as tile `from` and some way beyond.
    pub fn herd_ways(&self, from: usize, to: usize, like: usize) -> Ways {
        const BEYOND: i32 = 9;
        let grid = self.map.grid;
        let ((fx, fy), (tx, ty)) = (grid.place(from), grid.place(to));
        let corner = (fx.min(tx) - BEYOND, fy.min(ty) - BEYOND);
        let (wide, deep) = ((fx - tx).abs() + 2 * BEYOND + 1, (fy - ty).abs() + 2 * BEYOND + 1);
        let mut ways = Ways { corner, wide, far: vec![u16::MAX; (wide * deep) as usize] };
        let start = ways.cell((tx, ty)).unwrap();
        ways.far[start] = 0;
        let mut line = BinaryHeap::from([Reverse((0u16, to as u32))]);
        while let Some(Reverse((far, t))) = line.pop() {
            let (x, y) = grid.place(t as usize);
            if ways.far[ways.cell((x, y)).unwrap()] < far {
                continue;
            }
            for d in 1..9 {
                let at = (x + STEP_X[d], y + STEP_Y[d]);
                let (Some(c), Some(n)) = (ways.cell(at), grid.tile(at.0, at.1)) else { continue };
                let Some(cost) =
                    self.herd_step(n).map(|cost| far + cost + (d % 2 == 0) as u16 * (cost + 1) / 2)
                else {
                    continue;
                };
                if cost < ways.far[c] && self.passes(n, t as usize, Who::Animal(like)) {
                    ways.far[c] = cost;
                    line.push(Reverse((cost, n as u32)));
                }
            }
        }
        ways
    }

    /// What a tile of way costs cattle, or None where people would not have them, and where they would not go.
    fn herd_step(&self, t: usize) -> Option<u16> {
        let shut = self.swims(t)
            || self.tiles.home[t] >= 0
            || self.tiles.work[t] >= 0
            || self.tiles.blaze[t] > 0.0
            || self.site_on(t).is_some()
            || self.tiles.fire[t] > 0;
        if shut {
            return None;
        }
        let mut by_home = false;
        self.map.grid.sides(t, |n| by_home |= self.tiles.home[n] >= 0);
        let kind = if self.is_field(t) {
            2
        } else if by_home {
            3
        } else if self.in_cover(t) {
            1
        } else {
            0
        };
        Some(2 * HERD_STEPS[kind])
    }

    /// Some tiles ahead on the way that animal a can walk from one tile to another.
    pub(crate) fn way_ahead(&self, from: usize, to: usize, a: usize) -> Option<usize> {
        let ways = self.herd_ways(from, to, a);
        let mut at = self.map.grid.place(from);
        ways.from(at)?;
        for _ in 0..WAY_AHEAD {
            at = self.next_on_way(&ways, at).unwrap_or(at);
        }
        self.map.grid.tile(at.0, at.1)
    }

    /// The way that the herd of a plan is to take from where it is: every tile of it.
    pub fn way_of(&self, plan: &Plan) -> Vec<usize> {
        let mut at = (plan.spot.0 as i32, plan.spot.1 as i32);
        let mut way = vec![];
        while let Some(t) =
            self.map.grid.tile(at.0, at.1).filter(|&t| t != plan.to && way.len() < 200)
        {
            way.push(t);
            match self.next_on_way(&plan.ways, at) {
                Some(next) => at = next,
                None => break,
            }
        }
        way
    }

    fn next_on_way(&self, ways: &Ways, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        let here = ways.from((x, y)).unwrap_or(u16::MAX);
        let around = (1..9).map(|d| (x + STEP_X[d], y + STEP_Y[d]));
        let open = around.filter_map(|at| ways.from(at).map(|far| (far, at)));
        open.min_by_key(|n| n.0).filter(|n| n.0 < here).map(|n| n.1)
    }

    /// Which way the herd has to be pushed from (x, y): where it should be some steps on.
    pub fn push_from(&self, ways: &Ways, (x, y): (f64, f64)) -> Option<(f64, f64)> {
        let mut at = (x as i32, y as i32);
        if ways.from(at).is_none() {
            // It stands where no way begins. The nearest tile that one leads from.
            let near = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (at.0 + dx, at.1 + dy)));
            at = near.filter_map(|n| ways.from(n).map(|far| (far, n))).min_by_key(|n| n.0)?.1;
        }
        for _ in 0..4 {
            at = self.next_on_way(ways, at).unwrap_or(at);
        }
        let (dx, dy) = (at.0 as f64 + 0.5 - x, at.1 as f64 + 0.5 - y);
        let far = dx.hypot(dy);
        (far > 0.1).then(|| (dx / far, dy / far))
    }

    /// Makes the plan of somebody who wants to bring cattle into a pen: with what i knows, and without anybody else so far.
    pub fn plan_drive(&self, i: usize) -> Result<Plan, Why> {
        if !self.is_day_enough() {
            return Err(Why::Dark);
        }
        let (at, seen) = self.herd_known(i).ok_or(Why::NotSeen)?;
        let into =
            self.pen_to_fill(i, at).and_then(|p| Ok((p, self.before_gate(p).ok_or(Why::NoPen)?)));
        let plan = into.and_then(|(p, to)| self.plan_for(i, Aim::Keep, at, seen, to, Some(p)));
        match plan {
            // Without a pen that it could be driven to, each leads one home.
            Err(Why::NoPen | Why::PenFull | Why::NoWay) => {
                let (x, y) = self.map.grid.centre(at);
                let home = usize::try_from(self.agents.home[i]).map_err(|_| Why::NoWay)?;
                if (self.agents.x[i] - x).hypot(self.agents.y[i] - y) > HERD_WITHIN {
                    return Err(Why::TooFar);
                }
                self.plan_for(i, Aim::Rope, at, seen, self.beside_home(home), None)
            }
            plan => plan,
        }
    }

    /// The same for a herd around tile `at` that is to go to tile `to`, whatever lies there.
    pub fn plan_for(
        &self,
        i: usize,
        aim: Aim,
        at: usize,
        seen: i32,
        to: usize,
        pen: Option<usize>,
    ) -> Result<Plan, Why> {
        let most = pen.map_or(8, |p| self.room_in_pen(p));
        let herd =
            if self.tick - seen <= SEEN_LATELY { self.herd_by(at, &[i], most) } else { vec![] };
        let like = herd
            .first()
            .map_or_else(
                || (0..self.animals.len()).find(|&k| self.is_wild_cattle(k)),
                |k| Some(k.0),
            )
            .ok_or(Why::Gone)?;
        let (spot, spread) =
            if herd.is_empty() { (self.map.grid.centre(at), 2.0) } else { self.middle(&herd) };
        let there = self.map.grid.tile(spot.0 as i32, spot.1 as i32).unwrap_or(at);
        let ways = self.herd_ways(there, to, like);
        let Some(left) =
            ways.from(self.map.grid.place(there)).or_else(|| ways.from(self.map.grid.place(at)))
        else {
            return Err(Why::NoWay);
        };
        if left as f64 > 6.0 * HERD_WITHIN {
            return Err(Why::TooFar);
        }
        let stage = if herd.is_empty() { Stage::Scouts } else { Stage::Gathers };
        let hands =
            vec![Hand { row: i, uid: self.agents.uid[i], post: spot, waits: false, ready: false }];
        Ok(Plan {
            aim,
            stage,
            house: pen.map_or(self.agents.house[i], |p| self.pens[p].house),
            caller: self.agents.uid[i],
            herd,
            spot,
            spread,
            seen,
            to,
            pen,
            ways,
            hands,
            left,
            nearest: (left, self.tick),
            since: self.tick,
            stage_since: self.tick,
            stood: (spot, self.tick),
            got: 0,
        })
    }

    /// The middle of some animals, and the tiles from there to the farthest.
    fn middle(&self, herd: &[(usize, i32)]) -> ((f64, f64), f64) {
        let w = &self.animals;
        let n = herd.len() as f64;
        let sum = herd.iter().fold((0.0, 0.0), |s, &(k, _)| (s.0 + w.x[k], s.1 + w.y[k]));
        let at = (sum.0 / n, sum.1 / n);
        let far =
            herd.iter().map(|&(k, _)| (w.x[k] - at.0).hypot(w.y[k] - at.1)).fold(0.0, f64::max);
        (at, far)
    }

    /// Gives every family with a hut a pen that is closed all around, for whoever watches, and for trials.
    pub fn give_pens(&mut self) {
        for i in 0..self.agents.len() {
            let a = &self.agents;
            let first = |j: usize| a.energy[j] > 0.0 && a.age[j] >= ADULT && a.home[j] >= 0;
            if !first(i) || (0..i).any(|j| a.house[j] == a.house[i] && first(j)) {
                continue;
            }
            let Some(p) = self.pen_of(i).or_else(|| self.lay_out_pen(i)) else { continue };
            while let Some(t) = self.next_rail(p, (self.agents.x[i], self.agents.y[i])) {
                let gate = self.pens[p].gate == t;
                self.pile_up(t, self.rail_wood(), 0.0, gate, Some(i));
                match self
                    .work_on(t)
                    .filter(|&k| self.works.wood[k] >= WORN_RAIL * self.rail_wood())
                {
                    Some(k) => self.works.rails[k] = true,
                    None => break,
                }
            }
        }
    }

    /// What keeps a herd from the pen that i has in mind, for whoever counts.
    pub fn why_no_way(&self, i: usize) -> String {
        let Some((at, _)) = self.herd_known(i) else { return "no herd".into() };
        let Ok(p) = self.pen_to_fill(i, at) else { return "no pen".into() };
        let Some(to) = self.before_gate(p) else { return "no gate".into() };
        let Some(like) = (0..self.animals.len()).find(|&k| self.is_wild_cattle(k)) else {
            return "no cattle".into();
        };
        let ways = self.herd_ways(at, to, like);
        let open = ways.far.iter().filter(|&&f| f < u16::MAX).count();
        let back = self.herd_ways(to, at, like);
        let here = back.far.iter().filter(|&&f| f < u16::MAX).count();
        let what = if self.herd_step(at).is_none() {
            "herd on shut ground"
        } else if open < 30 {
            "gate is shut in"
        } else if here < 30 {
            "herd is shut in"
        } else {
            "cliff or water between"
        };
        format!(
            "no way: {what}{}",
            if self.herd_step(to).is_none() { ", ground before the gate is taken" } else { "" }
        )
    }

    /// Dead ends that a herd can be driven into: ground with room, closed by water, cliffs or walls but for one narrow mouth.
    /// Each is a tile inside and one in its mouth. It looks at the whole island, so nobody asks for it often.
    pub fn dead_ends(&self) -> Vec<(usize, usize)> {
        let Some(like) = (0..self.animals.len()).find(|&k| self.is_wild_cattle(k)) else {
            return vec![];
        };
        let grid = self.map.grid;
        let mut found = vec![];
        let middles = (0..grid.h as i32 / 3)
            .flat_map(|y| (0..grid.w as i32 / 3).map(move |x| (3 * x + 1, 3 * y + 1)));
        for (x, y) in middles {
            let Some(t) = grid.tile(x, y).filter(|&t| self.herd_step(t).is_some()) else {
                continue;
            };
            let (mut inside, mut k) = (vec![t], 0);
            let mut been = vec![t];
            let mut mouth: Vec<usize> = vec![];
            while k < inside.len() {
                let n = inside[k];
                k += 1;
                grid.sides(n, |m| {
                    if been.contains(&m)
                        || self.herd_step(m).is_none()
                        || !self.passes(n, m, Who::Animal(like))
                    {
                        return;
                    }
                    been.push(m);
                    let (u, v) = grid.place(m);
                    if (u - x).abs().max((v - y).abs()) <= POCKET_REACH {
                        inside.push(m)
                    } else {
                        mouth.push(m)
                    }
                });
                if mouth.len() > POCKET_MOUTH {
                    break;
                }
            }
            let near = |m: &usize| {
                let (u, v) = grid.place(*m);
                mouth.iter().all(|&q| {
                    (grid.place(q).0 - u).abs().max((grid.place(q).1 - v).abs())
                        <= POCKET_MOUTH as i32
                })
            };
            if inside.len() >= POCKET_ROOM
                && !mouth.is_empty()
                && mouth.len() <= POCKET_MOUTH
                && mouth.iter().all(near)
            {
                found.push((t, mouth[0]));
            }
        }
        found
    }
}

/// How a plan ended, for those who took part, in `agents.plan`.
pub const NO_PLAN: i32 = -1;
pub const FAILED: i32 = -2;
pub const DONE_WITH: i32 = -3;
/// Ticks for which nobody of a group has to see the herd before it counts as gone.
const OUT_OF_SIGHT: i32 = 60;
/// Tiles at which whoever goes to its place keeps clear of a herd, beyond the farthest of it.
const GOES_ROUND_AT: f64 = 6.5;
/// How much each of a herd keeps to the others while it runs, next to getting away from people.
const KEEPS_TOGETHER: f64 = 0.35;
/// Tiles at which people count for a herd that is driven.
const FELT_FROM: f64 = 7.0;

fn unit((x, y): (f64, f64)) -> (f64, f64) {
    let long = x.hypot(y).max(1e-9);
    (x / long, y / long)
}

impl World {
    /// Could j leave what it is at to lend a hand with a herd?
    pub fn has_time_to_drive(&self, j: usize) -> bool {
        let a = &self.agents;
        // Whoever has somebody beside them who would like a child too has better things to do, and women who may bear one stay
        // near home. When they came along as well, a tenth fewer children were born.
        let bears = a.female[j] && a.age[j] >= ADULT && a.age[j] <= FERTILE_END;
        if a.mate[j] >= 0 || bears {
            return false;
        }
        let spare = matches!(
            a.goal[j],
            IDLE | EXPLORE
                | PICK_UP
                | HANDIWORK
                | MARK_LAND
                | VISIT
                | WALL
                | MAKE_PEN
                | BRING_ANIMAL
                | KEEP_ANIMALS
        );
        // Work that can wait as well, but not when the grain is ripe.
        let later = matches!(
            a.goal[j],
            TEND | FIREWOOD
                | MASON
                | PLANT_TREES
                | HAUL_STONE
                | COOPER
                | TOOL
                | SPEAR_MAKING
                | BOW_MAKING
        ) && !(self.harvests && self.is_ripe());
        let spare = spare || later && a.energy[j] + a.broth[j] > 0.6 * a.cap[j];
        let well = a.energy[j] + a.broth[j] > FED_ENOUGH * a.cap[j]
            && a.water[j] > FED_ENOUGH * WATER_FULL
            && a.hurt[j] < 0.25
            && a.tired[j] < 0.7;
        a.energy[j] > 0.0
            && a.age[j] >= HIRED_FROM
            && a.asleep[j] <= 0
            && !a.ordered[j]
            && a.job[j] < 0
            && spare
            && well
            && a.pregnant[j] == 0
            && a.plan[j] < 0
            && !self.is_below(j)
    }

    /// Those around i who would come if it called, the nearest first.
    fn who_comes(&self, i: usize) -> Vec<usize> {
        let a = &self.agents;
        let mut all: Vec<(f64, usize)> = vec![];
        self.crowd.each(a.x[i], a.y[i], CALL_REACH, |j| {
            let far = self.apart2(i, j);
            let ours = self.is_ours(i, a.house[j])
                || self.on_good_terms(j, i) >= COMES_FOR
                || a.village[i] >= 0 && a.village[i] == a.village[j];
            if j != i && far <= CALL_REACH * CALL_REACH && ours && self.has_time_to_drive(j) {
                all.push((far, j));
            }
        });
        all.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
        all.into_iter().map(|(_, j)| j).collect()
    }

    /// Would it make sense for i to call others for a drive now, as far as it knows?
    pub fn could_drive(&self, i: usize) -> bool {
        self.may_drive()
            && self.agents.no_drive[i] <= self.tick
            && self.is_day_enough()
            && self.herd_known(i).is_some()
            && self.who_comes(i).len() + 1 >= FEWEST_HANDS
    }

    /// i makes a plan, and calls those around it who have time.
    pub(crate) fn begin_drive(&mut self, i: usize) -> Result<usize, Why> {
        let plan = if self.may_drive() { self.plan_drive(i)? } else { return Err(Why::NoPen) };
        // Others may be after the same herd already.
        let near = |p: &Plan| {
            (p.spot.0 - plan.spot.0).hypot(p.spot.1 - plan.spot.1) < 2.0 * ONE_HERD
                && p.hands.len() < MOST_HANDS
                && p.stage != Stage::Closes
        };
        if let Some(q) = self.plans.iter().position(|p| p.as_ref().is_some_and(near)) {
            self.agents.plan[i] = q as i32;
            self.plans[q].as_mut().unwrap().hands.push(Hand {
                row: i,
                uid: self.agents.uid[i],
                post: plan.spot,
                waits: false,
                ready: false,
            });
            return Ok(q);
        }
        self.take_on(i, plan)
    }

    /// The same with a plan that is made already.
    fn take_on(&mut self, i: usize, plan: Plan) -> Result<usize, Why> {
        let comes = self.who_comes(i);
        if comes.len() + 1 < FEWEST_HANDS {
            return Err(Why::TooFew);
        }
        Ok(self.take_on_with(i, plan, comes))
    }

    fn take_on_with(&mut self, i: usize, plan: Plan, comes: Vec<usize>) -> usize {
        let q = self.plans.iter().position(|p| p.is_none()).unwrap_or(self.plans.len());
        // Where it was seen a while ago one goes to look first, and where it was seen just now all go along.
        let all = plan.stage != Stage::Scouts || self.tick - plan.seen <= LOOKS_ALONE;
        for &(k, _) in &plan.herd {
            self.animals.pressed[k] = q as i32;
        }
        if q == self.plans.len() {
            self.plans.push(Some(plan))
        } else {
            self.plans[q] = Some(plan)
        }
        self.agents.plan[i] = q as i32;
        if all {
            self.call_hands(q, i, comes);
        }
        q
    }

    fn call_hands(&mut self, q: usize, i: usize, comes: Vec<usize>) {
        let goal = self.agents.goal[i];
        let most = MOST_HANDS.saturating_sub(self.plans[q].as_ref().unwrap().hands.len());
        for j in comes.into_iter().take(most) {
            let here = self.tile(j);
            self.begin_goal(j, goal, here, None);
            (self.agents.plan[j], self.agents.helps[j]) = (q as i32, self.agents.uid[i]);
            self.settle_mind(j, DONE);
            let hand = Hand {
                row: j,
                uid: self.agents.uid[j],
                post: (self.agents.x[j], self.agents.y[j]),
                waits: false,
                ready: false,
            };
            self.plans[q].as_mut().unwrap().hands.push(hand);
        }
        self.give_places(q);
    }

    /// Who holds the gate: whoever is nearest to it.
    fn give_places(&mut self, q: usize) {
        let mut plan = self.plans[q].take().unwrap();
        let (x, y) = self.map.grid.centre(plan.to);
        let far = |h: &Hand| (self.agents.x[h.row] - x).hypot(self.agents.y[h.row] - y);
        plan.hands.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.row.cmp(&b.row)));
        let wait = match plan.aim {
            Aim::Keep => 1,
            Aim::Rope | Aim::Place => 0,
            Aim::Kill => plan.hands.len() / 2,
        };
        for (k, hand) in plan.hands.iter_mut().enumerate() {
            hand.waits = k < wait;
        }
        self.plans[q] = Some(plan);
    }

    /// Everything about plans that goes by itself, once in a tick.
    pub(crate) fn see_to_drives(&mut self) {
        for q in 0..self.plans.len() {
            let Some(mut plan) = self.plans[q].take() else { continue };
            let end = self.follow_plan(q, &mut plan);
            match end {
                None => self.plans[q] = Some(plan),
                Some(why) => self.end_drive(plan, why),
            }
        }
    }

    fn end_drive(&mut self, plan: Plan, why: Why) {
        for &(k, uid) in &plan.herd {
            if self.animals.uid[k] == uid {
                self.animals.pressed[k] = -1;
            }
        }
        for hand in &plan.hands {
            if self.agents.uid[hand.row] == hand.uid {
                self.agents.plan[hand.row] = if plan.got > 0 { DONE_WITH } else { FAILED };
                self.agents.no_drive[hand.row] = self.tick + NO_DRIVE_FOR;
            }
        }
        self.drive_ends[why as usize] += 1;
        self.drive_got += plan.got as u32;
        if plan.got > 0 {
            self.note(super::Kind::Driven, plan.caller, plan.house, plan.to);
        }
    }

    /// A tick of a plan: where the herd is by now, who is still there, and where each has to stand. Says how it ended, if it did.
    fn follow_plan(&mut self, q: usize, plan: &mut Plan) -> Option<Why> {
        let at_it = |a: &crate::agent::Agents, h: &Hand| {
            a.uid[h.row] == h.uid
                && a.energy[h.row] > 0.0
                && a.asleep[h.row] <= 0
                && a.plan[h.row] == q as i32
                && World::drives_by_plan(a.goal[h.row])
                && a.goal_at[h.row] >= 0
        };
        let agents = &self.agents;
        plan.hands.retain(|h| at_it(agents, h));
        if plan.stage != Stage::Scouts
            && (plan.hands.len() < 2 && plan.stage != Stage::Closes
                || plan.hands.iter().all(|h| h.waits))
            || plan.hands.is_empty()
        {
            return Some(Why::TooFew);
        }
        if plan.aim == Aim::Keep
            && plan.stage != Stage::Closes
            && plan.hands.iter().all(|h| !h.waits)
            && plan.stage != Stage::Scouts
        {
            let (x, y) = self.map.grid.centre(plan.to);
            let far = |h: &Hand| (self.agents.x[h.row] - x).hypot(self.agents.y[h.row] - y);
            plan.hands.iter_mut().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap().waits = true;
        }
        if self.light() < 0.2 {
            return Some(Why::Dark);
        }
        if self.tick - plan.since > DRIVES_FOR {
            return Some(Why::TookTooLong);
        }
        if plan.stage == Stage::Scouts {
            return self.scout(q, plan);
        }
        self.take_in(plan);
        plan.got += plan
            .herd
            .iter()
            .filter(|&&(k, uid)| self.animals.uid[k] == uid && self.animals.led[k] >= 0)
            .count();
        plan.herd.retain(|&(k, uid)| {
            self.animals.uid[k] == uid
                && self.animals.food[k] > 0.0
                && self.animals.owner[k] < 0
                && self.animals.led[k] < 0
        });
        if plan.herd.is_empty() {
            return Some(if plan.got > 0 { Why::Done } else { Why::Gone });
        }
        (plan.spot, plan.spread) = self.middle(&plan.herd);
        while plan.spread > BREAKS_AWAY && plan.herd.len() > 1 {
            let (x, y) = plan.spot;
            let far = |k: usize| (self.animals.x[k] - x).hypot(self.animals.y[k] - y);
            let n = (0..plan.herd.len())
                .max_by(|&a, &b| far(plan.herd[a].0).total_cmp(&far(plan.herd[b].0)))
                .unwrap();
            self.animals.pressed[plan.herd.remove(n).0] = -1;
            (plan.spot, plan.spread) = self.middle(&plan.herd);
        }
        if (self.tick + q as i32) % 5 == 0
            && plan.hands.iter().any(|h| plan.herd.iter().any(|&(k, _)| self.makes_out(h.row, k)))
        {
            plan.seen = self.tick;
        }
        if self.tick - plan.seen > OUT_OF_SIGHT {
            return Some(Why::BrokeAway);
        }
        if (plan.spot.0 - plan.stood.0 .0).hypot(plan.spot.1 - plan.stood.0 .1) > 1.5
            || plan.stage == Stage::Gathers
        {
            plan.stood = (plan.spot, self.tick);
        }
        if plan.aim == Aim::Rope || plan.stage == Stage::Closes {
            return self.close_in(plan);
        }
        let (tx, ty) = self.map.grid.centre(plan.to);
        if plan.aim == Aim::Place && (plan.spot.0 - tx).hypot(plan.spot.1 - ty) < 2.5 {
            plan.got = plan.herd.len();
            return Some(Why::Done);
        }
        if plan.aim == Aim::Kill && self.herd_is_met(plan) {
            self.fall_upon(plan);
            return Some(Why::Done);
        }
        if plan.aim != Aim::Place && self.tick - plan.stood.1 > PINNED {
            if plan.aim == Aim::Kill {
                self.fall_upon(plan);
                return Some(Why::Done);
            }
            // It runs, and gets nowhere: that is as good as caught.
            (plan.stage, plan.stage_since) = (Stage::Closes, self.tick);
            plan.hands.iter_mut().for_each(|h| h.waits = false);
            return None;
        }
        let there = (plan.spot.0 as i32, plan.spot.1 as i32);
        if (self.tick - plan.since) % PLAN_HOLDS == PLAN_HOLDS - 1 {
            let from = self.map.grid.tile(there.0, there.1)?;
            plan.ways = self.herd_ways(from, plan.to, plan.herd[0].0);
        }
        let left = plan.ways.from(there).unwrap_or(plan.left);
        plan.left = left;
        if left + 2 < plan.nearest.0 || plan.stage == Stage::Gathers {
            plan.nearest = (left, self.tick);
        }
        if self.tick - plan.nearest.1 > NO_NEARER_FOR {
            return Some(Why::BrokeAway);
        }
        let Some(push) = self.push_from(&plan.ways, plan.spot) else { return Some(Why::NoWay) };
        self.place_hands(plan, push);
        if plan.stage == Stage::Gathers {
            let took = self.tick - plan.stage_since;
            let late = took > GETS_IN_PLACE[1];
            let held = plan.aim == Aim::Place || plan.hands.iter().any(|h| h.waits && h.ready);
            let (push, there) = plan
                .hands
                .iter()
                .filter(|h| !h.waits)
                .fold((0, 0), |n, h| (n.0 + 1, n.1 + h.ready as usize));
            if held
                && (there == push
                    || took > GETS_IN_PLACE[0] && 2 * there >= push
                    || late && there > 0)
            {
                (plan.stage, plan.stage_since) = (Stage::Drives, self.tick);
            } else if late {
                return Some(Why::NotInPlace);
            }
        }
        None
    }

    /// All stand around the herd, and then come nearer together until each can lay hands on one of them.
    fn close_in(&mut self, plan: &mut Plan) -> Option<Why> {
        let (x, y) = plan.spot;
        let closes = plan.stage == Stage::Closes;
        let out = if closes { HEMS_IN } else { plan.spread + STANDS_OFF };
        // Each keeps to the side from which it comes, spread out evenly.
        let side = |h: &Hand| (self.agents.y[h.row] - y).atan2(self.agents.x[h.row] - x);
        plan.hands.sort_by(|a, b| side(a).total_cmp(&side(b)).then(a.row.cmp(&b.row)));
        let n = plan.hands.len() as f64;
        let turn = |k: usize| std::f64::consts::TAU * k as f64 / n;
        // The circle is turned so that they have the least way to go.
        let off = plan.hands.iter().enumerate().fold((0.0, 0.0), |s, (k, h)| {
            (s.0 + (side(h) - turn(k)).cos(), s.1 + (side(h) - turn(k)).sin())
        });
        let first = off.1.atan2(off.0);
        for k in 0..plan.hands.len() {
            let (u, v) = (self.agents.x[plan.hands[k].row], self.agents.y[plan.hands[k].row]);
            let to = first + turn(k);
            let post = if closes && (u - x).hypot(v - y) < 2.0 * ABREAST {
                // Straight at the nearest of them.
                let near = plan.herd.iter().map(|&(a, _)| (self.animals.x[a], self.animals.y[a]));
                near.min_by(|p, q| (p.0 - u).hypot(p.1 - v).total_cmp(&(q.0 - u).hypot(q.1 - v)))
                    .unwrap()
            } else {
                self.dry_place((x, y), (x + out * to.cos(), y + out * to.sin()))
            };
            let next = if closes { post } else { self.round_herd(plan, (u, v), post) };
            plan.hands[k].post = next;
            plan.hands[k].ready = next == post && (u - post.0).hypot(v - post.1) < 2.5;
        }
        let took = self.tick - plan.stage_since;
        if !closes {
            let ready = plan.hands.iter().filter(|h| h.ready).count();
            if ready == plan.hands.len()
                || took > GETS_IN_PLACE[0] && 3 * ready >= 2 * plan.hands.len()
                || took > GETS_IN_PLACE[1] && 2 * ready >= plan.hands.len()
            {
                (plan.stage, plan.stage_since) = (Stage::Closes, self.tick);
            } else if took > GETS_IN_PLACE[1] {
                return Some(Why::NotInPlace);
            }
            return None;
        }
        (took > CLOSES_FOR).then_some(if plan.got > 0 { Why::Done } else { Why::BrokeAway })
    }

    /// Is animal a hemmed in, by people on all sides or with its back to water or a cliff, so that it can be held?
    pub fn is_hemmed_in(&self, a: usize) -> bool {
        let Some(plan) =
            usize::try_from(self.animals.pressed[a]).ok().and_then(|q| self.plans[q].as_ref())
        else {
            return false;
        };
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let near = plan
            .hands
            .iter()
            .filter(|h| (self.agents.x[h.row] - x).hypot(self.agents.y[h.row] - y) <= HEMS_IN + 1.0)
            .count();
        plan.stage == Stage::Closes && (near >= 3 || near >= 1 && self.tick - plan.stood.1 > PINNED)
    }

    /// Whoever called goes to where the herd was seen. If it is there the others are called, and else that was it.
    fn scout(&mut self, q: usize, plan: &mut Plan) -> Option<Why> {
        plan.hands.iter_mut().for_each(|h| h.post = plan.spot);
        let eyes: Vec<usize> = plan.hands.iter().map(|h| h.row).collect();
        let i = eyes[0];
        let found = eyes
            .iter()
            .filter(|_| (self.tick + q as i32) % 3 == 0)
            .find_map(|&j| self.cattle_in_view(j));
        if let Some(k) = found {
            let most = plan.pen.map_or(8, |p| self.room_in_pen(p));
            let herd = self.herd_by(self.animal_tile(k), &eyes, most);
            if !herd.is_empty() {
                let like = herd[0].0;
                for &(k, _) in &herd {
                    self.animals.pressed[k] = q as i32;
                }
                (plan.spot, plan.spread) = self.middle(&herd);
                plan.herd = herd;
                let from = self.map.grid.tile(plan.spot.0 as i32, plan.spot.1 as i32)?;
                plan.ways = self.herd_ways(from, plan.to, like);
                if plan.ways.from((plan.spot.0 as i32, plan.spot.1 as i32)).is_none() {
                    return Some(Why::NoWay);
                }
                let comes = self.who_comes(i);
                if comes.len() + eyes.len() < FEWEST_HANDS {
                    return Some(Why::TooFew);
                }
                (plan.stage, plan.stage_since, plan.seen) = (Stage::Gathers, self.tick, self.tick);
                self.plans[q] = Some(std::mem::replace(plan, plan.clone()));
                self.call_hands(q, i, comes);
                *plan = self.plans[q].take().unwrap();
                return None;
            }
        }
        let there = eyes
            .iter()
            .any(|&j| (self.agents.x[j] - plan.spot.0).hypot(self.agents.y[j] - plan.spot.1) < 3.0);
        if there {
            // Nobody has to look there again.
            let gone = self.map.grid.tile(plan.spot.0 as i32, plan.spot.1 as i32);
            for j in 0..self.agents.len() {
                let (u, v) = self.map.grid.centre(self.agents.herd_at[j].max(0) as usize);
                let same = gone.is_some()
                    && (u - plan.spot.0).hypot(v - plan.spot.1) < 4.0
                    && self.agents.herd_seen[j] < self.tick - SEEN_LATELY;
                if same && self.apart2(i, j) <= CALL_REACH * CALL_REACH {
                    self.agents.herd_at[j] = -1;
                }
            }
        }
        (there || self.tick - plan.since > 2 * GETS_IN_PLACE[1]).then_some(Why::Gone)
    }

    /// Those that are inside belong to the family of the pen.
    fn take_in(&mut self, plan: &mut Plan) {
        let Some(pen) = plan.pen.map(|p| self.pens[p]) else { return };
        for &(k, uid) in &plan.herd {
            let w = &mut self.animals;
            if w.uid[k] != uid || w.food[k] <= 0.0 || !pen.is_inside((w.x[k] as i32, w.y[k] as i32))
            {
                continue;
            }
            (w.owner[k], w.pressed[k], w.calm[k]) = (plan.house, -1, w.calm[k].max(0.0));
            (w.range_x[k], w.range_y[k]) = (w.x[k], w.y[k]);
            plan.got += 1;
            self.note(super::Kind::Herded, plan.caller, -2 - k as i32, self.animal_tile(k));
        }
    }

    /// Where each has to stand, with the herd to be pushed that way: some behind it, one on either side if there are enough,
    /// and one goes after the animal that strays from the others.
    fn place_hands(&self, plan: &mut Plan, (dx, dy): (f64, f64)) {
        let ((x, y), drives) = (plan.spot, plan.stage == Stage::Drives);
        let back = if drives { PRESSES_AT } else { STANDS_OFF };
        // How far the last of them is behind the middle.
        let tail = plan
            .herd
            .iter()
            .map(|&(k, _)| -((self.animals.x[k] - x) * dx + (self.animals.y[k] - y) * dy))
            .fold(0.0, f64::max);
        let n = plan.hands.iter().filter(|h| !h.waits).count();
        let sides = if n >= 4 { 2 } else { 0 };
        let behind = n - sides;
        let stray =
            plan.herd.iter().map(|&(k, _)| k).filter(|_| drives && n >= 2 && plan.spread > 4.0);
        let stray = stray.max_by(|&a, &b| {
            let far = |k: usize| (self.animals.x[k] - x).hypot(self.animals.y[k] - y);
            far(a).total_cmp(&far(b))
        });
        let mut posts: Vec<(f64, f64)> = (0..behind)
            .map(|k| {
                let side = (k as f64 - 0.5 * (behind - 1) as f64)
                    * ABREAST.max(1.2 * plan.spread / behind as f64);
                (x - (tail + back) * dx - side * dy, y - (tail + back) * dy + side * dx)
            })
            .collect();
        for side in [1.0, -1.0].into_iter().take(sides) {
            let out = side * (plan.spread + AT_ITS_SIDE);
            posts.push((x - out * dy, y + out * dx));
        }
        if let Some(k) = stray {
            let (u, v) = (self.animals.x[k], self.animals.y[k]);
            let (ox, oy) = unit((u - x, v - y));
            let near = |p: &(f64, f64)| (p.0 - u).hypot(p.1 - v);
            let m = (0..posts.len())
                .min_by(|&a, &b| near(&posts[a]).total_cmp(&near(&posts[b])))
                .unwrap();
            posts[m] = (u + PRESSES_AT * ox, v + PRESSES_AT * oy);
        }
        posts.iter_mut().for_each(|p| *p = self.dry_place((x, y), *p));
        // Each goes to the nearest place that is left.
        let mut waits = 0;
        for h in 0..plan.hands.len() {
            if plan.hands[h].waits {
                let post = self.place_to_wait(plan, waits);
                let (x, y) = (self.agents.x[plan.hands[h].row], self.agents.y[plan.hands[h].row]);
                (plan.hands[h].post, plan.hands[h].ready) =
                    (post, (x - post.0).hypot(y - post.1) < 2.0);
                waits += 1;
                continue;
            }
            let (u, v) = (self.agents.x[plan.hands[h].row], self.agents.y[plan.hands[h].row]);
            let far = |p: &(f64, f64)| (p.0 - u).hypot(p.1 - v);
            let m = (0..posts.len())
                .min_by(|&a, &b| far(&posts[a]).total_cmp(&far(&posts[b])))
                .unwrap();
            let post = posts.swap_remove(m);
            let next = if drives { post } else { self.round_herd(plan, (u, v), post) };
            (plan.hands[h].post, plan.hands[h].ready) = (next, next == post && far(&post) < 2.5);
        }
    }

    /// The place next to this one, as seen from the herd in (x, y), where somebody can stand: where water or a cliff is behind
    /// the herd, people come from its sides.
    fn dry_place(&self, (x, y): (f64, f64), (u, v): (f64, f64)) -> (f64, f64) {
        let here = self.map.grid.tile(x as i32, y as i32);
        let open = |u: f64, v: f64| {
            let t = self.map.grid.tile(u.floor() as i32, v.floor() as i32);
            t.is_some_and(|t| {
                !self.swims(t)
                    && self.tiles.work[t] < 0
                    && self.tiles.home[t] < 0
                    && here.is_none_or(|h| {
                        (self.map.height(t) - self.map.height(h)).abs() <= 2.0 * WALKED
                    })
            })
        };
        let (far, turn) = ((u - x).hypot(v - y), (v - y).atan2(u - x));
        for by in [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.5, -1.5] {
            for out in [1.0, 0.7] {
                let at = (
                    x + out * far * (turn + by as f64).cos(),
                    y + out * far * (turn + by as f64).sin(),
                );
                if open(at.0, at.1) {
                    return at;
                }
            }
        }
        (u, v)
    }

    /// Beside the gate or the place that the herd is to come to, out of its way.
    fn place_to_wait(&self, plan: &Plan, k: usize) -> (f64, f64) {
        let (x, y) = self.map.grid.centre(plan.to);
        let (dx, dy) = plan.pen.map_or_else(
            || unit((plan.spot.0 - x, plan.spot.1 - y)),
            |p| {
                let (gx, gy) = self.map.grid.centre(self.pens[p].gate);
                (x - gx, y - gy)
            },
        );
        let out = HOLDS_GATE + (k / 2) as f64;
        let side = |s: f64| (x - s * out * dy, y + s * out * dx);
        let free = |p: &(f64, f64)| {
            let t = self.map.grid.tile(p.0.floor() as i32, p.1.floor() as i32);
            t.is_some_and(|t| !self.swims(t) && self.tiles.work[t] < 0 && self.tiles.home[t] < 0)
        };
        // Rather on the side from which the herd does not come.
        let far = |p: &(f64, f64)| (p.0 - plan.spot.0).hypot(p.1 - plan.spot.1);
        let mut sides = [side(1.0), side(-1.0)];
        sides.sort_by(|a, b| free(b).cmp(&free(a)).then(far(b).total_cmp(&far(a))));
        sides[k % 2]
    }

    /// The way to a place on the other side of a herd goes around it, so that nobody scares it too early.
    fn round_herd(&self, plan: &Plan, (u, v): (f64, f64), post: (f64, f64)) -> (f64, f64) {
        let (x, y) = plan.spot;
        let (from, to) = ((v - y).atan2(u - x), (post.1 - y).atan2(post.0 - x));
        let turn = (to - from + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        if turn.abs() < 0.7 {
            return post;
        }
        let out = plan.spread + GOES_ROUND_AT;
        let next = from + turn.signum() * 0.7;
        (x + out * next.cos(), y + out * next.sin())
    }

    /// Whoever watches has chosen a herd around (x, y) and a place for it: a pen, if tile t lies in one, or any ground. Those who
    /// are near and well leave what they are at.
    pub fn send_drive(&mut self, (x, y): (f64, f64), t: usize) -> Result<usize, Why> {
        if !self.may_drive() {
            return Err(Why::NoPen);
        }
        let w = &self.animals;
        let far = |k: usize| (w.x[k] - x).hypot(w.y[k] - y);
        let herd =
            (0..w.len()).filter(|&k| self.is_wild_cattle(k) && w.pressed[k] < 0 && far(k) < 4.0);
        let k = herd.min_by(|&a, &b| far(a).total_cmp(&far(b))).ok_or(Why::NotSeen)?;
        let at = self.animal_tile(k);
        let pen = self.pen_around(t).filter(|&p| self.pen_stands(p) >= 1.0);
        let (aim, to) = match pen {
            Some(p) if self.room_in_pen(p) == 0 => return Err(Why::PenFull),
            Some(p) => (Aim::Keep, self.before_gate(p).ok_or(Why::NoWay)?),
            None => (Aim::Place, t),
        };
        let a = &self.agents;
        let gap = |i: usize| (a.x[i] - x).hypot(a.y[i] - y);
        let well = |i: &usize| {
            let i = *i;
            let fed = a.energy[i] + a.broth[i] > 0.35 * a.cap[i]
                && a.water[i] > 0.3 * WATER_FULL
                && a.hurt[i] < 0.3;
            a.energy[i] > 0.0
                && a.age[i] >= HIRED_FROM
                && a.asleep[i] <= 0
                && fed
                && a.pregnant[i] == 0
                && a.plan[i] < 0
                && !self.is_below(i)
                && a.boat[i] < 0
        };
        let mut all: Vec<usize> =
            (0..a.len()).filter(well).filter(|&i| gap(i) < HERD_WITHIN).collect();
        all.sort_by(|&i, &j| gap(i).total_cmp(&gap(j)).then(i.cmp(&j)));
        if all.len() < FEWEST_HANDS {
            return Err(Why::TooFew);
        }
        let i = all[0];
        let mut plan = self.plan_for(i, aim, at, self.tick - SEEN_LATELY - 1, to, pen)?;
        if let Some(p) = pen {
            plan.house = self.pens[p].house;
        }
        self.begin_goal(i, DRIVE, at, None);
        self.settle_mind(i, DONE);
        let q = self.take_on_with(i, plan, all[1..].to_vec());
        Ok(q)
    }

    /// Whoever has set out to hunt cattle or boars, and has others around with time, does it with them: some drive the herd to where
    /// the others wait. Says whether they do.
    pub(crate) fn hunts_together(&mut self, i: usize) -> bool {
        if !self.hunts
            || !self.may_drive()
            || self.agents.no_drive[i] > self.tick
            || !self.is_day_enough()
        {
            return false;
        }
        let Ok(k) = usize::try_from(self.agents.goal_row[i]) else { return false };
        let good = self.animals.food[k] > 0.0
            && self.animals.owner[k] < 0
            && self.animals.pressed[k] < 0
            && matches!(self.animals.kind[k], GRAZER | BOAR);
        let comes = if good { self.who_comes(i) } else { vec![] };
        if comes.len() + 1 < FEWEST_HANDS {
            return false;
        }
        let at = self.animal_tile(k);
        let to = self.where_to_wait(i, k);
        let plan = to.into_iter().find_map(|to| {
            self.plan_for(i, Aim::Kill, at, self.tick - SEEN_LATELY - 1, to, None).ok()
        });
        let Some(mut plan) = plan else { return false };
        (plan.herd, plan.stage) = (vec![(k, self.animals.uid[k])], Stage::Gathers);
        (plan.spot, plan.spread) = self.middle(&plan.herd);
        plan.seen = self.tick;
        self.begin_goal(i, DRIVE, at, None);
        self.settle_mind(i, DONE);
        self.take_on_with(i, plan, comes);
        true
    }

    /// Where the others could wait for a herd that i drives: some way off, best on the side away from i.
    fn where_to_wait(&self, i: usize, k: usize) -> Vec<usize> {
        let (x, y) = (self.animals.x[k], self.animals.y[k]);
        let (dx, dy) = unit((x - self.agents.x[i], y - self.agents.y[i]));
        let place = |far: f64, turn: f64| {
            let (s, c) = turn.sin_cos();
            let (u, v) = (x + far * (dx * c - dy * s), y + far * (dx * s + dy * c));
            self.map
                .grid
                .tile(u.floor() as i32, v.floor() as i32)
                .filter(|&t| self.herd_step(t).is_some())
        };
        [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6]
            .into_iter()
            .filter_map(|turn| place(WAITS_OFF, turn))
            .collect()
    }

    /// Have those who wait the herd within reach?
    fn herd_is_met(&self, plan: &Plan) -> bool {
        plan.hands.iter().filter(|h| h.waits).any(|h| {
            plan.herd.iter().any(|&(k, _)| {
                (self.animals.x[k] - self.agents.x[h.row])
                    .hypot(self.animals.y[k] - self.agents.y[h.row])
                    < MEETS_AT
            })
        })
    }

    /// All go for the nearest of the herd.
    fn fall_upon(&mut self, plan: &mut Plan) {
        for h in &plan.hands {
            let (u, v) = (self.agents.x[h.row], self.agents.y[h.row]);
            let far = |k: usize| (self.animals.x[k] - u).hypot(self.animals.y[k] - v);
            let Some(k) =
                plan.herd.iter().map(|&(k, _)| k).min_by(|&a, &b| far(a).total_cmp(&far(b)))
            else {
                continue;
            };
            let t = self.animal_tile(k);
            self.begin_goal(h.row, CHASE, t, Some(k));
            self.agents.no_drive[h.row] = self.tick + NO_DRIVE_FOR;
            self.settle_mind(h.row, DONE);
        }
        plan.got = plan.herd.len();
        plan.hands.clear();
    }

    /// Is this a goal that people follow together by a plan?
    pub fn drives_by_plan(goal: u8) -> bool {
        goal == DRIVE
    }

    /// Does somebody hold the gate of the pen open for the herd of plan q?
    fn gate_is_held(&self, plan: &Plan) -> bool {
        plan.stage == Stage::Drives
            && plan.pen.is_some()
            && plan.hands.iter().any(|h| {
                h.waits
                    && (self.agents.x[h.row] - h.post.0).hypot(self.agents.y[h.row] - h.post.1)
                        < 2.0
            })
    }

    /// Is animal a let through the gate on tile t, because it is being driven through?
    pub(super) fn is_driven_through(&self, a: usize, t: usize) -> bool {
        let plan =
            usize::try_from(self.animals.pressed[a]).ok().and_then(|q| self.plans[q].as_ref());
        plan.is_some_and(|plan| {
            plan.pen.is_some_and(|p| self.pens[p].gate == t) && self.gate_is_held(plan)
        })
    }

    /// One that is driven runs from all who press on it and not only from the nearest, keeps to its herd, and runs in where it
    /// sees a gate open between the wings. Says whether it ran like that.
    pub(super) fn flees_as_driven(&mut self, a: usize, pace: f64) -> bool {
        let Some(plan) =
            usize::try_from(self.animals.pressed[a]).ok().and_then(|q| self.plans[q].as_ref())
        else {
            return false;
        };
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let near_gate = plan.ways.from((x as i32, y as i32)).is_some_and(|far| far <= 2 * WINGS);
        if let Some(p) = plan.pen.filter(|_| near_gate && self.gate_is_held(plan)) {
            let (gx, gy) = self.map.grid.centre(self.in_pen(p));
            self.goes_near(a, (gx, gy), 0.3, pace);
            return true;
        }
        let mut away = (0.0, 0.0);
        for h in &plan.hands {
            let (dx, dy) = (x - self.agents.x[h.row], y - self.agents.y[h.row]);
            let far = dx.hypot(dy).max(0.3);
            if far <= FELT_FROM {
                away = (away.0 + dx / far.powi(3), away.1 + dy / far.powi(3));
            }
        }
        if away == (0.0, 0.0) {
            return false;
        }
        let (away, home) = (unit(away), unit((plan.spot.0 - x, plan.spot.1 - y)));
        let keeps = KEEPS_TOGETHER * (plan.spread / 3.0).min(1.5);
        let (dx, dy) = unit((away.0 + keeps * home.0, away.1 + keeps * home.1));
        self.go_round(a, dx * pace, dy * pace);
        true
    }
}
