//! Raising walls, doors and towers, and bringing them down.

use super::mines::Ware;
use super::passage::Who;
use super::squares::Why;
use super::terrain::SIDES;
use super::Kind;
use crate::agent::views::Views;
use super::owners::Whose;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Puts loads of wood and stone on tile t, for whoever `owner` is (a row), or takes them away with
    /// numbers below 0. With nothing left the tile is free again.
    pub fn pile_up(&mut self, t: usize, wood: f64, stone: f64, gate: bool, owner: Option<usize>) {
        let k = self.work_on(t).unwrap_or_else(|| self.found_work(t, gate));
        let before = (self.rise(t), self.works.gate[k]);
        self.works.wood[k] = (self.works.wood[k] + wood).clamp(0.0, MOST_WOOD);
        let most = MOST_LOADS - self.works.wood[k];
        self.works.stone[k] = (self.works.stone[k] + stone).clamp(0.0, most);
        if gate {
            (self.works.gate[k], self.works.door[k]) = (true, 1.0);
        }
        if let Some(i) = owner {
            self.works.owner[k] = self.agents.uid[i];
            self.works.family[k] = self.agents.line[i];
            self.works.household[k] = self.agents.home[i];
            self.works.house[k] = self.agents.house[i];
            self.works.village[k] = self.works_for(i).map_or(-1, |v| v as i32);
        }
        if self.works.wood[k] + self.works.stone[k] < 1e-6 {
            self.works.clear(k);
            self.tiles.work[t] = -1;
        }
        if before != (self.rise(t), self.work_on(t).is_some_and(|k| self.works.gate[k])) {
            self.way_changed(t);
            self.stir(t);
        }
    }

    /// Walls take the ground they stand on. A fence with a door goes around it, and what grows there
    /// goes on growing.
    fn found_work(&mut self, t: usize, gate: bool) -> usize {
        if self.tiles.plant_at[t] >= 0 && !gate {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        let empty =
            (0..self.works.len()).find(|&k| self.works.wood[k] + self.works.stone[k] <= 0.0);
        let k = empty.unwrap_or_else(|| self.works.push());
        self.works.clear(k);
        self.works.tile[k] = t as u32;
        self.works.since[k] = self.tick;
        self.tiles.work[t] = k as i32;
        k
    }

    /// Takes something off a door. What is broken lets everybody through.
    pub fn harm_door(&mut self, k: usize, harm: f64) {
        let before = self.works.door[k];
        self.works.door[k] = (before - harm).max(0.0);
        if before > 0.0 && self.works.door[k] <= 0.0 {
            self.way_changed(self.works.tile[k] as usize);
        }
    }

    /// Is there anything raised on this tile or on one of the eight around it?
    pub fn beside_wall(&self, t: usize) -> bool {
        if self.works.tile.is_empty() {
            return false;
        }
        let (x, y) = self.map.grid.place(t);
        let raised = |a: usize| {
            self.map
                .grid
                .tile(x + STEP_X[a], y + STEP_Y[a])
                .is_some_and(|n| self.tiles.work[n] >= 0)
        };
        (0..AROUND).any(raised)
    }

    /// Ways and views around tile t have to be worked out anew.
    pub fn way_changed(&mut self, t: usize) {
        self.see_past(t, false);
        self.find_ways_past(t);
        self.mark(t);
        self.find_yards(t);
    }

    /// Works out anew what is seen from tile t and past it.
    pub(super) fn see_past(&mut self, t: usize, ground: bool) {
        let World { map, tiles, works, views, .. } = self;
        let rise = |t: usize| match tiles.work[t] {
            k if k >= 0 => (works.wood[k as usize] + works.stone[k as usize]).ceil() as i32,
            _ => 0,
        };
        let floor = |t: usize| match tiles.work[t] {
            k if k >= 0 && works.gate[k as usize] => 0,
            _ => rise(t),
        };
        views.changed(map.grid, &map.level, (t, ground), rise, floor);
    }

    /// The same for all tiles.
    pub(super) fn see_anew(&mut self) {
        self.views = Views::new(self.map.grid, &self.map.level);
        for t in 0..self.tiles.work.len() {
            if self.tiles.work[t] >= 0 {
                self.see_past(t, false);
            }
        }
    }

    /// How much warmer walls beside tile t keep it: most of all one where the wind comes from. A fence
    /// with a door stands around its tile, so it is a wall on every side of it.
    #[inline]
    pub fn lee(&self, t: usize) -> f64 {
        if self.works.tile.is_empty() {
            return 0.0;
        }
        let (x, y) = self.map.grid.place(t);
        let own = if self.footing(t) > 0.0 { 0.0 } else { self.rise(t).min(1.0) };
        let behind = SIDES[self.air.side];
        let shelter = |(sx, sy): (i32, i32)| {
            let Some(n) = self.map.grid.tile(x + sx, y + sy) else { return 0.0 };
            let most = if (sx, sy) == (-behind.0, -behind.1) { LEE } else { LEE_ASIDE };
            most * self.rise(n).min(1.0).max(own)
        };
        SIDES.into_iter().map(shelter).sum()
    }

    /// A wooden wall beside tile t, or on it.
    pub fn wooden_beside(&self, t: usize) -> Option<usize> {
        if self.works.tile.is_empty() {
            return None;
        }
        let wooden = |t: usize| self.work_on(t).filter(|&k| self.works.wood[k] > 0.0 && !self.works.rails[k] && self.ring_on(t) == NO_RING);
        let mut found = wooden(t);
        self.map.grid.sides(t, |n| found = found.or(wooden(n)));
        found
    }

    /// A fire is fed with wood out of the wall.
    pub(crate) fn burn_wall_beside(&mut self, t: usize) {
        if let Some(k) = self.wooden_beside(t) {
            self.wear_work(k, 0.25, 0.0, -1);
        }
    }

    /// Takes some of the wood and the stone out of a wall. Nothing is left of it when both are gone.
    pub(super) fn wear_work(&mut self, k: usize, wood: f64, stone: f64, who: i32) {
        let (t, owner) = (self.works.tile[k] as usize, self.works.owner[k]);
        self.pile_up(t, -wood, -stone, false, None);
        if self.tiles.work[t] < 0 {
            self.note(Kind::Razed, who, owner, t);
        }
    }

    /// A blaze eats the wood of a wall that it has taken hold of.
    pub(super) fn scorch_work(&mut self, k: usize, wood: f64) {
        self.wear_work(k, wood.min(self.works.wood[k]), 0.0, -1);
    }

    /// Weather wears walls down, and fire beside them burns the wood.
    pub fn age_works(&mut self) {
        if self.works.tile.is_empty() {
            return;
        }
        for f in 0..self.fires.len() {
            let t = self.fires[f] as usize;
            let mut beside = [None; 5];
            beside[0] = self.work_on(t);
            let mut n = 1;
            self.map.grid.sides(t, |s| {
                beside[n] = self.work_on(s);
                n += 1;
            });
            let indoors = self.home_on(t).is_some();
            for k in beside.into_iter().flatten() {
                // The hearth of a home in the row of a village's wall is under a roof.
                let kept = indoors && self.ring_on(self.works.tile[k] as usize) != NO_RING;
                if self.works.wood[k] > 0.0 && !kept {
                    let wet = self.tiles.doused[self.works.tile[k] as usize];
                    // As long as a whole wall takes, for there is less of it, and less of it is near the fire.
                    let thin = if self.works.rails[k] { self.rail_wood() } else { 1.0 };
                    self.wear_work(k, thin * WALL_BURNS * (1.0 - wet), 0.0, -1);
                }
            }
        }
        if self.tick % self.every(SOIL_EVERY) != 0 {
            return;
        }
        let storm = if self.weather[0] > 0 { STORM_WEAR } else { 1.0 };
        let ticks = self.every(SOIL_EVERY) as f64 * storm;
        for k in 0..self.works.len() {
            let (wood, stone) = (self.works.wood[k], self.works.stone[k]);
            if wood + stone > 0.0 {
                let rot = |part: f64, rate: f64| if part > 0.0 { rate * ticks } else { 0.0 };
                let mut soaked = false;
                let t = self.works.tile[k] as usize;
                self.map.grid.sides(t, |n| soaked |= self.tiles.wet[n]);
                // The posts of a village's wall stand deep.
                let deep = if self.ring_on(t) == NO_RING { 1.0 } else { WEARS_BY_YEARS };
                let falls = self.falls_faster(k) * deep;
                let wood_rots = falls * WOOD_ROTS * if soaked { SOAKED_ROTS } else { 1.0 };
                let wood_rots = if self.works.rails[k] { self.rail_wood() * wood_rots } else { wood_rots };
                self.wear_work(k, rot(wood, wood_rots), rot(stone, falls * STONE_WEARS), -1);
            }
        }
    }

    /// What a load takes from whoever carries it, in one of its two kinds.
    #[inline]
    pub fn burden(&self, i: usize, of: [f64; 2]) -> f64 {
        self.agents.load[i] * of[self.agents.rock[i] as usize] * (1.0 - CARRIES_EASY * self.agents.practice[i][HAULING])
    }

    /// Can i win a load where it stands? Its hands must hold nothing else.
    pub fn can_win(&self, i: usize, t: usize) -> bool {
        let a = &self.agents;
        let free = a.held[i] <= 0.0 && a.load[i] < 1.0 && a.pail[i] <= 0.0;
        let ware = self.ware_at(i, t);
        self.set.has(WALLS)
            && free
            && ware.is_some()
            && (a.load[i] <= 0.0 || self.ware_of(i) == ware)
    }

    /// Wins some of a load.
    pub fn win(&mut self, i: usize, t: usize) -> f64 {
        if self.agents.seeks[i] == super::salt::SALTS {
            return self.scrape(i, t);
        }
        let Some(ware) = self.ware_at(i, t).filter(|_| self.can_win(i, t)) else { return 0.0 };
        let rock = !matches!(ware, Ware::Wood | Ware::Coal);
        if self.heap_of(ware, t) > 0.0 && self.may_use_heap(i, t) {
            // It is shouldered in one go.
            let room = 1.0 - self.agents.load[i];
            let whose = self.tiles.heap_whose[t];
            let (some, cut) = self.off_the_heap(ware, t, room);
            self.agents.cut[i] = if self.agents.load[i] <= 0.0 { cut } else { 0.0 };
            self.agents.load[i] = (self.agents.load[i] + some).min(1.0);
            (self.agents.rock[i], self.agents.ore[i]) = (rock, ware == Ware::Ore);
            (self.agents.earth[i], self.agents.coal[i]) = (ware == Ware::Earth, ware == Ware::Coal);
            self.agents.load_whose[i] = if whose == Whose::House(self.agents.house[i]).code() { 0 } else { whose };
            self.agents.worked[i] = true;
            return WORK_COST;
        }
        if ware == Ware::Coal {
            return self.shovel_coal(i, t);
        }
        if let Some(h) = self.loose_wood(t).filter(|_| ware == Ware::Wood) {
            let some = self.pull_out(h, 1.0 - self.agents.load[i]);
            self.agents.load[i] += some;
            (self.agents.rock[i], self.agents.ore[i]) = (false, false);
            (self.agents.earth[i], self.agents.cut[i], self.agents.worked[i]) = (false, 0.0, true);
            return WORK_COST;
        }
        let kind = rock as usize;
        let trade = if rock { STONEWORK } else { WOODWORK };
        let some = self.agents.mass[i]
            * (WINNING[kind] + TOOL_WINNING[kind] * self.edge(i))
            * self.pace_at(i, trade);
        self.practise(i, trade);
        if !rock {
            self.take_growth(i, t);
            self.fell(t, some);
        }
        self.agents.load[i] = (self.agents.load[i] + some).min(1.0);
        (self.agents.rock[i], self.agents.ore[i]) = (rock, ware == Ware::Ore);
        (self.agents.earth[i], self.agents.coal[i], self.agents.lode[i], self.agents.cut[i], self.agents.load_whose[i]) = (false, false, 0, 0.0, 0);
        self.blunt(i, TOOL_WEAR);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Has i so much of a load of wood on its shoulder?
    pub fn has_wood(&self, i: usize, some: f64) -> bool {
        self.set.has(WALLS) && !self.agents.rock[i] && !self.agents.coal[i] && self.agents.load[i] >= some - 1e-9
    }

    /// Uses up so much of the load of wood that i carries, if it has that much.
    pub fn use_wood(&mut self, i: usize, some: f64) -> bool {
        let has = self.has_wood(i, some);
        if has {
            self.agents.load[i] -= some;
            if self.agents.load[i] < 1e-6 {
                self.agents.load[i] = 0.0;
            }
        }
        has
    }

    /// Can i put its load down on tile n from where it stands, or could it from beside it?
    pub fn fits(&self, i: usize, n: usize) -> bool {
        let a = &self.agents;
        if self.raises_ring(i, n) {
            return self.fits_ring(i, n);
        }
        if !self.set.has(WALLS) || a.load[i] < 1.0 {
            return false;
        }
        match self.ware_of(i) {
            Some(Ware::Earth) => return self.takes_earth(i, n),
            Some(Ware::Ore | Ware::Coal | Ware::Lode) => return false,
            _ => {}
        }
        if self.work_on(n).is_none() && self.off_plan(A_WALL, n) != Why::Free {
            return false;
        }
        let (wood, stone) =
            self.work_on(n).map_or((0.0, 0.0), |k| (self.works.wood[k], self.works.stone[k]));
        let room =
            wood + stone + 1.0 <= MOST_LOADS + 0.5 && (a.rock[i] || wood + 1.0 <= MOST_WOOD + 0.5);
        let tower = wood + stone + 1.0 > TOWER && self.set.has(EARTHWORKS);
        let stands = !tower || self.firm(n) >= FIRM_HUT;
        room && stands && !self.map.floored(n) && self.may_raise(i, n) && !self.shuts_in(n, LOAD_RISE)
    }

    /// Is tile n ground to build on, with nobody on it but i?
    pub fn may_raise(&self, i: usize, n: usize) -> bool {
        self.may_raise_for(i, n, None)
    }

    /// The same for whoever levels the ground around home `own`.
    pub(super) fn may_raise_for(&self, i: usize, n: usize, own: Option<usize>) -> bool {
        let free = self.map.kind[n] != SEA
            && self.tiles.home[n] < 0
            && self.tiles.fire[n] <= 0
            && self.tiles.site[n] < 0
            && !self.before_door_of(n, own);
        let (x, y) = self.map.grid.centre(n);
        let mut taken = false;
        self.crowd.each(x, y, 1.0, |j| {
            taken |= j != i && self.agents.energy[j] > 0.0 && self.ground(j) == n;
        });
        self.game_near.each(x, y, 1.0, |a| {
            taken |= self.animals.food[a] > 0.0 && self.animal_tile(a) == n;
        });
        free && !taken
    }

    /// Is tile n under the hands of someone on tile t?
    pub fn at_hand(&self, t: usize, n: usize) -> bool {
        let ((x, y), (nx, ny)) = (self.map.grid.place(t), self.map.grid.place(n));
        (x - nx).abs() <= 1
            && (y - ny).abs() <= 1
            && (self.map.lies(t) - self.map.lies(n)).abs() <= REACHES
    }

    /// What i does next about putting its load down on tile n: walk there, or work. None when there is
    /// nothing more to do.
    pub fn go_on_with(&mut self, i: usize, n: usize, job: u8) -> Option<u8> {
        let fits = if job == PROP { self.can_prop(i, n) } else { self.fits(i, n) };
        if !fits {
            return None;
        }
        if self.agents.aims[i] != n as i32 {
            (self.agents.aims[i], self.agents.laid[i]) = (n as i32, 0.0);
        }
        if self.at_hand(self.ground(i), n) {
            return Some(job);
        }
        self.step_towards(i, n)
    }

    /// Sets the load down on the tile that i has chosen. Returns the energy it took.
    /// It goes around whatever is there, a plant or the builder itself, and then it has a door. On bare
    /// ground it is a plain piece.
    pub fn work_near(&mut self, i: usize) -> f64 {
        let Ok(n) = usize::try_from(self.agents.aims[i]) else { return 0.0 };
        let here = self.ground(i);
        if !self.at_hand(here, n) || !self.fits(i, n) {
            return 0.0;
        }
        self.agents.worked[i] = true;
        self.agents.laid[i] += LAYING[self.agents.rock[i] as usize];
        if self.agents.laid[i] < 1.0 {
            return WORK_COST;
        }
        if self.raises_ring(i, n) {
            self.agents.laid[i] = 0.0;
            self.lay_ring(i, n);
            self.note(Kind::Raised, self.agents.uid[i], -1, n);
            return WORK_COST;
        }
        (self.agents.laid[i], self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0, 0.0);
        if self.agents.earth[i] && self.agents.rock[i] {
            self.lay_earth(i, n);
            return WORK_COST;
        }
        let old = self.work_on(n);
        let around = n == here || self.tiles.plant_at[n] >= 0;
        let door = old.map_or(around, |k| self.works.gate[k]);
        let (wood, stone) = if self.agents.rock[i] { (0.0, 1.0) } else { (1.0, 0.0) };
        self.pile_up(n, wood, stone, door, Some(i).filter(|_| old.is_none()));
        self.note(Kind::Raised, self.agents.uid[i], -1, n);
        WORK_COST
    }

    /// The piece of wall that i would strike: a stranger's within reach, the weakest place first, or
    /// else one that it knows how to take apart.
    pub fn piece_at_hand(&self, i: usize) -> Option<usize> {
        let here = self.ground(i);
        if !self.set.has(WALLS) || !self.beside_wall(here) {
            return None;
        }
        let (x, y) = self.map.grid.place(here);
        let holds = |k: usize| {
            let own = self.knows_latch(Who::Person(i), k);
            let door = self.works.gate[k] && self.works.door[k] > 0.0;
            let all = self.works.wood[k] + STONE_HOLDS * self.works.stone[k];
            if own {
                1e3 + all
            } else if door {
                self.works.door[k]
            } else {
                all
            }
        };
        (0..AROUND)
            .filter_map(|a| self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]))
            .filter(|&n| self.at_hand(here, n))
            .filter_map(|n| self.work_on(n))
            // Whoever wants to get into a pen climbs over the rails.
            .filter(|&k| !self.works.rails[k])
            // Nobody takes down the wall of its own village.
            .filter(|&k| self.ring_on(self.works.tile[k] as usize) == NO_RING || self.works.village[k] != self.agents.village[i] || self.agents.village[i] < 0)
            .min_by(|&a, &b| holds(a).total_cmp(&holds(b)))
    }

    /// Whoever knows how a wall is tied takes it apart and has a load in hand again. Others hack at
    /// it, and at its door first.
    pub fn break_wall(&mut self, i: usize, k: usize) -> f64 {
        let t = self.works.tile[k] as usize;
        let uid = self.agents.uid[i];
        let rock = self.works.wood[k] <= 0.0;
        self.agents.worked[i] = true;
        if self.knows_latch(Who::Person(i), k) {
            let free = self.agents.held[i] <= 0.0
                && (self.agents.load[i] <= 0.0
                    || self.ware_of(i) == Some(if rock { Ware::Stone } else { Ware::Wood })
                        && self.agents.load[i] < 1.0);
            if free {
                (self.agents.rock[i], self.agents.ore[i]) = (rock, false);
                (self.agents.earth[i], self.agents.coal[i]) = (false, false);
                self.agents.load[i] = (self.agents.load[i] + UNTIES).min(1.0);
            }
            let (wood, stone) = if rock { (0.0, UNTIES) } else { (UNTIES, 0.0) };
            self.wear_work(k, wood, stone, uid);
            return WORK_COST;
        }
        self.put_down(i); // it takes both hands
        let harm = HACKS * self.pounds(i);
        self.works.struck[k] = self.tick;
        self.note(Kind::Raided, uid, self.works.owner[k], t);
        if self.works.gate[k] && self.works.door[k] > 0.0 {
            self.harm_door(k, harm / DOOR_HOLDS);
            if self.works.door[k] <= 0.0 {
                self.note(Kind::Breached, uid, self.works.owner[k], t);
            }
        } else if rock {
            self.wear_work(k, 0.0, harm / STONE_HOLDS, uid);
        } else {
            self.wear_work(k, harm, 0.0, uid);
        }
        self.wear_tool(i)
    }

    /// Works out anew which ground around tile t is closed to strangers, and how large it is.
    pub(super) fn find_yards(&mut self, t: usize) {
        let (x, y) = self.map.grid.place(t);
        let near: Vec<usize> =
            (0..AROUND).filter_map(|a| self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a])).collect();
        self.yards.resize(self.map.kind.len(), 0);
        for &n in &near {
            if self.yards[n] > 0 {
                // All of the old yard is found again by walking about in it, walls included.
                let old: Vec<usize> = self.ground_from(n, |w, _, to| w.yards[to] > 0);
                old.into_iter().for_each(|n| self.yards[n] = 0);
            }
        }
        let anybody = Who::Kin(-2, -2, -2);
        let mut seen: Vec<usize> = vec![];
        for &n in &near {
            if self.tiles.work[n] >= 0 || seen.contains(&n) {
                continue;
            }
            let ground = self
                .ground_from(n, |w, from, to| w.passes(from, to, anybody) && w.no_shut_home(to));
            if ground.len() <= YARD_MOST {
                ground.iter().for_each(|&n| self.yards[n] = ground.len() as u16);
            }
            seen.extend(ground);
        }
    }

    fn no_shut_home(&self, t: usize) -> bool {
        !self.home_on(t).is_some_and(|h| self.shut(h))
    }

    /// The tiles that one gets to from tile t, but no more than a few over YARD_MOST.
    fn ground_from(&self, t: usize, goes: impl Fn(&World, usize, usize) -> bool) -> Vec<usize> {
        let (mut all, mut k) = (vec![t], 0);
        while k < all.len() && all.len() <= YARD_MOST {
            let (x, y) = self.map.grid.place(all[k]);
            for a in 1..AROUND {
                let Some(n) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
                if goes(self, all[k], n) && !all.contains(&n) {
                    all.push(n);
                }
            }
            k += 1;
        }
        all
    }

    /// How closed the ground at tile t is: 0 in the open, more the smaller the yard.
    pub fn yard(&self, t: usize) -> f64 {
        match self.yards.get(t) {
            Some(&n) if n > 0 => 1.0 - 0.9 * (n as f64 / YARD_MOST as f64).min(1.0),
            _ => 0.0,
        }
    }

    /// Which of the four sides of tile t strangers cannot come in from.
    pub fn closed_sides(&self, t: usize) -> [bool; 4] {
        let (x, y) = self.map.grid.place(t);
        SIDES.map(|(sx, sy)| {
            let from = self.map.grid.tile(x + sx, y + sy);
            from.is_none_or(|n| {
                self.tiles.work[n] >= 0 && self.rise(n) > self.footing(t)
                    || !self.no_shut_home(n)
                    || !self.map.passable(x + sx, y + sy, x, y)
            })
        })
    }
}
