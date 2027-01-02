//! What a village builds to get the ore home: a cart that rolls on the rails of a mine, and a track from its entrance to the
//! store. Who goes with the cart is in goals/carting.rs; who lays and mends the track is sent by council.rs.
//!
//! The steps of a mine, see `World::mine_step`: a hole, then rails and a cart, then a track. Two more have their place
//! here and nobody builds them yet: a lift in the shafts, and an outpost with beds and a store.

use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;

/// A cart. It stands on the track, so many tiles from the entrance, or in a block below.
#[derive(Clone, Debug)]
pub struct Cart {
    /// How far it is made, from 0 to 1.
    pub made: f64,
    pub along: f64,
    pub cell: i32,
    /// Which ore is in it, and how many loads.
    pub lode: u8,
    pub load: f64,
    /// Who goes with it, by uid, or -1.
    pub by: i32,
    /// Which way it rolls: 1 to the store, -1 to the mine.
    pub way: f64,
}

impl Default for Cart {
    fn default() -> Self {
        Cart { made: 0.0, along: 0.0, cell: -1, lode: 0, load: 0.0, by: -1, way: 1.0 }
    }
}

/// One mine that one village works.
#[derive(Clone, Debug, Default)]
pub struct Line {
    /// The tile that one steps out onto, and the number of the village, or -1 for an empty row.
    pub mouth: u32,
    pub village: i32,
    /// Loads that its people have brought out there, and that the cart has brought to the store.
    pub out: f64,
    pub hauled: f64,
    /// Wood that went into it, and ticks of work.
    pub wood: f64,
    pub work: f64,
    /// The tiles of the track, from the entrance to beside the store. Empty as long as there is none.
    pub path: Vec<u32>,
    pub cart: Cart,
}

/// What a mine has by now.
pub const A_HOLE: u8 = 1;
pub const WITH_RAILS: u8 = 2;
pub const WITH_A_TRACK: u8 = 3;

impl World {
    /// The mine of i's village with this entrance.
    pub fn line_at(&self, i: usize, mouth: usize) -> Option<usize> {
        let number = self.villages.number[self.village_of(i)?];
        self.lines.iter().position(|l| l.village == number && l.mouth as usize == mouth)
    }

    /// Whether villages build and use any of this from now on. Without it everybody lets go of the carts.
    pub fn lay_tracks(&mut self, yes: bool) {
        self.tracks = yes;
        if !yes {
            (0..self.lines.len()).for_each(|k| self.leave_cart(k));
        }
    }

    /// How far the mine k has come.
    pub fn mine_step(&self, k: usize) -> u8 {
        match &self.lines[k] {
            _ if self.is_whole(k) => WITH_A_TRACK,
            l if l.cart.made >= 1.0 => WITH_RAILS,
            _ => A_HOLE,
        }
    }

    /// May a village take its mines to this step? For whoever decides what a village builds next.
    pub fn may_reach(&self, _v: usize, step: u8) -> bool {
        self.tracks && step <= WITH_A_TRACK
    }

    /// Does the track of mine k reach the store, and can a cart get over all of it?
    pub fn is_whole(&self, k: usize) -> bool {
        let path = &self.lines[k].path;
        !path.is_empty() && path.iter().all(|&t| self.tiles.rails[t as usize] >= CARRIES_CARTS)
    }

    /// Is there a track on tile t, or will there be one?
    #[inline]
    pub fn on_track(&self, t: usize) -> bool {
        self.tiles.rails[t] > 0.0
    }

    /// Loads of wood for the track on the n-th tile of mine k, all of it.
    fn sleepers(&self, k: usize, n: usize) -> f64 {
        let path = &self.lines[k].path;
        let lies = |n: usize| self.map.lies(path[n] as usize);
        let steep = n > 0 && lies(n) != lies(n - 1) || n + 1 < path.len() && lies(n) != lies(n + 1);
        TRACK_WOOD * if steep { RAMP } else { 1.0 }
    }

    /// Loads of wood that a track along this way takes, with its ramps and bridges.
    pub fn track_takes(&self, path: &[u32]) -> f64 {
        let ramps = path.windows(2).filter(|w| self.map.lies(w[0] as usize) != self.map.lies(w[1] as usize)).count();
        let bridges = path.iter().filter(|&&t| self.wants_bridge(t as usize)).count();
        TRACK_WOOD * (path.len() as f64 + 2.0 * (RAMP - 1.0) * ramps as f64) + BRIDGE_WOOD * bridges as f64
    }

    /// Where on the track of mine k somebody is who stands on or beside it, in tiles from the entrance.
    pub(crate) fn along_track(&self, k: usize, (x, y): (f64, f64)) -> Option<f64> {
        let path = &self.lines[k].path;
        let at = |n: usize| self.map.grid.centre(path[n] as usize);
        let far = |(u, v): (f64, f64)| (u - x) * (u - x) + (v - y) * (v - y);
        let near = (0..path.len()).map(|n| (far(at(n)), n)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        if near.0 > 4.0 {
            return None;
        }
        let mut best = (near.0, near.1 as f64);
        for n in near.1.saturating_sub(1)..(near.1 + 1).min(path.len() - 1) {
            let ((ax, ay), (bx, by)) = (at(n), at(n + 1));
            let s = ((x - ax) * (bx - ax) + (y - ay) * (by - ay)).clamp(0.0, 1.0);
            let d = far((between([ax, bx], s), between([ay, by], s)));
            if d < best.0 {
                best = (d, n as f64 + s);
            }
        }
        Some(best.1)
    }

    /// Where the cart of mine k stands out of doors.
    pub fn cart_at(&self, k: usize) -> (f64, f64) {
        let l = &self.lines[k];
        if l.path.is_empty() {
            return self.map.grid.centre(l.mouth as usize);
        }
        let n = (l.cart.along.max(0.0) as usize).min(l.path.len() - 1);
        let (a, b) = (l.path[n] as usize, l.path[(n + 1).min(l.path.len() - 1)] as usize);
        let ((ax, ay), (bx, by), s) = (self.map.grid.centre(a), self.map.grid.centre(b), l.cart.along - n as f64);
        (between([ax, bx], s), between([ay, by], s))
    }

    /// The loads that the cart which i goes with holds: more behind an ox.
    pub(crate) fn cart_holds(&self, i: usize) -> f64 {
        if self.agents.leads[i] >= 0 { DRAWN } else { PUSHED }
    }

    /// The cart that i goes with, if it does.
    pub fn cart_of(&self, i: usize) -> Option<usize> {
        usize::try_from(self.agents.rolls[i]).ok()
    }

    /// Is i where it can push the cart of mine k or put something into it?
    pub(crate) fn has_cart_at_hand(&self, i: usize, k: usize) -> bool {
        let cart = &self.lines[k].cart;
        if self.is_below(i) || cart.cell >= 0 {
            return self.agents.below[i] == cart.cell;
        }
        let (x, y) = self.cart_at(k);
        (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= if self.agents.leads[i] >= 0 { 2.0 * AT_CART } else { AT_CART }
    }

    /// The share of its pace that is left to i with its cart.
    pub(crate) fn cart_pace(&self, i: usize) -> f64 {
        let Some(k) = self.cart_of(i).filter(|&k| self.has_cart_at_hand(i, k)) else { return 1.0 };
        let full = (self.lines[k].cart.load / self.cart_holds(i)).min(1.0);
        between(if self.agents.leads[i] >= 0 { OX_PACE } else { PUSH_PACE }, full)
    }

    /// What its cart adds to the weight that i moves.
    pub(crate) fn cart_weighs(&self, i: usize) -> f64 {
        match self.cart_of(i) {
            Some(k) if self.agents.leads[i] < 0 && self.has_cart_at_hand(i, k) => PUSH_WEIGHT * (1.0 + self.lines[k].cart.load),
            _ => 0.0,
        }
    }

    /// Somebody of a village has brought so many loads out onto tile t. The first makes this a mine of theirs.
    pub(crate) fn comes_out_with(&mut self, i: usize, t: usize, loads: f64) {
        let Some(v) = self.village_of(i).filter(|_| self.tracks) else { return };
        let k = self.line_at(i, t).unwrap_or_else(|| {
            let line = Line { mouth: t as u32, village: self.villages.number[v], ..Line::default() };
            match self.lines.iter().position(|l| l.village < 0) {
                Some(k) => {
                    self.lines[k] = line;
                    k
                }
                None => {
                    self.lines.push(line);
                    self.lines.len() - 1
                }
            }
        });
        self.lines[k].out += loads;
    }

    /// The tile of the track of mine k nearest to tile t where there is still something to lay or to mend, and where one
    /// stands for that: on it, or beside it on the track where it needs a bridge first.
    pub(crate) fn lacks_track(&self, k: usize, t: usize) -> Option<(usize, usize)> {
        let (path, (x, y)) = (&self.lines[k].path, self.map.grid.place(t));
        let far = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            (x - u).abs() + (y - v).abs()
        };
        let stand = |n: usize| {
            let there = path[n] as usize;
            if !self.wants_bridge(there) {
                return Some((there, there));
            }
            let beside = [n.wrapping_sub(1), n + 1].into_iter().filter_map(|m| path.get(m)).map(|&m| m as usize);
            beside.filter(|&m| !self.wants_bridge(m)).min_by_key(|&m| far(m)).map(|m| (there, m))
        };
        let wants = |n: &usize| self.tiles.rails[path[*n] as usize] < MEND_TRACK;
        (0..path.len()).filter(wants).filter_map(stand).min_by_key(|s| far(s.1))
    }

    /// Has some of the track of mine k worn so far that it should be mended?
    pub fn worn_track(&self, k: usize) -> bool {
        self.tracks && self.lines[k].path.iter().any(|&t| self.tiles.rails[t as usize] > PEGGED && self.tiles.rails[t as usize] < MEND_TRACK)
    }

    /// How many more hands a village sends to lay rails or to prop up the mine on tile t.
    pub(crate) fn wants_hands(&self, goal: u8, t: usize) -> usize {
        let a = &self.agents;
        let at_it = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.goal[i] == goal && a.goal_at[i] == t as i32).count();
        if self.tracks && goal != MINE { TRACK_HANDS.saturating_sub(at_it) } else { usize::MAX }
    }

    /// What the mines of village v want next of wood and work, and then whether ore waits for a cart: the goal, the
    /// entrance, and what somebody who goes there is after.
    pub fn what_tracks_want(&self, v: usize) -> Vec<(u8, usize, i32)> {
        let mut wants = vec![];
        let number = self.villages.number[v];
        let a = &self.agents;
        let ours = |k: &usize| self.lines[*k].village == number;
        let goes_there = |t: u32| (0..a.len()).any(|i| a.energy[i] > 0.0 && a.goal[i] == MINE && a.goal_at[i] == t as i32 && a.seam[i] <= -2);
        let digs_there = |t: u32| (0..a.len()).any(|i| a.energy[i] > 0.0 && a.goal[i] == MINE && a.goal_at[i] == t as i32 && a.seam[i] >= 0);
        let mut mines: Vec<usize> = (0..self.lines.len()).filter(ours).collect();
        // The one that has given most comes first.
        mines.sort_by(|&j, &k| self.lines[k].out.total_cmp(&self.lines[j].out));
        // A mine that is worked out gets nothing new.
        let has_ore = |t: u32| self.below.doors.iter().any(|d| d.tile == t && d.finds[0].iter().any(|f| f.cell >= 0));
        for &k in &mines {
            let l = &self.lines[k];
            let cart = l.cart.made < 1.0 && l.out >= WORTH_A_CART && self.may_reach(v, WITH_RAILS) && has_ore(l.mouth);
            // Where there are maintainers they mend it. What is new is for anybody.
            let pegged = l.path.iter().any(|&t| self.tiles.rails[t as usize] <= PEGGED);
            let kept = self.maintains && self.maintainers(v) > 0;
            let track = l.cart.made >= 1.0 && (pegged || !kept && self.worn_track(k));
            if (cart || track) && self.wants_hands(LAY_TRACK, l.mouth as usize) > 0 {
                wants.push((LAY_TRACK, l.mouth as usize, -1));
                break;
            }
        }
        for &k in mines.iter().filter(|&&k| self.lines[k].cart.by < 0 && self.is_whole(k)) {
            let (cart, t) = (&self.lines[k].cart, self.lines[k].mouth);
            if cart.made < 1.0 || cart.cell >= 0 && !self.rails_lead_out(cart.cell as usize, t as usize) || goes_there(t) {
                continue;
            }
            if cart.load >= 1.0 {
                wants.push((MINE, t as usize, -2 - (cart.lode - FIRST_LODE) as i32));
            } else if let Some((lode, _)) = self.heap_for_cart(t as usize, number).filter(|h| h.1 >= if digs_there(t) { HEAP_FOR_A_CART } else { 1.0 }) {
                wants.push((MINE, t as usize, -2 - (lode - FIRST_LODE) as i32));
            }
        }
        wants
    }

    /// The ore that most lies of at entrance t and that a village may take: its kind and how many loads.
    pub fn heap_for_cart(&self, t: usize, number: i32) -> Option<(u8, f64)> {
        let free = |whose: Whose| matches!(whose, Whose::Nobody) || whose == Whose::Village(number);
        let here = self.ore_lying().filter(|&(n, _, whose)| n as usize == t && free(whose));
        here.map(|(_, lode, _)| (lode, self.ore_at(lode, t))).max_by(|a, b| a.1.total_cmp(&b.1))
    }

    // Building it.

    /// Is tile t taken by something that no track goes through?
    fn blocks_track(&self, t: usize) -> bool {
        let sea = self.map.kind[t] == SEA && !self.map.floored(t);
        let wall = self.work_on(t).is_some_and(|k| !self.works.gate[k]);
        // It goes through a gate of the village's wall, also where the wall is only staked out.
        let ring = self.ring_on(t) == RING_WALL;
        sea || wall || ring || self.home_on(t).is_some() || self.site_on(t).is_some() || self.is_field(t) || self.tiles.grave[t] || self.pen_around(t).is_some()
    }

    /// Has somebody to set posts into the water of tile t before a track can lie there?
    fn wants_bridge(&self, t: usize) -> bool {
        self.map.kind[t] == FRESH && !self.map.floored(t)
    }

    /// What tile t costs for a new track, or None where it can't lie. In a village it keeps to the lanes and the green.
    fn track_costs(&self, t: usize) -> Option<u32> {
        if self.blocks_track(t) || self.tiles.rest[t] || self.tiles.fire[t] > 0 {
            return None;
        }
        let lane = !self.on_plan || self.in_lane(t);
        let off = match self.meant_for(t) {
            _ if self.wants_bridge(t) => OVER_WATER,
            _ if lane => 0,
            WILD | GREEN => OFF_LANE,
            _ => THROUGH_LOTS,
        };
        let woods = if self.tiles.trees[t] >= CLEARED { THROUGH_WOOD } else { 0 };
        Some(if self.on_track(t) { 4 } else { 10 + off + woods })
    }

    /// The cheapest way for a track from tile `from` to beside the home or store on tile `to`: along lanes, around hills
    /// and woods, with as few steps up and down as can be.
    pub fn way_for_track(&self, from: usize, to: usize) -> Vec<u32> {
        let grid = self.map.grid;
        let ((ax, ay), (bx, by)) = (grid.place(from), grid.place(to));
        let (x0, y0) = ((ax.min(bx) - TRACK_AROUND).max(0), (ay.min(by) - TRACK_AROUND).max(0));
        let (x1, y1) = ((ax.max(bx) + TRACK_AROUND).min(grid.w as i32 - 1), (ay.max(by) + TRACK_AROUND).min(grid.h as i32 - 1));
        let wide = (x1 - x0 + 1) as usize;
        let cell = |t: usize| {
            let (x, y) = grid.place(t);
            (y - y0) as usize * wide + (x - x0) as usize
        };
        let size = wide * (y1 - y0 + 1) as usize;
        let (mut cost, mut came) = (vec![u32::MAX; size], vec![u32::MAX; size]);
        // Everybody who waits, by what it has cost so far: no step costs as much as 128.
        let mut waits: Vec<Vec<u32>> = vec![vec![]; 128];
        cost[cell(from)] = 0;
        waits[0].push(from as u32);
        let (mut now, mut left) = (0usize, 1usize);
        while left > 0 {
            let Some(t) = waits[now % 128].pop() else {
                now += 1;
                continue;
            };
            left -= 1;
            let t = t as usize;
            if cost[cell(t)] != now as u32 {
                continue;
            }
            if self.is_beside(t, to) {
                let (mut path, mut at) = (vec![t as u32], t);
                while at != from {
                    at = came[cell(at)] as usize;
                    path.push(at as u32);
                }
                path.reverse();
                return if path.len() <= TRACK_LONG { path } else { vec![] };
            }
            let (x, y) = grid.place(t);
            for (sx, sy) in crate::world::terrain::SIDES {
                let (u, v) = (x + sx, y + sy);
                if u < x0 || u > x1 || v < y0 || v > y1 {
                    continue;
                }
                let Some(n) = grid.tile(u, v) else { continue };
                let rise = (self.map.lies(n) - self.map.lies(t)).unsigned_abs() as usize;
                let Some(cost_of_it) = self.track_costs(n).filter(|_| rise < UP_A_LEVEL.len()) else { continue };
                let more = cost_of_it + UP_A_LEVEL[rise];
                let all = now as u32 + more;
                if all < cost[cell(n)] {
                    (cost[cell(n)], came[cell(n)]) = (all, t as u32);
                    waits[all as usize % 128].push(n as u32);
                    left += 1;
                }
            }
        }
        vec![]
    }

    /// Is the way of this track still free, and does it end beside the store?
    fn still_leads(&self, k: usize, store: usize) -> bool {
        let path = &self.lines[k].path;
        let ends = path.last().is_some_and(|&t| self.is_beside(t as usize, store));
        ends && path.iter().skip(1).all(|&t| !self.blocks_track(t as usize))
    }

    /// Looks where the track of mine k goes, and pegs it out. What lay along the old way and not along the new one is given up.
    fn peg_out(&mut self, k: usize, path: Vec<u32>) {
        let old = std::mem::replace(&mut self.lines[k].path, path);
        for &t in &old {
            if !self.lines.iter().any(|l| l.village >= 0 && l.path.contains(&t)) {
                self.tiles.rails[t as usize] = 0.0;
            }
        }
        for n in 0..self.lines[k].path.len() {
            let t = self.lines[k].path[n] as usize;
            self.tiles.rails[t] = self.tiles.rails[t].max(PEGGED);
        }
        let l = &mut self.lines[k];
        l.cart.along = l.cart.along.min((l.path.len().max(1) - 1) as f64);
    }

    /// i works on the cart of its mine or on the track under its feet. Returns the energy it took.
    pub(crate) fn lay_track(&mut self, i: usize) -> f64 {
        let (here, mouth) = (self.ground(i), self.agents.goal_at[i].max(0) as usize);
        let Some(k) = self.line_at(i, mouth) else { return 0.0 };
        let aims = usize::try_from(self.agents.aims[i]).ok();
        let t = aims.filter(|&n| self.at_hand(here, n) && self.lines[k].path.contains(&(n as u32))).unwrap_or(here);
        let pace = self.agents.mass[i] * self.pace_at(i, WOODWORK);
        let cart = self.lines[k].cart.made < 1.0 && here == mouth;
        let place = self.lines[k].path.iter().position(|&n| n as usize == t);
        if !cart && place.is_some() && self.wants_bridge(t) {
            return self.set_posts(i, k, t, pace);
        }
        let (wood, work) = match place {
            _ if cart => (CART_WOOD, CART_WORK),
            Some(n) if self.tiles.rails[t] < 1.0 => {
                let wood = self.sleepers(k, n);
                (wood, TRACK_WORK * wood / TRACK_WOOD)
            }
            _ => return 0.0,
        };
        let has = if cart { self.lines[k].cart.made } else { self.tiles.rails[t] };
        // With the last of its wood it does what that is enough for.
        let some = (pace / work).min(1.0 - has).min(self.agents.load[i] / wood);
        if !self.use_wood(i, wood * some) {
            return 0.0;
        }
        self.practise(i, WOODWORK);
        self.agents.worked[i] = true;
        self.lines[k].wood += wood * some;
        self.lines[k].work += 1.0;
        let done = if has + some > 1.0 - 1e-9 { 1.0 } else { has + some };
        if cart {
            self.lines[k].cart = Cart { made: done, ..Cart::default() };
            return WORK_COST;
        }
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            self.uproot(f);
        }
        if self.tiles.trees[t] > 0.0 {
            self.set_trees(t, 0.0);
        }
        self.tiles.rails[t] = done;
        WORK_COST
    }

    /// A bridge over the water of tile t: its posts one after another, and then it carries whoever comes.
    fn set_posts(&mut self, i: usize, k: usize, t: usize, pace: f64) -> f64 {
        let (wood, each) = (BRIDGE_WOOD / PILLARS as f64, BRIDGE_WORK / PILLARS as f64);
        let some = (pace / each).min(self.agents.load[i] / wood);
        if !self.use_wood(i, wood * some) {
            return 0.0;
        }
        let l = &mut self.lines[k];
        (l.wood, l.work, self.agents.worked[i]) = (l.wood + wood * some, l.work + 1.0, true);
        self.practise(i, WOODWORK);
        self.agents.laid[i] += some;
        if self.agents.laid[i] >= 1.0 - 1e-9 {
            self.agents.laid[i] = 0.0;
            self.set_pillar(t);
            self.note(crate::world::Kind::Propped, self.agents.uid[i], -1, t);
        }
        WORK_COST
    }

    /// Ore that came out with a cart lies at the entrance as long as no track leads on from there.
    pub(crate) fn empty_at_mouth(&mut self, k: usize) {
        let l = &self.lines[k];
        let (mouth, lode, load, whose) = (l.mouth as usize, l.cart.lode, l.cart.load, Whose::Village(l.village));
        if load > 0.0 && l.cart.cell < 0 && l.cart.along < 0.5 && !self.is_whole(k) {
            self.lay_ore(lode, mouth, load, whose);
            self.lines[k].cart.load = 0.0;
        }
    }

    /// What i does with its hands at the cart that it goes with: puts in what it has on its shoulder or what lies there,
    /// or empties it. None if there is nothing to do.
    pub(crate) fn handle_cart(&mut self, i: usize) -> Option<f64> {
        let k = self.cart_of(i).filter(|&k| self.has_cart_at_hand(i, k))?;
        let (holds, whole) = (self.cart_holds(i), self.is_whole(k));
        let (lode, load, along) = (self.lines[k].cart.lode, self.lines[k].cart.load, self.lines[k].cart.along);
        let room = |kind: u8| load < holds - 1e-9 && (load <= 0.0 || lode == kind);
        let (mine, some) = (self.agents.lode[i], self.agents.load[i]);
        self.agents.worked[i] = true;
        let puts_in = |w: &mut World, kind: u8, some: f64| {
            let cart = &mut w.lines[k].cart;
            (cart.lode, cart.load) = (kind, (cart.load + some).min(holds));
        };
        if self.is_below(i) {
            if mine == 0 || some <= 0.0 || !room(mine) {
                return None;
            }
            puts_in(self, mine, some);
            let a = &mut self.agents;
            (a.load[i], a.ore[i], a.load_whose[i], a.goal_had[i]) = (0.0, false, 0, 0.0);
            return Some(WORK_COST);
        }
        let last = self.lines[k].path.len().max(1) - 1;
        let mouth = self.lines[k].mouth as usize;
        if load > 0.0 && whole && along >= last as f64 - 0.5 {
            let store = self.villages.number.iter().position(|&n| n == self.lines[k].village).and_then(|v| self.storehouse(v))?;
            let some = load.min(1.0);
            self.stow_ore(store, lode, some);
            let l = &mut self.lines[k];
            (l.cart.load, l.hauled) = (if load - some < 1e-9 { 0.0 } else { load - some }, l.hauled + some);
            self.agents.goal_had[i] = 1.0;
            self.note(crate::world::Kind::Hauled, self.agents.uid[i], lode as i32, self.homes.tile[store] as usize);
            return Some(WORK_COST);
        }
        if along > 0.5 {
            return None;
        }
        if load > 0.0 && !whole {
            self.empty_at_mouth(k);
            return Some(WORK_COST);
        }
        let (kind, lies) = self.heap_for_cart(mouth, self.lines[k].village).filter(|h| whole && room(h.0))?;
        let some = self.take_ore(kind, mouth, lies.min(1.0).min(holds - load));
        puts_in(self, kind, some);
        Some(WORK_COST)
    }

    /// So many loads of ore go into home or store h, where each is of its use.
    pub(crate) fn stow_ore(&mut self, h: usize, lode: u8, some: f64) {
        if lode == COAL {
            // It burns in the hearth, and some is put by for the forge.
            self.homes.wood[h] = (self.homes.wood[h] + COAL_WOOD * some).min(WOODPILE);
        }
        if lode == CLAY {
            // It is burnt into pots in the hearth, which do as barrels.
            self.homes.barrels[h] = (self.homes.barrels[h] + POTS * some).min(BARRELS);
        } else {
            self.lay_ore(lode, self.homes.tile[h] as usize, some, Whose::Nobody);
        }
    }

    // What goes by itself.

    /// Once in a tick, after people have done what they do: carts go along with whoever pushes them, and tracks wear.
    pub fn see_to_tracks(&mut self) {
        if !self.tracks || self.lines.is_empty() {
            return;
        }
        for k in 0..self.lines.len() {
            if self.lines[k].village >= 0 {
                self.roll_cart(k);
            }
        }
        if self.tick % LOOKS_AT_TRACKS == 0 {
            self.look_at_tracks();
        }
    }

    /// Lets go of the cart of mine k, which stays where it is with what is in it.
    pub(crate) fn leave_cart(&mut self, k: usize) {
        if let Some(i) = self.agents.uid.iter().position(|&u| u == self.lines[k].cart.by) {
            self.agents.rolls[i] = -1;
        }
        self.lines[k].cart.by = -1;
    }

    fn roll_cart(&mut self, k: usize) {
        let by = self.lines[k].cart.by;
        if by < 0 {
            return;
        }
        let a = &self.agents;
        let at_it = |&i: &usize| a.rolls[i] == k as i32 && a.goal[i] == MINE && a.goal_at[i] >= 0 && a.asleep[i] <= 0;
        let Some(i) = self.row_of(by).filter(at_it) else { return self.leave_cart(k) };
        if self.is_below(i) || self.agents.moved[i] <= 0.0 || self.lines[k].cart.cell >= 0 || self.lines[k].path.is_empty() || !self.has_cart_at_hand(i, k) {
            return;
        }
        // The one who pushes walks behind it, an ox before it.
        let Some(here) = self.along_track(k, (self.agents.x[i], self.agents.y[i])) else { return };
        let last = (self.lines[k].path.len() - 1) as f64;
        let was = self.lines[k].cart.along;
        let ahead = if self.agents.leads[i] >= 0 { -1.9 } else { 0.55 };
        let to = (here + ahead * self.lines[k].cart.way).clamp(0.0, last);
        // It doesn't roll back while its people turn round.
        let moves = (to - was).clamp(-LONGEST_STRIDE, LONGEST_STRIDE);
        if moves * self.lines[k].cart.way <= 0.0 {
            return;
        }
        let whole = self.is_whole(k);
        if !whole && self.tiles.rails[self.lines[k].path[(was + moves).round() as usize] as usize] < CARRIES_CARTS {
            return;
        }
        self.lines[k].cart.along = was + moves;
        let t = self.lines[k].path[(was + moves).round() as usize] as usize;
        let wears = TRACK_WEARS * (0.5 + self.lines[k].cart.load) * moves.abs();
        self.tiles.rails[t] = (self.tiles.rails[t] - wears).max(PEGGED);
    }

    /// The cart that i goes with comes along from one block to the next, as far as there are rails. Out of doors it stands
    /// at the entrance.
    pub(crate) fn cart_comes_along(&mut self, i: usize, from: i32, to: i32) {
        let Some(k) = self.cart_of(i) else { return };
        let (cell, along) = (self.lines[k].cart.cell, self.lines[k].cart.along);
        if cell != from || from < 0 && along > 0.5 {
            return;
        }
        if to < 0 {
            self.lines[k].cart.cell = -1;
            (self.lines[k].cart.along, self.lines[k].cart.way) = (0.0, 1.0);
        } else if self.rails_lead_out(to as usize, self.lines[k].mouth as usize) {
            self.lines[k].cart.cell = to;
        }
    }

    /// Weather, water and fire on the tracks, and whether they still lead to the store.
    fn look_at_tracks(&mut self) {
        for k in 0..self.lines.len() {
            let Some(v) = self.villages.number.iter().position(|&n| n >= 0 && n == self.lines[k].village) else {
                if self.lines[k].village >= 0 {
                    self.give_up_mine(k);
                }
                continue;
            };
            let (cart, out) = (&self.lines[k].cart, &self.below.out);
            if cart.by < 0 && usize::try_from(cart.cell).is_ok_and(|c| out[c] == crate::world::below::SHUT_IN) {
                // It lies under a fallen roof, with what was in it.
                self.lines[k].cart = Cart::default();
            }
            for n in 0..self.lines[k].path.len() {
                let t = self.lines[k].path[n] as usize;
                let ticks = LOOKS_AT_TRACKS as f64;
                let harm = TRACK_ROTS + TRACK_SWEPT * self.is_flooded(t) as u8 as f64 + TRACK_BURNS * (self.tiles.blaze[t] > 0.0) as u8 as f64;
                self.tiles.rails[t] = (self.tiles.rails[t] - harm * ticks).max(PEGGED);
            }
            let Some(store) = self.storehouse(v).map(|h| self.homes.tile[h] as usize) else { continue };
            let l = &self.lines[k];
            let wanted = l.cart.made >= 1.0 && l.out >= WORTH_A_TRACK && self.may_reach(v, WITH_A_TRACK);
            if l.path.is_empty() && !wanted || !l.path.is_empty() && self.still_leads(k, store) {
                continue;
            }
            let path = self.way_for_track(l.mouth as usize, store);
            // Nobody lays a long one, or builds bridges, for a mine that gives next to nothing.
            if l.path.is_empty() && l.out < self.track_takes(&path) {
                continue;
            }
            if !path.is_empty() || !l.path.is_empty() {
                // Whoever pushes the cart finds its way anew.
                self.leave_cart(k);
                self.peg_out(k, path);
            }
        }
    }

    /// The village is gone. What was in the cart lies there, and the track rots away.
    fn give_up_mine(&mut self, k: usize) {
        self.leave_cart(k);
        let (lode, load, cell) = (self.lines[k].cart.lode, self.lines[k].cart.load, self.lines[k].cart.cell);
        if load > 0.0 && cell < 0 {
            let (x, y) = self.cart_at(k);
            if let Some(t) = self.map.grid.tile(x as i32, y as i32) {
                self.lay_ore(lode, t, load, Whose::Nobody);
            }
        }
        self.lines[k].village = -1;
        self.peg_out(k, vec![]);
        self.lines[k] = Line { village: -1, ..Line::default() };
    }
}
