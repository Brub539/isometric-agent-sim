//! What the ground asks of whoever has set out for something: a ladder where a tall step makes the way long,
//! and level squares for what is built or sown.

use super::*;
use crate::agent::weapons::Craft;
use crate::world::mines::Ware;
use crate::world::terrain::SIDES;

/// Tiles around a building in which earth is fetched that is missing there.
const PIT_WITHIN: i32 = 3;

impl World {
    /// The mind has chosen where to go. If a tall step makes the way there much longer than it would be with a ladder,
    /// and hands are free for it, i makes one. The next thing to do for that, or None.
    pub(super) fn over_a_ladder(&mut self, i: usize, there: usize) -> Option<Do> {
        if !self.map.steep {
            return None;
        }
        let at = match usize::try_from(self.agents.rungs_at[i]) {
            Ok(at) => at,
            Err(_) => {
                if self.tick - self.agents.looked_round[i] < LOOKS_ROUND {
                    return None;
                }
                self.agents.looked_round[i] = self.tick;
                let at = self.place_for_ladder(i, there)?;
                self.agents.laid[i] = 0.0;
                at
            }
        };
        // Nothing here may look for a place for another ladder.
        self.agents.rungs_at[i] = -1;
        let next = self.make_ladder(i, at);
        if next.is_some() {
            self.agents.rungs_at[i] = at as i32;
        }
        next
    }

    fn make_ladder(&mut self, i: usize, at: usize) -> Option<Do> {
        let (low, high) = self.ends_of(at).filter(|_| self.takes_ladder(at))?;
        let (makes, seeks) = (self.agents.makes[i], self.agents.seeks[i]);
        if !self.has_wood(i, LADDER_WOOD - 1e-6) {
            let next = self.fetch(i, Ware::Wood, LADDER_WOOD);
            // While it cuts wood that is what it is after, or it would get stone here and put it down again.
            if next != Some(Do::Act(HEW)) {
                self.agents.seeks[i] = seeks;
            }
            return next.filter(|&n| n != Do::Stuck);
        }
        let here = self.ground(i);
        if here != low && here != high {
            let near = [low, high].into_iter().min_by(|&a, &b| {
                let cost = |t| self.way(i, here, t).map_or(f64::INFINITY, |w| w.0);
                cost(a).total_cmp(&cost(b))
            })?;
            return self.step_towards(i, near).map(Do::Act);
        }
        self.agents.rungs_at[i] = at as i32;
        self.agents.makes[i] = 1 + Craft::Ladder as u8;
        let can = self.craft(i, self.tile(i)) == Some(Craft::Ladder);
        if can {
            self.now_does(i, WORKS);
            return Some(Do::Act(MAKE));
        }
        self.agents.makes[i] = makes;
        None
    }

    /// The tall step near by over which a ladder would save i the most on its way, if it saves enough.
    fn place_for_ladder(&self, i: usize, there: usize) -> Option<usize> {
        let a = &self.agents;
        let free = a.held[i] <= 0.0 && a.pail[i] <= 0.0 && (a.load[i] <= 0.0 || self.ware_of(i) == Some(Ware::Wood));
        let calm = GOAL_KINDS[a.goal[i] as usize].1 != FIGHT && a.goal[i] != CHASE;
        if !free || !calm || a.age[i] < ADULT || self.light() < 0.05 {
            return None;
        }
        let (here, grid) = (self.ground(i), self.map.grid);
        let wood = self.has_wood(i, LADDER_WOOD);
        if !wood && self.map.wood[here] < 0 {
            return None;
        }
        let ((x, y), (gx, gy)) = (grid.place(here), grid.place(there));
        let straight = |(x, y): (i32, i32), (u, v): (i32, i32)| {
            let (dx, dy) = ((x - u).abs() as f64, (y - v).abs() as f64);
            dx.max(dy) + 0.41 * dx.min(dy)
        };
        let round = self.way(i, here, there).map_or(f64::from(u16::MAX), |w| w.0);
        if round - straight((x, y), (gx, gy)) < LADDER_SAVES {
            return None;
        }
        let mut best: Option<(f64, usize)> = None;
        for dy in -LADDER_WITHIN..=LADDER_WITHIN {
            for dx in -LADDER_WITHIN..=LADDER_WITHIN {
                let Some(from) = grid.tile(x + dx, y + dy) else { continue };
                for (k, (sx, sy)) in SIDES.into_iter().enumerate() {
                    let Some(to) = grid.tile(x + dx + sx, y + dy + sy) else { continue };
                    let up = self.map.lies(to) > self.map.lies(from);
                    let at = if up { 4 * from + k } else { 4 * to + (k + 2) % 4 };
                    if !self.takes_ladder(at) {
                        continue;
                    }
                    let near = straight((x, y), (x + dx, y + dy));
                    if best.is_some_and(|b| near + straight((x + dx, y + dy), (gx, gy)) >= b.0) {
                        continue;
                    }
                    // Both ends have to be where one gets to without it.
                    let Some((first, _)) = self.way(i, here, from) else { continue };
                    let Some((rest, _)) = self.way(i, to, there) else { continue };
                    let cost = first + rest;
                    if first < 3.0 * near + 6.0 && best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, at));
                    }
                }
            }
        }
        best.filter(|b| round - b.0 >= LADDER_SAVES).map(|b| b.1)
    }

    /// Earth that i carries for no use any more goes to the ground, beside the field.
    pub(super) fn clear_away(&mut self, i: usize, at: usize) -> Option<Do> {
        if self.ware_of(i) != Some(Ware::Earth) || self.agents.load[i] < 1.0 {
            return None;
        }
        let low = self.uneven_field(at).into_iter().rev().find(|s| s.1 < 0);
        if let Some((n, _)) = low {
            if let Some(act) = self.go_on_with(i, n, LAY) {
                self.now_does(i, if act == LAY { WORKS } else { CARRIES });
                return Some(Do::Act(act));
            }
        }
        Some(self.dump(i, &[at]))
    }

    /// One more square of the field comes to the height of the rest.
    pub(super) fn level_field(&mut self, i: usize, at: usize) -> Option<Do> {
        let (n, _) = self.uneven_field(at).into_iter().find(|s| s.1 > 0)?;
        self.dig_there(i, n)
    }

    /// Whoever would make a house of hut h levels the squares that it will take first. None when they are level.
    pub(super) fn level_for_house(&mut self, i: usize, h: usize, at: usize) -> Option<Do> {
        if !self.must_level(h) {
            return None;
        }
        let (plot, _) = self.house_plan(h)?;
        let target = self.map.lies(at);
        let squares: Vec<usize> = self.tiles_of(plot).collect();
        let off = |w: &World, up: bool| {
            let all = squares.iter().copied().filter(|&t| (w.map.lies(t) - target).signum() == if up { 1 } else { -1 });
            all.min_by_key(|&t| (w.map.lies(t) - target).abs())
        };
        if self.ware_of(i) == Some(Ware::Earth) && self.agents.load[i] >= 1.0 {
            let Some(low) = off(self, false) else { return Some(self.dump(i, &squares)) };
            let act = self.go_on_with(i, low, LAY);
            self.now_does(i, if act == Some(LAY) { WORKS } else { CARRIES });
            return Some(act.map_or(Do::Stuck, Do::Act));
        }
        match off(self, true).or_else(|| self.pit_near(i, at, &squares)) {
            Some(t) => Some(self.dig_there(i, t).unwrap_or(Do::Stuck)),
            None => Some(Do::Stuck),
        }
    }

    /// Goes to tile t with free hands and digs there. None if it can't be dug.
    pub(super) fn dig_there(&mut self, i: usize, t: usize) -> Option<Do> {
        if let Some(next) = self.free_hands_for_work(i) {
            return Some(next);
        }
        if self.ware_of(i).is_some_and(|w| w != Ware::Earth) {
            return Some(Do::Act(PUT_DOWN));
        }
        if let Some(next) = self.go(i, t) {
            return Some(next);
        }
        self.now_does(i, WORKS);
        self.can_dig(i, t).then_some(Do::Act(DIG))
    }

    /// Puts its earth down on the nearest free tile that is none of these.
    pub(super) fn dump(&mut self, i: usize, not: &[usize]) -> Do {
        let here = self.ground(i);
        let (x, y) = self.map.grid.place(here);
        let free = |t: usize| {
            !not.contains(&t) && self.map.kind[t] > FRESH && self.home_on(t).is_none() && !self.before_a_door(t) && !self.is_field(t)
        };
        let near = (0..5i32).flat_map(|r| (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (a, b, r))));
        let near = near.filter(|(a, b, r)| a.abs().max(b.abs()) == *r);
        let place = near.filter_map(|(a, b, _)| self.map.grid.tile(x + a, y + b)).find(|&t| free(t));
        match place {
            Some(t) if t != here => {
                self.now_does(i, CARRIES);
                self.go(i, t).unwrap_or(Do::Act(PUT_DOWN))
            }
            _ => Do::Act(PUT_DOWN),
        }
    }

    /// The nearest place to dig a load of earth that is wanted elsewhere: rather off a bank than out of the flat.
    fn pit_near(&self, i: usize, at: usize, not: &[usize]) -> Option<usize> {
        let (x, y) = self.map.grid.place(at);
        let target = self.map.lies(at);
        let near = (-PIT_WITHIN - 1..=PIT_WITHIN).flat_map(|b| (-PIT_WITHIN - 1..=PIT_WITHIN).map(move |a| (a, b)));
        let tiles = near.filter_map(|(a, b)| self.map.grid.tile(x + a, y + b).map(|t| (a.abs().max(b.abs()), t)));
        let good = |t: usize| {
            let bare = self.tiles.plant_at[t] < 0 && !self.lies_a_heap(t);
            !not.contains(&t) && bare && self.off_level(t, self.map.lies(t) - 1).is_some() && self.home_on(t).is_none() && !self.is_field(t) && !self.before_a_door(t)
        };
        let best = tiles.filter(|&(_, t)| good(t)).min_by_key(|&(far, t)| (far + if self.map.lies(t) > target { 0 } else { 3 }, t));
        best.map(|b| b.1).filter(|&t| self.way(i, self.ground(i), t).is_some())
    }
}
