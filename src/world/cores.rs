//! The core buildings of a village: a granary that keeps food through the winter, a charcoal pit and a smithy that
//! make iron of ore, and a watchtower from which somebody sees danger come and calls out. They stand in the table of
//! homes, with `what` saying which one it is, and belong to everybody in the village. What they cost and do is in one
//! table, constants/cores.rs. People raise, run, mend and rob them, or don't: nothing here chooses that.
//!
//! What comes of danger, horns and drums is in world/alarms.rs.

use super::goods::Spot;
use super::mines::Ware;
use super::owners::Whose;
use super::squares::{Plot, Why};
use super::Kind;
use crate::agent::senses::Senses;
use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;

/// Food that the village keeps back for the winter for each of its people once it has a granary.
const KEEP_IN_GRANARY: f64 = 4.0;
/// Grown people of a village from which on it wants a granary for its harvest, and which of the core buildings that is.
const GRANARY_FROM: i32 = 8;
const A_GRANARY_ROW: usize = 0;
/// Sparks out of a smithy, next to a fire in the open.
const FROM_THE_FORGE: f64 = 0.25;
/// Loads that nobody misses.
const A_SPLINTER: f64 = 0.05;
/// Grown people in a village for each who is asked at a time to bring a load to a building.
const GROWN_A_BUILDER: f64 = 6.0;
/// What it counts against a place for a pit that no way leads there from any trees.
const FAR_FROM_WOOD: f64 = 20.0;
/// Tiles around the store in which the planner looks for a place to build.
const BUILDS_WITHIN: i32 = 11;

/// The table in force from the start, for trials with other numbers in FACTS="fact:number fact:number".
pub fn usual_facts() -> [f64; N_FACTS] {
    let mut all = std::array::from_fn(|k| FACTS[k].value);
    for (k, v) in std::env::var("FACTS").iter().flat_map(|v| v.split(' ')).filter_map(|v| v.split_once(':')) {
        if let (Ok(k), Ok(v)) = (k.parse::<usize>(), v.parse::<f64>()) {
            all[k] = v;
        }
    }
    all
}

impl World {
    /// The table can be changed on a running island.
    pub fn set_fact(&mut self, k: usize, v: f64) -> bool {
        let good = k < N_FACTS && v.is_finite();
        if good {
            self.facts[k] = v.clamp(FACTS[k].range[0], FACTS[k].range[1]);
        }
        good
    }

    /// How much of a good lies ready in a pit or a smithy: wood to char, charcoal, blades or points.
    pub fn kept_in(&self, h: usize, good: Good) -> f64 {
        self.amount(good, Spot::Home(self.homes.tile[h] as usize))
    }

    /// Puts so much more in, or takes it out below 0, as far as there is room and as it is there. Returns how much.
    pub fn store_in(&mut self, h: usize, good: Good, some: f64) -> f64 {
        let spot = Spot::Home(self.homes.tile[h] as usize);
        if some < 0.0 {
            return -self.take_goods(good, spot, -some);
        }
        let most = match good {
            Good::Wood => self.facts[PIT_TAKES],
            Good::Coal => COAL_ROOM,
            Good::Blade => RACK,
            _ => POINTS_ROOM,
        };
        self.put_goods(good, spot, some.min(most - self.kept_in(h, good)), Whose::Nobody)
    }

    /// How much of a good a core building has a use for at a time, two pieces of work ahead: see `World::wants`.
    pub(super) fn core_uses(&self, good: Good, h: usize) -> f64 {
        match (self.homes.what[h] as usize, good) {
            _ if !self.homes.sound[h] => 0.0,
            (A_PIT, Good::Wood) => self.facts[PIT_TAKES],
            (A_SMITHY, Good::Ore) => 2.0,
            (A_SMITHY, Good::Coal) => 2.0 * self.facts[FORGE_TAKES],
            (A_CENTER, Good::Barrel) => self.barrels_asked(h),
            _ => 0.0,
        }
    }

    /// Which of CORES home h is, if it is one.
    #[inline]
    pub fn core_kind(&self, h: usize) -> Option<usize> {
        match self.homes.what[h] {
            0 => None,
            what => core_number(what as usize),
        }
    }

    /// The core building on tile t.
    pub fn core_on(&self, t: usize) -> Option<usize> {
        self.home_on(t).filter(|&h| self.homes.what[h] > 0)
    }

    /// Is home h a sound building of this kind, one of CORES?
    pub fn is_sound(&self, h: usize, k: usize) -> bool {
        self.homes.what[h] as usize == CORES[k] && self.homes.sound[h]
    }

    /// The row of the building of this kind that village v has, finished or not.
    pub fn core_of(&self, v: usize, k: usize) -> Option<usize> {
        let h = usize::try_from(self.villages.core[v][k]).ok()?;
        let there = self.homes.what[h] as usize == CORES[k] && self.homes.village[h] == v as i32 && self.homes.strength[h] > 0.0;
        there.then_some(h)
    }

    /// Loads of wood and of stone that this building takes.
    pub fn loads_of(&self, k: usize) -> [f64; 2] {
        TAKES[k].map(|line| line.map_or(0.0, |line| self.facts[line]))
    }

    /// Loads that home h, one of the core buildings, lacks of wood and of stone.
    pub fn lacks_loads(&self, h: usize) -> [f64; 2] {
        let Some(k) = self.core_kind(h) else { return [0.0; 2] };
        let [wood, stone] = if k == THE_CENTER { self.center_takes(h, true) } else { self.loads_of(k) };
        [wood - self.homes.timber[h], stone - self.homes.rock[h]].map(|lacks| if lacks < A_SPLINTER { 0.0 } else { lacks })
    }

    /// How much of it stands, from 0 to 1.
    pub fn share_up(&self, h: usize) -> f64 {
        let Some(k) = self.core_kind(h) else { return self.homes.strength[h] / HOUSE };
        if k == THE_CENTER {
            return self.share_of_center(h);
        }
        let all = self.loads_of(k);
        let [wood, stone] = self.lacks_loads(h);
        1.0 - (wood + stone) / (all[0] + all[1])
    }

    /// Would work on it be of use? What has been finished is worth mending once it has got worse by a good part.
    pub fn lacks_work(&self, h: usize) -> bool {
        if self.homes.what[h] as usize == A_CENTER {
            return self.center_lacks_work(h);
        }
        self.share_up(h) < if self.homes.sound[h] { WANTS_MENDING } else { 1.0 - 1e-6 }
    }

    /// What ground on tile t is weighed for: each tile for one of the buildings, so that not all have to be tried
    /// everywhere. Where one stands it is that.
    pub fn raises_at(&self, t: usize) -> usize {
        let (x, y) = self.map.grid.place(t);
        let ground = if self.is_center_ground(t) { THE_CENTER } else { ((x + 2 * y) % 4) as usize };
        self.core_on(t).and_then(|h| self.core_kind(h)).unwrap_or(ground)
    }

    /// Could village v begin one of this kind around tile t?
    pub fn may_begin_core(&self, v: usize, k: usize, t: usize) -> bool {
        if k == THE_CENTER {
            return self.core_of(v, k).is_none() && self.center_ground(v) == Some(t);
        }
        self.core_of(v, k).is_none() && way_of(k).is_none_or(|way| self.has_way(v, way)) && !self.takes_no_more(OF_CORES + k, t) && self.core_plot(k, t).is_some()
    }

    fn core_plot(&self, k: usize, t: usize) -> Option<Plot> {
        if self.why_not(CORES[k], t, None) != Why::Free {
            return None;
        }
        self.best_around(CORES[k], t)
    }

    /// Can i build here for its village: go on with what stands there, or begin what it has set out to raise?
    /// None if this has nothing to do with core buildings.
    pub(super) fn can_raise(&self, i: usize, t: usize) -> Option<bool> {
        if !self.has_cores {
            return None;
        }
        if let Some(h) = self.core_on(t) {
            return Some(self.belongs(i, h) && self.brings_for(i, h) > 0.0);
        }
        if self.agents.goal[i] != RAISE || self.agents.goal_at[i] != t as i32 {
            return None;
        }
        let k = self.raises_at(t);
        let v = self.village_of(i).or(self.works_for(i));
        Some(self.has_wood(i, 1e-3) && v.is_some_and(|v| self.may_begin_core(v, k, t)))
    }

    /// How much of the load of i home h takes.
    pub fn brings_for(&self, i: usize, h: usize) -> f64 {
        let [wood, stone] = self.lacks_loads(h);
        let room = match self.ware_of(i) {
            Some(Ware::Wood) => wood,
            Some(Ware::Stone) => stone,
            _ => 0.0,
        };
        room.min(self.agents.load[i])
    }

    /// Sets some of the load of i into a core building, or begins one. Returns the energy it took.
    pub(super) fn raise_core(&mut self, i: usize, t: usize) -> f64 {
        let h = match self.core_on(t) {
            Some(h) => h,
            None => {
                let k = self.raises_at(t);
                let Some(v) = self.village_of(i).or(self.works_for(i)) else { return 0.0 };
                let h = if k == THE_CENTER {
                    self.found_center(v)
                } else {
                    self.core_plot(k, t).map(|plot| self.found_core(k, plot))
                };
                let Some(h) = h else { return 0.0 };
                (self.homes.village[h], self.homes.owner[h]) = (v as i32, self.agents.uid[i]);
                self.villages.core[v][k] = h as i32;
                h
            }
        };
        let k = self.core_kind(h).unwrap();
        let rock = self.agents.rock[i];
        let trade = if rock { STONEWORK } else { WOODWORK };
        let pace = (1.0 + self.edge(i)) * self.pace_at(i, trade);
        self.practise(i, trade);
        let some = (pace / if k == 1 { PIT_DUG } else { SET_IN }).min(self.brings_for(i, h));
        if rock {
            self.homes.rock[h] += some;
        } else {
            self.homes.timber[h] += some;
        }
        self.agents.load[i] -= some;
        if self.agents.load[i] < 1e-6 {
            (self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0);
            self.homes.done[h] = self.tick;
        }
        self.agents.worked[i] = true;
        if k == THE_CENTER {
            self.look_over_center(h, self.agents.uid[i]);
        } else if self.share_up(h) >= 1.0 - 1e-6 && !self.homes.sound[h] {
            self.finish_core(h, self.agents.uid[i]);
        }
        self.weigh_core(h);
        WORK_COST
    }

    /// Stakes out a building on these squares. There is nothing of it yet, and it is nobody's.
    pub(super) fn found_core(&mut self, k: usize, plot: Plot) -> usize {
        let (hx, hy) = plot.heart();
        let t = self.map.grid.tile(hx, hy).unwrap();
        self.set_trees(t, 0.0);
        let empty = (0..self.homes.len()).find(|&h| self.homes.strength[h] <= 0.0);
        let h = empty.unwrap_or_else(|| self.homes.push());
        self.homes.clear(h);
        (self.homes.tile[h], self.homes.since[h]) = (t as u32, self.tick);
        self.homes.what[h] = CORES[k] as u8;
        self.cover(h, plot);
        self.weigh_core(h);
        h
    }

    /// All of it stands: from now on it does what it is for.
    pub(super) fn finish_core(&mut self, h: usize, by: i32) {
        self.homes.sound[h] = true;
        self.weigh_core(h);
        self.homes.door[h] = self.sound_door(h);
        self.homes.seen[h] = self.tick;
        self.note(Kind::CoreBuilt, by, -1, self.homes.tile[h] as usize);
        if self.is_sound(h, 0) {
            if let Ok(v) = usize::try_from(self.homes.village[h]) {
                self.move_store(v, h);
            }
        }
    }

    /// The granary is the store of its village from now on. What lay in the old one is carried over at once, so that
    /// everybody gets what the village owes them, and the old hut stands open to whoever comes to live there.
    fn move_store(&mut self, v: usize, h: usize) {
        let (old, new) = (self.storehouse(v), self.homes.tile[h] as usize);
        let Some(old) = old.filter(|&old| old != h) else { return };
        let from = self.homes.tile[old] as usize;
        self.villages.tile[v] = new as u32;
        self.villages.keep[v] = KEEP_IN_GRANARY;
        (self.homes.village[old], self.homes.owner[old]) = (-1, -1);
        if self.tiles.pile_look[from] >= 0 {
            let food = self.pile_on(from);
            self.shrink_pile(from, food.amount);
            let whose = self.whose_store(v);
            self.lay_for(new, food, whose);
        }
        self.mark(from);
    }

    /// Its strength in the measure of homes, by how much of it stands. While there is anything of it, that is above 0.
    pub(super) fn weigh_core(&mut self, h: usize) {
        if self.homes.what[h] as usize == A_CENTER {
            self.drop_parts(h);
        }
        let stands = self.share_up(h);
        self.homes.strength[h] = (HOUSE * stands).max(1e-6);
        if self.homes.sound[h] && stands < FALLS_IN {
            self.homes.sound[h] = false;
            (self.homes.door[h], self.homes.smolders[h]) = (0.0, 0);
            self.store_in(h, Good::Wood, f64::NEG_INFINITY);
            self.hall_falls(h);
            self.note(Kind::Ruined, -1, self.homes.owner[h], self.homes.tile[h] as usize);
        }
        self.mark(self.homes.tile[h] as usize);
    }

    /// Does anybody inside have a roof over their head? A pit has none, and neither has what isn't finished.
    #[inline]
    pub fn is_roofed(&self, h: usize) -> bool {
        self.homes.what[h] == 0 || self.homes.sound[h] && self.homes.what[h] as usize != A_PIT
    }

    /// A tick of weather, as a share of what a day of it takes.
    pub(super) fn age_core(&mut self, h: usize, weather: f64) {
        let worn = weather * (1.0 - FALLS_IN) / (self.facts[CORES_LAST] * DAY as f64);
        // A finished one loses the same each day, until it falls in. Of one that is only begun each load weathers by itself.
        let of = if self.homes.sound[h] { self.share_up(h).max(worn) } else { 1.0 };
        let left = (1.0 - worn / of).max(0.0);
        self.homes.timber[h] *= left;
        let stands = if self.homes.what[h] as usize == A_CENTER { self.facts[STONE_LASTS] } else { 1.0 };
        self.homes.rock[h] *= 1.0 - (1.0 - left) / stands;
        let t = self.homes.tile[h] as usize;
        if self.stands_in_water(h) {
            self.homes.timber[h] *= 1.0 - 1.0 / WASHED_AWAY;
        }
        self.weigh_core(h);
        self.wear_door(h);
        let stays = if self.homes.what[h] as usize == A_CENTER { STAKES_LAST * DAY } else { DAY / 4 };
        if self.share_up(h) < 0.02 && self.tick - self.homes.since[h] > stays {
            self.note(Kind::Ruined, -1, self.homes.owner[h], t);
            self.homes.strength[h] = 0.0;
            self.uncover(h);
            self.homes.clear(h);
            self.mark(t);
        }
    }

    /// Fire takes so much of the strength of home h: of the wood, since stone doesn't burn.
    pub(super) fn char_core(&mut self, h: usize, burns: f64) {
        // A pit is covered with earth.
        let Some(k) = self.core_kind(h).filter(|&k| k != 1) else { return };
        let all = self.stands_of(h, k);
        self.homes.timber[h] = (self.homes.timber[h] - burns / HOUSE * (all[0] + all[1])).max(0.0);
        self.weigh_core(h);
    }

    /// The part of a core building that is wood, and burns.
    pub(super) fn core_burns(&self, h: usize) -> f64 {
        let Some(k) = self.core_kind(h) else { return 0.0 };
        // A pit is covered with earth.
        if k == 1 { 0.0 } else { (self.homes.timber[h] / self.stands_of(h, k)[0]).min(1.0) * (1.0 - self.keeps_off_fire(h)) }
    }

    /// Loads that what stands of it took, all in all.
    fn stands_of(&self, h: usize, k: usize) -> [f64; 2] {
        if k == THE_CENTER { self.center_takes(h, false) } else { self.loads_of(k) }
    }

    pub(super) fn keeps_off_fire(&self, h: usize) -> f64 {
        let Some(k) = self.core_kind(h) else { return STONE_KEEPS_FIRE * self.homes.rock[h] / HOUSE_LOADS };
        let all = self.stands_of(h, k);
        STONE_KEEPS_FIRE * (self.homes.rock[h] / (all[0] + all[1])).min(1.0)
    }

    /// What goes on in these buildings by itself, once a tick: charcoal burns, mice breed, drums crack. And once in a
    /// while whose they are.
    pub(crate) fn run_cores(&mut self) {
        if !self.has_cores {
            return;
        }
        if self.tick % self.every(VILLAGE_EVERY) == 0 {
            self.sort_cores();
            self.look_over_centers();
            self.look_over_rings();
        }
        let cracks = 1.0 / (self.facts[DRUM_LASTS] * DAY as f64);
        for h in 0..self.homes.len() {
            if self.homes.drum[h] > 0.0 {
                let falls = self.homes.strength[h] < WINDBREAK || !self.is_roofed(h);
                self.homes.drum[h] = if falls { 0.0 } else { (self.homes.drum[h] - cracks).max(0.0) };
            }
            if self.homes.what[h] == 0 || self.homes.strength[h] <= 0.0 {
                continue;
            }
            let t = self.homes.tile[h] as usize;
            match self.homes.what[h] as usize {
                A_GRANARY => self.breed_mice(h, t),
                A_PIT if self.homes.smolders[h] > 0 => {
                    self.homes.smolders[h] -= 1;
                    self.pass_on(t, SPARKS);
                    if self.homes.smolders[h] <= 0 {
                        let some = self.facts[PIT_GIVES] * self.kept_in(h, Good::Wood) / self.facts[PIT_TAKES];
                        self.store_in(h, Good::Coal, some);
                        self.store_in(h, Good::Wood, f64::NEG_INFINITY);
                        self.note(Kind::Charred, -1, self.homes.owner[h], t);
                    }
                }
                A_SMITHY if self.tiles.fire[t] > 0 => self.pass_on(t, FROM_THE_FORGE * SPARKS),
                _ => {}
            }
        }
    }

    fn breed_mice(&mut self, h: usize, t: usize) {
        let mut inside = false;
        self.each_inside(h, |j| inside |= self.agents.age[j] >= WORKS_FROM);
        let food = self.tiles.pile[t];
        if inside {
            self.homes.seen[h] = self.tick;
            self.homes.mice[h] = (self.homes.mice[h] - MICE_FLEE).max(0.0);
        } else if self.tick - self.homes.seen[h] > MICE_WAIT && food > 1.0 {
            let more = 1.0 / (self.facts[MICE_COME] * DAY as f64);
            self.homes.mice[h] = (self.homes.mice[h] + more).min(1.0);
        }
        let eaten = food * self.homes.mice[h] * self.facts[MICE_EAT] / DAY as f64;
        if eaten > 0.0 && self.tiles.pile_look[t] >= 0 {
            self.ledger[13] += eaten.min(food) * self.tiles.pile_dry[t];
            self.shrink_pile(t, eaten);
        }
    }

    /// Notes what each village has. One that nobody owns becomes the property of the village that lives around it.
    fn sort_cores(&mut self) {
        self.villages.core.fill([-1; 5]);
        for h in 0..self.homes.len() {
            let Some(k) = self.core_kind(h).filter(|_| self.homes.strength[h] > 0.0) else { continue };
            if self.homes.village[h] < 0 {
                let (x, y) = self.map.grid.centre(self.homes.tile[h] as usize);
                let far = |v: usize| {
                    let (vx, vy) = self.map.grid.centre(self.villages.tile[v] as usize);
                    (vx - x).hypot(vy - y)
                };
                let near = (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0 && self.core_of(v, k).is_none());
                let near = near.map(|v| (far(v), v)).filter(|n| n.0 <= ADOPTS);
                let Some((_, v)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                (self.homes.village[h], self.homes.owner[h]) = (v as i32, self.villages.by[v]);
                self.villages.core[v][k] = h as i32;
                if self.is_sound(h, 0) {
                    self.move_store(v, h);
                }
                continue;
            }
            self.villages.core[self.homes.village[h] as usize][k] = h as i32;
        }
    }

    /// The food that keeps on tile t before it lies about, and the share of the rest that rots there in a tick.
    pub(crate) fn room_for_food(&self, t: usize) -> f64 {
        // Dry grain lies closer together than leaves and meat.
        let packs = if self.keeps_grain { 1.0 + (self.packs - 1.0) * self.tiles.pile_dry[t] } else { 1.0 };
        packs * match self.home_on(t) {
            Some(h) if self.is_sound(h, 0) => self.facts[GRANARY_ROOM] + self.storeroom_of(h),
            Some(h) => self.storeroom_of(h) + self.facts[HUT_ROOM] * if self.homes.strength[h] > SOUND_HUT + SLIGHT { 2.0 } else { 1.0 } + BARREL * self.homes.barrels[h].floor(),
            None => self.facts[HUT_ROOM],
        }
    }

    /// How much more fits in at the home or store on tile t: less than 0 when food lies about there and spoils.
    pub(crate) fn room_left(&self, t: usize) -> f64 {
        if self.has_cores { self.room_for_food(t) - self.tiles.pile[t] } else { f64::MAX }
    }

    /// What rots on tile t in a tick beside the usual, since it doesn't fit in.
    pub(super) fn spills(&self, t: usize) -> f64 {
        if !self.has_cores || self.tiles.pile[t] <= self.facts[HUT_ROOM] {
            return 0.0;
        }
        (self.tiles.pile[t] - self.room_for_food(t)).max(0.0) * self.facts[SPILT_ROTS] / DAY as f64
    }

    /// Is the store on tile t a sound granary?
    pub fn is_granary(&self, t: usize) -> bool {
        self.home_on(t).is_some_and(|h| self.is_sound(h, 0))
    }

    /// Could i put its load into the pit or the smithy that it stands in?
    pub fn may_charge(&self, i: usize, t: usize) -> bool {
        let Some(h) = self.core_on(t).filter(|&h| self.homes.sound[h] && self.belongs(i, h)) else { return false };
        match (self.homes.what[h] as usize, self.ware_of(i)) {
            (A_PIT, Some(Ware::Wood)) => self.homes.smolders[h] <= 0 && self.kept_in(h, Good::Wood) < self.facts[PIT_TAKES] - 1e-6,
            (A_PIT | A_SMITHY, Some(Ware::Coal)) => self.kept_in(h, Good::Coal) < COAL_ROOM - 0.1,
            _ => false,
        }
    }

    pub fn charge(&mut self, i: usize, t: usize) {
        let Some(h) = self.core_on(t).filter(|_| self.may_charge(i, t)) else { return };
        let good = if self.agents.coal[i] { Good::Coal } else { Good::Wood };
        let some = self.store_in(h, good, self.agents.load[i]);
        self.agents.load[i] -= some;
        if self.agents.load[i] < 1e-6 {
            (self.agents.load[i], self.agents.coal[i]) = (0.0, false);
        }
        self.agents.worked[i] = true;
    }

    /// Is there wood in the pit on tile t that i could light? Half a charge is not worth it.
    pub fn may_light_pit(&self, i: usize, t: usize) -> bool {
        self.core_on(t).is_some_and(|h| {
            let full = self.kept_in(h, Good::Wood) >= 0.95 * self.facts[PIT_TAKES];
            self.is_sound(h, 1) && self.belongs(i, h) && self.homes.smolders[h] <= 0 && full
        })
    }

    pub fn light_pit(&mut self, i: usize, t: usize) -> f64 {
        if let Some(h) = self.core_on(t) {
            if self.rng.unit() < CATCH {
                self.homes.smolders[h] = self.facts[PIT_BURNS] as i32;
            }
            self.agents.worked[i] = true;
        }
        WORK_COST
    }

    /// The smithy on tile t if there is charcoal in it to smelt a load of ore.
    pub fn hot_smithy(&self, i: usize, t: usize) -> Option<usize> {
        let h = self.core_on(t).filter(|&h| self.is_sound(h, 2) && self.belongs(i, h))?;
        let left = 1.0 - self.agents.cut[i].min(1.0);
        (self.kept_in(h, Good::Coal) >= left * self.facts[FORGE_TAKES] - 1e-6).then_some(h)
    }

    /// Smelts ore in a smithy, and makes blades of it, or points when everybody has one. The smith takes the first
    /// blade if it needs one, and the rest is put on the rack for the village.
    pub(super) fn smelt_hot(&mut self, i: usize, h: usize) -> f64 {
        let t = self.homes.tile[h] as usize;
        let some = (self.pace_at(i, IRONWORK) / SMELTING + 1e-9).min(1.0 - self.agents.cut[i]);
        self.practise(i, IRONWORK);
        self.store_in(h, Good::Coal, -some * self.facts[FORGE_TAKES]);
        if self.tiles.fire[t] <= 0 {
            self.fires.push(t as u32);
        }
        self.tiles.fire[t] = self.tiles.fire[t].max(12);
        let good = POOR_IRON + (1.0 - POOR_IRON) * self.knack(i, IRONWORK);
        let a = &mut self.agents;
        a.cut[i] += some;
        a.worked[i] = true;
        if a.cut[i] < 1.0 - 1e-9 {
            return WORK_COST;
        }
        let lode = a.lode[i];
        (a.load[i], a.cut[i], a.ore[i], a.rock[i], a.lode[i]) = (0.0, 0.0, false, false, 0);
        if lode > 0 {
            // Metal from deep down is enough for many, and over charcoal iron turns to steel.
            let best = if lode == COPPER { COPPER_EDGE } else { RICH_EDGE + STEEL };
            if a.iron[i] < best || a.tool[i] < 0.5 {
                (a.tool[i], a.iron[i]) = (1.0, a.iron[i].max(best));
            }
            a.forged_at[i] = self.tick;
            self.share_blades(i, best);
            self.note(Kind::Forged, self.agents.uid[i], -1, t);
            return WORK_COST;
        }
        let mut blades = self.facts[FORGE_BLADES] * good;
        if a.iron[i] * a.tool[i] < 0.9 && blades >= 1.0 {
            (a.tool[i], a.iron[i]) = (1.0, 1.0);
            blades -= 1.0;
        }
        a.forged_at[i] = self.tick;
        let v = self.homes.village[h];
        let without = |j: &usize| {
            let a = &self.agents;
            a.energy[*j] > 0.0 && a.village[*j] == v && a.age[*j] >= ADULT && a.iron[*j] * a.tool[*j] < 0.5
        };
        let without = (0..self.agents.len()).filter(without).count() as f64;
        let room = without.min(RACK) - self.kept_in(h, Good::Blade);
        if blades <= room.max(0.0) + 1.0 {
            self.store_in(h, Good::Blade, blades);
        } else {
            let points = blades / self.facts[FORGE_BLADES] * self.facts[FORGE_POINTS];
            self.store_in(h, Good::Point, points);
        }
        self.note(Kind::Forged, self.agents.uid[i], -1, t);
        WORK_COST
    }

    pub fn is_smithy(&self, t: usize) -> bool {
        self.core_on(t).is_some_and(|h| self.homes.what[h] as usize == A_SMITHY)
    }

    /// Charcoal in the pit on tile t that i may take.
    pub fn coal_in(&self, i: usize, t: usize) -> f64 {
        let pit = self.core_on(t).filter(|&h| self.homes.what[h] as usize == A_PIT && self.belongs(i, h));
        pit.map_or(0.0, |h| self.kept_in(h, Good::Coal))
    }

    /// The pit of its village, if there is charcoal in it.
    pub(crate) fn pit_with_coal(&self, i: usize) -> Option<usize> {
        let h = self.village_of(i).and_then(|v| self.core_of(v, 1))?;
        (self.kept_in(h, Good::Coal) >= 0.25).then_some(self.homes.tile[h] as usize)
    }

    /// Shoulders a load of charcoal in one go. It lies there for the taking.
    pub(super) fn shovel_coal(&mut self, i: usize, t: usize) -> f64 {
        let some = self.coal_in(i, t).min(1.0 - self.agents.load[i]);
        if let Some(h) = self.core_on(t).filter(|_| some > 0.0) {
            self.store_in(h, Good::Coal, -some);
            let a = &mut self.agents;
            a.load[i] += some;
            (a.rock[i], a.ore[i], a.earth[i], a.coal[i], a.cut[i], a.worked[i]) = (false, false, false, true, 0.0, true);
        }
        WORK_COST
    }

    /// Is there iron or a horn here to take, or a barrel of others to go through for one?
    pub(crate) fn finds_goods(&self, i: usize, t: usize) -> bool {
        self.has_cores && (self.finds_iron(i, t).is_some() || self.finds_horn(i, t) && !self.is_hidden_from(i, t) || self.may_search(i, t))
    }

    /// Has i set out for things rather than for food?
    pub(crate) fn after_goods(&self, i: usize) -> bool {
        self.has_cores && matches!(self.agents.goal[i], PICK_UP | RAID | COLLECT)
    }

    /// Does i find something on the rack of the smithy here that it has a use for? A blade before points.
    pub fn finds_iron(&self, i: usize, t: usize) -> Option<bool> {
        let h = self.core_on(t).filter(|&h| self.homes.what[h] as usize == A_SMITHY)?;
        let a = &self.agents;
        if a.age[i] < WORKS_FROM {
            return None;
        }
        if self.kept_in(h, Good::Blade) >= 1.0 && a.iron[i] * a.tool[i] < 0.6 {
            return Some(true);
        }
        let room = QUIVER - a.points[i] - a.arrows[i];
        (a.bow[i] > 0.0 && self.kept_in(h, Good::Point) >= 1.0 && room >= 1.0 && (a.tips[i] < 0.9 || room >= FLETCHED)).then_some(false)
    }

    pub(crate) fn take_iron(&mut self, i: usize, t: usize) {
        let (Some(blade), Some(h)) = (self.finds_iron(i, t), self.core_on(t)) else { return };
        if blade {
            self.store_in(h, Good::Blade, -1.0);
            (self.agents.tool[i], self.agents.iron[i]) = (1.0, 1.0);
        } else {
            let some = self.kept_in(h, Good::Point).min(QUIVER - self.agents.points[i] - self.agents.arrows[i]);
            self.store_in(h, Good::Point, -some);
            self.add_points(i, some, true);
        }
        self.agents.worked[i] = true;
        if !self.belongs(i, h) {
            self.note(Kind::Stole, self.agents.uid[i], self.homes.owner[h], t);
            self.watch_goods(i, t, self.whose_home(h));
        }
    }

    /// What can be seen of a core building, or of a horn or a drum, on tile t.
    pub(crate) fn see_core(&self, i: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.has_cores {
            return;
        }
        let horn = self.arms_on(t).is_some_and(|k| self.arms.horn[k] > 0.0);
        if horn && !self.is_hidden_from(i, t) {
            place[P_HORN] = near;
        }
        let Some(h) = self.home_on(t) else { return };
        place[P_DRUM] = near * self.homes.drum[h].max(0.0) as f32;
        let Some(k) = self.core_kind(h) else { return };
        if k < ALONE {
            place[P_CORES + k] = near;
        }
        place[P_STANDS] = near * self.share_up(h) as f32;
        place[P_COAL] = near * (self.kept_in(h, Good::Coal) / 2.0).min(1.0) as f32;
        place[P_BLADES] = near * (self.kept_in(h, Good::Blade) + self.kept_in(h, Good::Point) / 24.0).min(1.0) as f32;
    }

    /// The core buildings of its village, wherever they are: people know the way.
    pub(crate) fn sense_cores(&self, i: usize, here: usize, out: &mut Senses) {
        let Some(v) = self.village_of(i).filter(|_| self.has_cores) else { return };
        for (k, &q) in CORE_AT.iter().enumerate() {
            let Some(h) = self.core_of(v, k) else { continue };
            let t = self.homes.tile[h] as usize;
            let near = self.offer(out, q, (i, here), t, t == here || self.clear_view(here, t));
            out.places[q][P_CORES + k] = near;
            out.places[q][P_STANDS] = near * self.share_up(h) as f32;
        }
    }

    /// Could i, who is of village v, raise something on tile t near by, and what tells it where that would lie: how near
    /// the store and the other core buildings are.
    pub(crate) fn weigh_core_ground(&self, i: usize, t: usize) -> bool {
        let Some(v) = self.village_of(i).filter(|_| self.has_cores && self.agents.age[i] >= ADULT) else { return false };
        let (x, y) = self.map.grid.centre(t);
        let (vx, vy) = self.map.grid.centre(self.villages.tile[v] as usize);
        (vx - x).hypot(vy - y) <= VILLAGE_REACH / 2.0 && self.may_begin_core(v, self.raises_at(t), t)
    }

    pub(crate) fn see_core_ground(&self, i: usize, t: usize, place: &mut [f32; PLACE]) {
        let Some(v) = self.village_of(i) else { return };
        let (x, y) = self.map.grid.centre(t);
        let near = |t: u32| {
            let (vx, vy) = self.map.grid.centre(t as usize);
            crate::agent::places::nearness((vx - x).hypot(vy - y))
        };
        if self.raises_at(t) < ALONE {
            place[P_CORES + self.raises_at(t)] = 1.0;
        }
        place[P_VILLAGES] = near(self.villages.tile[v]);
    }

    /// The planner looks for what the village could use of these buildings and offers work for it: to go on with one
    /// that is begun or falling in, to begin one that it lacks, or to run those that it has. True if it offered some.
    pub(super) fn see_to_cores(&mut self, i: usize, v: usize, board: &[usize], pay: f64) -> Option<usize> {
        self.see_to_cores_of(None, i, v, board, pay)
    }

    /// The same for one side only: to raise them, to run the smithy, or to keep watch.
    pub(super) fn see_to_cores_of(&mut self, side: Option<usize>, i: usize, v: usize, board: &[usize], pay: f64) -> Option<usize> {
        let of = |s: usize| side.is_none_or(|side| side == s);
        let called = || self.has_planners && (0..self.agents.len()).any(|j| self.agents.village[j] == v as i32 && self.agents.called_for[j] >= 0);
        if !self.has_cores || !self.can_spare_hands(v) && !called() {
            return None;
        }
        let on = |w: &World, goal: u8| board.iter().any(|&k| w.jobs.goal[k] == goal);
        let at = |w: &World, h: usize| w.homes.tile[h] as usize;
        let has = |w: &World, k: usize| w.core_of(v, k).filter(|&h| w.homes.sound[h]);
        // Work on the center goes on beside that on other buildings.
        let center = self.center_work(v).map(|n| n.0);
        let raised = |w: &World, here: bool| board.iter().any(|&k| w.jobs.goal[k] == RAISE && (Some(w.jobs.tile[k] as usize) == center) == here);
        if of(BUILDING_SIDE) && (center.is_some() && !raised(self, true) || !raised(self, false)) {
            let begun = || (0..ALONE).filter_map(|k| self.core_of(v, k)).find(|&h| self.lacks_work(h) && !(self.maintains && self.homes.sound[h]));
            let place = center.filter(|_| !raised(self, true)).or_else(|| match begun() {
                Some(h) => Some(at(self, h)),
                None => self.lacks_core(v).and_then(|k| self.core_ground(v, k)),
            });
            if let Some(t) = place {
                // Many hands: as many as there are loads to bring, up to one of so many grown people.
                let lacks = match self.core_on(t) {
                    Some(h) => self.lacks_loads(h).iter().sum::<f64>(),
                    None => self.loads_of(self.raises_at(t)).iter().sum::<f64>(),
                };
                let most = (self.villages.grown[v] as f64 / GROWN_A_BUILDER).ceil().max(1.0);
                return self.offer_work(i, RAISE, t, None, pay * usual_for(RAISE), false, lacks.ceil().clamp(1.0, most) as i32);
            }
        }
        if let (true, Some(pit), Some(smithy)) = (of(CRAFT_SIDE), has(self, 1), has(self, 2)) {
            let coal = self.kept_in(pit, Good::Coal) + self.kept_in(smithy, Good::Coal);
            if coal < 1.0 && self.homes.smolders[pit] <= 0 && !on(self, BURN_COAL) {
                return self.offer_work(i, BURN_COAL, at(self, pit), None, pay * usual_for(BURN_COAL), false, 1);
            }
            let t = at(self, smithy);
            if coal >= self.facts[FORGE_TAKES] && self.kept_in(smithy, Good::Blade) < 2.0 && self.map.vein[t] >= 0 && !on(self, SMITH) {
                return self.offer_work(i, SMITH, t, None, pay * usual_for(SMITH), false, 1);
            }
        }
        if !of(SAFETY_SIDE) {
            return None;
        }
        let tower = has(self, 3);
        // The drum hangs on the tower, or else in the hall where people meet.
        let tower = tower.or(self.hall_of(v).filter(|&h| self.is_watched_from(h)));
        let calls = tower.or(self.hall_of(v)).or(self.storehouse(v));
        if let Some(h) = calls.filter(|&h| self.wants_drum(h) && !on(self, MAKE_DRUM)) {
            return self.offer_work(i, MAKE_DRUM, at(self, h), None, pay * usual_for(MAKE_DRUM), false, 1);
        }
        let watched = |w: &World, h: usize| board.iter().any(|&k| w.jobs.goal[k] == GUARD && w.jobs.person[k] < 0 && w.jobs.tile[k] as usize == at(w, h));
        if let Some(h) = tower.filter(|&h| !watched(self, h)) {
            return self.offer_work(i, GUARD, at(self, h), None, pay * usual_for(GUARD), true, 1);
        }
        None
    }

    /// Are the grown people of village v so well fed, one with another, that some can do what feeds nobody today?
    pub(super) fn can_spare_hands(&self, v: usize) -> bool {
        let a = &self.agents;
        let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32);
        let (all, full) = grown.fold((0.0, 0.0), |(n, sum), i| (n + 1.0, sum + (a.energy[i] / a.cap[i]).min(1.0)));
        full >= self.facts[CORES_FROM] * all
    }

    /// Which building a village of this size with so much in its store could use first.
    fn lacks_core(&self, v: usize) -> Option<usize> {
        let planned = self.next_core(v).filter(|&k| self.has_planners && self.core_of(v, k).is_none());
        if self.has_planners && self.locks || planned.is_some() {
            return planned;
        }
        if self.wants_granary(v) {
            return Some(0);
        }
        let none = |k: usize| self.core_of(v, k).is_none();
        let t = self.villages.tile[v] as usize;
        let grown = self.villages.grown[v];
        if none(0) && self.stored(v) > 0.6 * self.room_for_food(t) {
            return Some(0);
        }
        if none(3) && grown >= 10 && !self.has_part(v, WATCH) {
            return Some(3);
        }
        let ore = self.map.vein[t] >= 0 && grown >= 10;
        [1, 2].into_iter().find(|&k| ore && none(k))
    }

    /// Does village v live off fields, and keep what they bear in a mere hut?
    fn wants_granary(&self, v: usize) -> bool {
        self.keeps_grain && self.harvests && self.core_of(v, 0).is_none() && self.villages.grown[v] >= GRANARY_FROM && self.storehouse(v).is_some()
    }

    /// Where the village has a granary to begin, to finish or to mend, and how many can still be of use there.
    pub(crate) fn granary_work(&self, v: usize) -> Option<(usize, usize)> {
        let planned = if self.has_planners { self.core_work(v) } else { None };
        if self.has_planners && self.locks || planned.is_some() {
            return planned;
        }
        let (t, lacks) = match self.core_of(v, 0) {
            Some(h) if self.lacks_work(h) => (self.homes.tile[h] as usize, self.lacks_loads(h).iter().sum::<f64>()),
            Some(_) => return None,
            None if self.wants_granary(v) => (self.core_ground(v, 0)?, self.loads_of(A_GRANARY_ROW).iter().sum::<f64>()),
            None => return None,
        };
        Some((t, lacks.ceil().clamp(1.0, 4.0) as usize))
    }

    /// The best ground for this building around the store of village v: near it, but a pit further off, and a tower on a
    /// height.
    pub fn core_ground(&self, v: usize, k: usize) -> Option<usize> {
        let at = self.villages.tile[v] as usize;
        let (x, y) = self.map.grid.place(at);
        let mut best: Option<(f64, usize)> = None;
        for (dx, dy) in (-BUILDS_WITHIN..=BUILDS_WITHIN).flat_map(|b| (-BUILDS_WITHIN..=BUILDS_WITHIN).map(move |a| (a, b))) {
            let Some(t) = self.map.grid.tile(x + dx, y + dy).filter(|&t| self.raises_at(t) == k) else { continue };
            let far = dx.abs().max(dy.abs()) as f64;
            // Not where the next high water stands.
            let low = self.nearest_around(t, 2, |n| self.map.kind[n] == FRESH && self.map.level[n] >= self.map.level[t]).is_some();
            let far_from_water = if low { 6.0 } else { 0.0 };
            let rises = (self.map.level[t] - self.map.level[at]) as f64;
            let cost = far_from_water + match k {
                1 => (far - 6.0).abs(),
                3 => 0.5 * (far - 5.0).abs() - 2.0 * rises,
                _ => far,
            };
            if far < 2.0 || best.is_some_and(|b| cost >= b.0) {
                continue;
            }
            // Loads are carried there: a way around a tall step counts, and where none leads nothing is built.
            let Some((way, _)) = self.paths.way(&self.map, t, at) else { continue };
            let cost = cost + (way - 1.5 * far).max(0.0);
            let cost = cost + if k == 1 && self.ironwork { self.trouble_with_wood(t) } else { 0.0 };
            if best.is_none_or(|b| cost < b.0) && self.may_begin_core(v, k, t) {
                best = Some((cost, t));
            }
        }
        best.map(|b| b.1)
    }

    /// How far wood has to be carried to a pit on tile t, and how much of a climb that is. Four loads go in at a time.
    fn trouble_with_wood(&self, t: usize) -> f64 {
        let Ok(trees) = usize::try_from(self.map.wood[t]) else { return FAR_FROM_WOOD };
        let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(trees));
        let far = (x - u).abs().max((y - v).abs()) as f64;
        self.paths.way(&self.map, trees, t).map_or(FAR_FROM_WOOD, |(way, _)| 0.5 * far + (way - 1.5 * far).max(0.0))
    }

    /// Is there still something to do of a job of raising on tile t for village v?
    pub(super) fn is_raised_for(&self, v: usize, t: usize) -> bool {
        if self.in_ditch(t) {
            return self.ditch_work(v).contains(&t);
        }
        if let Some(k) = self.to_be_covered(t) {
            return self.covers[k].village == v as i32;
        }
        match self.core_on(t) {
            Some(h) => self.homes.village[h] == v as i32 && self.lacks_work(h),
            None => self.may_begin_core(v, self.raises_at(t), t),
        }
    }
}

/// The way of constants/planners.rs that core building k belongs to.
fn way_of(k: usize) -> Option<usize> {
    OPENINGS.iter().position(|way| way.cores.contains(&k))
}

fn usual_for(goal: u8) -> f64 {
    super::council::usual(goal).1
}
