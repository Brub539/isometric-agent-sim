//! Ground that people dig away and build up, pillars set into it, and how much of a tile is firm enough
//! to carry a building. What it is good for nobody is told: a ditch leads water where it runs, a bank
//! keeps it out, and two loads deep or high is a step, four a cliff.

use super::mines::{Ware, NONE};
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// The four patches along each side of a plot, for the sides in the order of the compass steps 1, 3, 5
/// and 7, and the one in each corner, for the steps 2, 4, 6 and 8. Bit 4 * y + x.
const EDGES: [u16; 9] = [0, 0x8888, 0x8000, 0xF000, 0x1000, 0x1111, 0x0001, 0x000F, 0x0008];

impl World {
    /// How many of the 4 by 4 patches of tile t carry something. Those along water and along the edge of
    /// a cliff give way, open water carries nothing, and each pillar holds up four.
    pub fn firm(&self, t: usize) -> u32 {
        if self.map.floored(t) {
            return PATCHES;
        }
        let held = PILLAR_HOLDS * self.map.props[t] as u32;
        (PATCHES - self.soft_patches(t).count_ones() + held).min(PATCHES)
    }

    /// Which of the patches of tile t are soft, a bit for each, whatever pillars there are among them. None under a
    /// floor.
    pub fn soft_patches(&self, t: usize) -> u16 {
        let map = &self.map;
        if map.floored(t) {
            return 0;
        }
        let mut soft = if map.kind[t] <= FRESH { u16::MAX } else { 0 };
        let (x, y) = map.grid.place(t);
        for a in 1..AROUND {
            let Some(n) = map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            let cliff = map.lies(t) - map.lies(n) > MAX_STEP;
            if map.kind[n] <= FRESH || cliff {
                soft |= EDGES[a];
            }
        }
        soft
    }

    /// The strongest home that the ground on tile t carries.
    pub fn carries_home(&self, t: usize) -> f64 {
        if !self.set.has(EARTHWORKS) {
            return HOUSE;
        }
        match self.firm(t) {
            FIRM_HOUSE.. => HOUSE,
            FIRM_HUT.. => SOUND_HUT,
            FIRM_WINDBREAK.. => WINDBREAK,
            _ => 0.0,
        }
    }

    /// Is there ground on tile t in which a seed holds, or a bed of earth on pillars?
    pub fn carries_plant(&self, t: usize) -> bool {
        !self.set.has(EARTHWORKS) || self.firm(t) >= FIRM_PLANT
    }

    /// How well plants grow on what covers tile t.
    #[inline]
    pub fn growth(&self, t: usize) -> f64 {
        match self.map.props[t] {
            BED.. => GROWTH[GRASS as usize],
            PILLARS => 0.0,
            _ if self.map.is_salt(t) => 0.0,
            _ => GROWTH[self.map.kind[t] as usize] * (1.0 + ASH_FEEDS * self.ash.get(t).copied().unwrap_or(0.0)),
        }
    }

    /// Would anybody still get off tile t on foot, if it were so many loads of earth higher?
    fn leaves_way(&self, t: usize, higher: i32) -> bool {
        let mut way = false;
        self.map.grid.sides(t, |n| way |= (self.map.lies(t) + higher - self.map.lies(n)).abs() <= MAX_STEP);
        way && !self.shuts_in(t, higher as f64 * EARTH_RISE)
    }

    /// If the top of tile t, or of the wall on it, were so many levels higher: would that shut anybody in, there or
    /// beside it, in a place that no walking and no climbing with bare hands leads out of?
    pub(super) fn shuts_in(&self, t: usize, higher: f64) -> bool {
        if !self.map.steep {
            return false;
        }
        let top = |n: usize| self.map.height(n) + self.footing(n) + if n == t { higher } else { 0.0 };
        let (grid, (x, y)) = (self.map.grid, self.map.grid.place(t));
        let beside = |x: i32, y: i32| (1..AROUND).filter_map(move |a| grid.tile(x + STEP_X[a], y + STEP_Y[a]));
        // Only a step that is too high for bare hands shuts anything.
        let tall: Vec<usize> = beside(x, y).filter(|&n| (top(n) - top(t)).abs() > CLIMBED).collect();
        if tall.is_empty() {
            return false;
        }
        let gets_out = |from: usize| {
            let mut seen = vec![from];
            let mut k = 0;
            while k < seen.len() && seen.len() < ROOM_ENOUGH {
                let n = seen[k];
                k += 1;
                let (x, y) = grid.place(n);
                for m in beside(x, y) {
                    if self.map.kind[m] == SEA {
                        return true;
                    }
                    if (top(m) - top(n)).abs() <= CLIMBED && !seen.contains(&m) {
                        seen.push(m);
                    }
                }
            }
            seen.len() >= ROOM_ENOUGH
        };
        !gets_out(t) || tall.into_iter().any(|n| !gets_out(n))
    }

    /// By how many levels tile t rises when so many loads of earth are added.
    fn rises(&self, t: usize, loads: i8) -> i32 {
        let dug = self.map.dug[t];
        ((dug + loads) / EARTH_LEVEL - dug / EARTH_LEVEL) as i32
    }

    /// The home that i is building on: the ground around it may be levelled up to its door.
    fn levels_for(&self, i: usize) -> Option<usize> {
        let builds = matches!(self.agents.goal[i], SETTLE | MASON);
        usize::try_from(self.agents.goal_at[i]).ok().filter(|_| builds).and_then(|t| self.home_on(t))
    }

    /// Can i dig where it stands? Its hands must hold nothing but earth.
    pub fn can_dig(&self, i: usize, t: usize) -> bool {
        let (a, map) = (&self.agents, &self.map);
        let free = a.held[i] <= 0.0 && a.pail[i] <= 0.0 && a.load[i] < 1.0;
        let alike = a.load[i] <= 0.0 || self.ware_of(i) == Some(Ware::Earth);
        let soft = !matches!(map.kind[t], SEA | FOREST | ROCK | SNOW) && map.mines[t] == NONE;
        let bare = self.tiles.home[t] < 0
            && self.tiles.work[t] < 0
            && self.tiles.fire[t] <= 0
            && self.tiles.site[t] < 0
            && !self.tiles.grave[t]
            && !self.tiles.rest[t]
            && !self.before_door_of(t, self.levels_for(i))
            && !self.tiles.wet[t]
            && !self.tiles.ice[t]
            && map.props[t] == 0;
        let deeper = map.dug[t] > -MOST_EARTH && map.level[t] as i32 + self.rises(t, -1) >= 1;
        self.set.has(EARTHWORKS)
            && free
            && alike
            && soft
            && bare
            && deeper
            && !self.is_field(t)
            && self.leaves_way(t, -1)
    }

    /// Digs some of a load out of the ground. Once it is full the ground is so much lower.
    pub fn dig(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_dig(i, t) {
            return 0.0;
        }
        let some = self.agents.mass[i] * (DIGGING + TOOL_DIGGING * self.edge(i));
        let a = &mut self.agents;
        a.load[i] = (a.load[i] + some).min(1.0);
        (a.rock[i], a.ore[i], a.earth[i], a.cut[i], a.worked[i]) = (true, false, true, 0.0, true);
        a.coal[i] = false;
        if self.agents.load[i] > 1.0 - 1e-9 {
            self.agents.load[i] = 1.0;
            self.heap_up(t, -1);
            self.note(Kind::Dug, self.agents.uid[i], -1, t);
        }
        self.blunt(i, TOOL_WEAR);
        WORK_COST
    }

    /// Could i put a load of earth on tile n?
    pub(super) fn takes_earth(&self, i: usize, n: usize) -> bool {
        let map = &self.map;
        let open =
            self.tiles.work[n] < 0 && !matches!(map.kind[n], SEA | FOREST) && self.may_raise_for(i, n, self.levels_for(i));
        let higher = match map.props[n] {
            0 => map.dug[n] < MOST_EARTH && !self.is_field(n) && self.leaves_way(n, 1),
            PILLARS => true,
            _ => false,
        };
        open && higher
    }

    /// A load of earth on tile n. On a floor over water it is a bed for plants.
    pub(super) fn lay_earth(&mut self, i: usize, n: usize) {
        if self.map.floored(n) {
            self.map.props[n] = BED;
            (self.tiles.moist[n], self.tiles.rich[n]) = (BED_MOIST, 0.5);
            self.turns += 1;
            self.mark(n);
        } else {
            self.heap_up(n, 1);
        }
        self.agents.earth[i] = false;
        self.note(Kind::Heaped, self.agents.uid[i], -1, n);
    }

    /// Adds loads of earth to tile t, or takes some away with a number below 0.
    pub fn heap_up(&mut self, t: usize, loads: i8) {
        let rises = self.rises(t, loads);
        let dug = &mut self.map.dug[t];
        if *dug == 0 {
            self.map.shaped.push(t as u32);
        }
        *dug += loads;
        if *dug == 0 {
            self.map.shaped.retain(|&n| n as usize != t);
        }
        if self.tiles.plant_at[t] >= 0 {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        self.tiles.grass[t] = 0.0;
        self.set_trees(t, 0.0);
        if rises != 0 {
            self.map.level[t] = (self.map.level[t] as i32 + rises).max(1) as i8;
            self.map.warmth[t] -= LAPSE * rises as f64;
        }
        self.ground_moved(t);
        if rises != 0 {
            self.moved_above(&[t]);
        }
        self.turns += 1;
        self.stir(t);
    }

    /// Can i set its load into the ground of tile n as a pillar? In water only as far out as one reaches
    /// from firm ground.
    pub fn can_prop(&self, i: usize, n: usize) -> bool {
        let (a, map) = (&self.agents, &self.map);
        if !self.set.has(EARTHWORKS) || a.load[i] < 1.0 || map.props[n] >= PILLARS {
            return false;
        }
        let holds = matches!(self.ware_of(i), Some(Ware::Wood | Ware::Stone));
        holds
            && self.takes_pillars(n)
            && self.tiles.work[n] < 0
            && self.tiles.fire[n] <= 0
            && self.firm(n) < PATCHES
    }

    /// Sets the load in on the tile that i has chosen. Returns the energy it took.
    pub fn prop_near(&mut self, i: usize) -> f64 {
        let Ok(n) = usize::try_from(self.agents.aims[i]) else { return 0.0 };
        if !self.at_hand(self.ground(i), n) || !self.can_prop(i, n) {
            return 0.0;
        }
        self.agents.worked[i] = true;
        self.agents.laid[i] += LAYING[self.agents.rock[i] as usize];
        if self.agents.laid[i] >= 1.0 {
            (self.agents.laid[i], self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0, 0.0);
            self.set_pillar(n);
            self.note(Kind::Propped, self.agents.uid[i], -1, n);
        }
        WORK_COST
    }

    pub fn set_pillar(&mut self, n: usize) {
        self.map.props[n] += 1;
        if self.map.floored(n) {
            if self.tiles.plant_at[n] >= 0 {
                self.uproot(self.tiles.plant_at[n] as usize);
            }
            self.ground_moved(n);
        }
        self.turns += 1;
        self.mark(n);
    }

    /// Changes tile t from outside, as one who watches the island may: 0 a wall of two loads more, 1 and 2 two
    /// loads of earth away or on top, 3 a floor on pillars, 4 all of that cleared away, and 5 the best home that
    /// the ground carries, open to whoever comes first. The rules for people
    /// hold here as well, but for the hands it takes, and water finds its way at once. Returns whether
    /// anything changed.
    pub fn shape_by_hand(&mut self, what: usize, t: usize) -> bool {
        let (kind, work) = (self.map.kind[t], self.work_on(t));
        let taken = self.tiles.home[t] >= 0 || self.tiles.fire[t] > 0 || self.site_on(t).is_some() && what != 4;
        let (loads, dug) = (EARTH_LEVEL, self.map.dug[t]);
        let earth = !taken && !self.is_field(t) && work.is_none() && self.map.props[t] == 0 && kind != SEA;
        match what {
            0 if !taken && kind != SEA && !self.map.floored(t) => {
                let high = work.map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
                if high + 2.0 > MOST_LOADS || work.is_some_and(|k| self.works.gate[k]) || self.shuts_in(t, 2.0 * LOAD_RISE) {
                    return false;
                }
                self.set_trees(t, 0.0);
                self.pile_up(t, 0.0, 2.0, false, None);
            }
            1 if earth
                && !matches!(kind, FRESH | ROCK | SNOW)
                && self.map.mines[t] == NONE
                && dug - loads >= -MOST_EARTH
                && self.map.level[t] > 1
                && !self.shuts_in(t, -(loads as f64) * EARTH_RISE) =>
            {
                self.heap_up(t, -loads)
            }
            2 if earth && dug + loads <= MOST_EARTH && self.leaves_way(t, loads as i32) => {
                self.heap_up(t, loads)
            }
            3 if !taken && work.is_none() && self.takes_pillars(t) => {
                while !self.map.floored(t) {
                    self.set_pillar(t);
                }
            }
            6 => return self.dedicate_by_hand(t),
            5 if !taken && work.is_none() && self.carries_home(t) >= WINDBREAK => {
                // The best home that fits on this tile and those around it.
                let best = (A_WINDBREAK..=A_HOUSE).rev().find_map(|what| {
                    self.best_plot(what, t, 0, None).map(|plot| (what, plot))
                });
                let Some((what, plot)) = best else { return false };
                return self.put_up(what, plot).is_ok();
            }
            4 if self.home_on(t).is_some_and(|h| self.homes.owner[h] < 0) => {
                let h = self.home_on(t).unwrap();
                self.homes.strength[h] = 0.0;
                self.uncover(h);
            }
            4 if self.take_down(t) => {}
            4 if !taken && (work.is_some() || self.map.props[t] > 0 || dug != 0) => {
                if let Some(k) = work {
                    let (wood, stone) = (self.works.wood[k], self.works.stone[k]);
                    self.pile_up(t, -wood, -stone, false, None);
                }
                if self.map.props[t] > 0 {
                    if self.tiles.plant_at[t] >= 0 {
                        self.uproot(self.tiles.plant_at[t] as usize);
                    }
                    self.map.props[t] = 0;
                    self.ground_moved(t);
                    self.turns += 1;
                }
                if dug != 0 {
                    self.heap_up(t, -dug);
                }
            }
            _ => return false,
        }
        if self.stirred {
            self.turn_rivers();
        }
        true
    }

    /// Is tile n open for pillars: without a floor, and in the sea only where firm ground is beside it?
    fn takes_pillars(&self, n: usize) -> bool {
        let map = &self.map;
        let mut near = map.kind[n] != SEA;
        map.grid.sides(n, |s| near |= map.kind[s] > FRESH || map.floored(s));
        near && !map.floored(n)
    }

    /// Rain and feet level what was dug and heaped up, unless something stands on it.
    pub(super) fn settle_earth(&mut self) {
        let odds = self.every(SOIL_EVERY) as f64 / EARTH_LASTS;
        for k in (0..self.map.shaped.len()).rev() {
            let t = self.map.shaped[k] as usize;
            let held = self.tiles.home[t] >= 0 || self.tiles.work[t] >= 0 || self.tiles.site[t] >= 0 || self.map.props[t] > 0 || self.is_field(t);
            let slower = if self.tiles.wet[t] { SCOURED } else { 1.0 };
            if !held && self.rng.unit() < odds / slower {
                let back = -self.map.dug[t].signum();
                if self.leaves_way(t, back as i32) {
                    self.heap_up(t, back);
                }
            }
        }
    }

    /// Ways and views around tile t, which is higher or lower now, or carries a floor.
    pub(super) fn ground_moved(&mut self, t: usize) {
        self.see_past(t, true);
        self.move_ways(t);
        self.mark(t);
        self.check_ladders(t);
        if !self.yards.is_empty() {
            self.find_yards(t);
        }
    }

    /// What i can tell of the ground on tile t from tile `here`.
    pub(crate) fn see_ground(
        &self,
        i: usize,
        here: usize,
        t: usize,
        near: f32,
        place: &mut [f32; PLACE],
    ) {
        self.see_land(i, t, near, place);
        if !self.set.has(EARTHWORKS) {
            return;
        }
        let map = &self.map;
        let height = |t: usize| map.height(t) as f32;
        place[P_HEIGHT] = near * (0.5 * (height(t) - height(here))).clamp(-1.0, 1.0);
        place[P_FIRM] = near * self.firm(t) as f32 / PATCHES as f32;
        place[P_PROPS] = near * map.props[t] as f32 / PILLARS as f32;
        let runs = map.flowx[t] != 0.0 || map.flowy[t] != 0.0;
        place[P_RUNS] = near * (runs && self.tiles.wet[t]) as u8 as f32;
        place[P_DAMP] = near * self.tiles.moist[t] as f32;
        let mut joins = 0.0;
        map.grid.sides(t, |n| {
            let own = self.agents.home[i] == n as i32;
            let works =
                self.work_on(n).is_some_and(|k| self.works.family[k] == self.agents.line[i]);
            joins += (own || works) as u8 as f32;
        });
        place[P_JOINS] = near * joins / 4.0;
    }
}
