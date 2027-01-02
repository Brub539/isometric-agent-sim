//! Homes: building, wear, and who owns them. For what happens at the door, see doors.rs.

use super::squares::Plot;
use super::{Event, Kind};
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The home on tile t.
    #[inline]
    pub fn home_on(&self, t: usize) -> Option<usize> {
        let h = self.tiles.home[t];
        (h >= 0).then_some(h as usize)
    }

    /// How strong a roof there is over tile t.
    #[inline]
    pub fn roof(&self, t: usize) -> f64 {
        self.home_on(t).map_or(0.0, |h| if self.is_roofed(h) { self.homes.strength[h] } else { 0.0 })
    }

    /// Is there a roof over tile t that keeps the weather out?
    pub fn sheltered(&self, t: usize) -> bool {
        self.roof(t) >= 1.0
    }

    pub fn note(&mut self, kind: Kind, who: i32, whom: i32, t: usize) {
        self.events.push(Event { kind, who, whom, tile: t as u32 });
        self.remembers_harm(kind, who, whom, t);
    }

    /// Calls `f` with everyone alive in home h.
    pub fn each_inside(&self, h: usize, mut f: impl FnMut(usize)) {
        let t = self.homes.tile[h] as usize;
        let (x, y) = self.map.grid.centre(t);
        let reach = self.homes.wide[h].max(self.homes.deep[h]) as f64;
        self.crowd.each(x, y, reach, |j| {
            if self.agents.energy[j] > 0.0 && self.tile(j) == t {
                f(j);
            }
        });
    }

    pub fn parent_of(&self, i: usize, j: usize) -> bool {
        self.agents.mother[j] == self.agents.uid[i] || self.agents.father[j] == self.agents.uid[i]
    }

    /// Is this i's home? It is for the owner's family, for the owner's parents and children, and
    /// for the partner.
    /// With GROUPS relatives who don't live there have to be let in.
    pub fn belongs(&self, i: usize, h: usize) -> bool {
        if self.is_hired_for(i, h) || self.helps_at(i, h) {
            return true;
        }
        if let Ok(v) = usize::try_from(self.homes.village[h]) {
            let a = &self.agents;
            return a.village[i] == v as i32 || self.store_of(h).is_some() && a.owed_by[i] == v as i32 && a.owed[i] > 0.0;
        }
        let owner = self.homes.owner[h];
        self.homes.family[h] == self.agents.line[i] && !self.set.has(GROUPS)
            || owner >= 0 && (owner == self.agents.father[i] || owner == self.agents.mother[i])
            || self.agents.home[i] == self.homes.tile[h] as i32
    }

    /// One works on one's own home, begins another anywhere on dry ground, or moves into a better one
    /// when no grown-up of the household is in.
    pub fn can_build(&self, i: usize, t: usize) -> bool {
        if let Some(k) = self.to_be_covered(t).filter(|_| self.agents.goal[i] == RAISE) {
            return self.brings_to_cover(i, k) > 0.0;
        }
        if let Some(can) = self.can_raise(i, t) {
            return can;
        }
        let dry = self.map.floored(t) || self.map.kind[t] > FRESH && self.map.kind[t] != SNOW;
        let carries = self.home_on(t).map_or_else(|| self.carries_home(t), |h| self.borne(h));
        if !self.set.has(HOMES) || !dry || carries < WINDBREAK {
            return false;
        }
        let own = usize::try_from(self.agents.home[i]).ok().filter(|&own| own != t);
        let own = own.filter(|_| !self.crowded_out(i));
        let housed = own.map_or(0.0, |own| self.roof(own));
        match self.home_on(t) {
            Some(h) if self.belongs(i, h) && self.homes.owner[h] >= 0 => {
                let asked = self.homes.village[h] >= 0 || self.is_hired_for(i, h) || self.helps_at(i, h);
                (housed <= 0.0 || asked) && self.needs_work(i, h)
            }
            Some(h) => {
                let free = self.may_enter(i, t) && self.guards(h) == 0 && self.given_up(h);
                housed < self.homes.strength[h] && free
            }
            // Anywhere on dry ground, beside a plant or beside a neighbour: a tile is a hundred metres
            // wide, with wood to begin it. The old home stays with those who still live there, or stands open
            // to anybody.
            None => {
                (self.has_wood(i, 1e-3) || self.map.wood_at(t))
                    && (!self.on_grid || self.could_found(t))
            }
        }
    }

    /// Begins a home, or makes the one that stands here stronger. A windbreak goes up out of anything, a
    /// hut takes wood, and a house one load after the other. A broken door comes first, and what is
    /// left to do without a load is to bar it. One without anybody at home changes hands.
    pub fn build(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_build(i, t) {
            return 0.0;
        }
        if let Some(k) = self.to_be_covered(t).filter(|_| self.agents.goal[i] == RAISE) {
            return self.raise_cover(i, k);
        }
        if self.can_raise(i, t).is_some() {
            return self.raise_core(i, t);
        }
        let h = self.home_on(t).unwrap_or_else(|| self.found_home(t));
        let lives = self.lives_there(i, t);
        // Whoever mends for the village moves nobody in.
        let mends = self.keeps_up(i);
        if !mends && (!self.belongs(i, h) || self.homes.owner[h] < 0) {
            self.move_into(lives, h);
        }
        let practice = &self.agents.practice[i];
        let skill = if mends && practice[UPKEEP] > practice[WOODWORK] { UPKEEP } else { WOODWORK };
        let pace = (1.0 + self.edge(i)) * self.pace_at(i, skill);
        self.practise(i, WOODWORK);
        let before = self.homes.strength[h];
        let sound = self.sound_door(h);
        let most = self.could_be(h);
        if before >= HUT && self.homes.door[h] < sound {
            let mends = pace * self.wood_for(i, t, HUT_WOOD * pace / HUT_WORK) / HUT_WORK;
            self.homes.door[h] = (self.homes.door[h] + mends).min(sound);
        } else if self.raided(h) && self.homes.wood[h] > 0.0 && before >= HUT {
            self.bar(i, h, pace / HUT_WORK);
        } else if before < WINDBREAK - SLIGHT {
            let work =
                pace * self.wood_for(i, t, BRUSHWOOD * pace / WINDBREAK_WORK) / WINDBREAK_WORK;
            self.raise_home(i, h, work, WINDBREAK);
        } else if before < SOUND_HUT - SLIGHT
            && most >= SOUND_HUT
            && !(before >= HUT && (self.has_wood(i, 1e-3) || self.has_blocks(i)))
        {
            self.spread_out(h, A_HUT);
            let work = pace * self.wood_for(i, t, HUT_WOOD * pace / HUT_WORK) / HUT_WORK;
            self.raise_home(i, h, work * (SOUND_HUT - WINDBREAK), SOUND_HUT);
        } else if before < most && before >= HUT && (self.has_wood(i, 1e-3) || self.has_blocks(i)) {
            if self.must_level(h) {
                return 0.0;
            }
            self.spread_out(h, A_HOUSE);
            self.set_in(i, h, pace / SETTING);
        } else if self.map.wood_at(t) && before < most && before >= HUT && !self.must_level(h) {
            // Trees at the door: one load is cut and set in without a way between.
            self.spread_out(h, A_HOUSE);
            let some = pace / (SETTING + 1.0 / WINNING[0]);
            self.take_growth(i, t);
            self.fell(t, some);
            self.homes.cut[h] += some;
            let done = self.homes.cut[h] >= 1.0;
            self.add_to_walls(i, h, some, false);
            if done {
                (self.homes.cut[h], self.homes.done[h]) = (0.0, self.tick);
            }
        } else {
            self.bar(i, h, pace / HUT_WORK);
        }
        if self.homes.village[h] < 0 && !mends {
            self.agents.home[lives] = t as i32;
        }
        self.mark(t);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Uses up so much wood, from the trees here or off the shoulder of i. Returns 1, or 0 where there is none.
    fn wood_for(&mut self, i: usize, t: usize, some: f64) -> f64 {
        if self.map.wood_at(t) {
            self.take_growth(i, t);
            self.fell(t, some);
            return 1.0;
        }
        let some = some.min(self.agents.load[i]);
        (some > 0.0 && self.use_wood(i, some)) as u8 as f64
    }

    fn raise_home(&mut self, i: usize, h: usize, work: f64, most: f64) {
        let t = self.homes.tile[h] as usize;
        let before = self.homes.strength[h];
        let after = before + work;
        let after = if after > most - SLIGHT && most < HOUSE { most } else { after.min(most) };
        self.homes.strength[h] = after;
        if after >= HUT && before < HUT {
            self.homes.door[h] = self.sound_door(h);
            self.make_home(self.lives_there(i, t), h);
        }
        if after.floor() > before.floor() {
            self.note(Kind::Built, self.agents.uid[i], -1, t);
        }
        if after == most {
            self.homes.done[h] = self.tick;
        }
    }

    /// Sets some of the load on i's shoulder into the walls of home h.
    fn set_in(&mut self, i: usize, h: usize, work: f64) {
        let some = work.min(self.agents.load[i]);
        self.agents.load[i] -= some;
        self.add_to_walls(i, h, some, self.agents.rock[i]);
        if self.agents.load[i] < 1e-6 {
            (self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0);
            self.homes.done[h] = self.tick;
        }
    }

    /// The walls of house h grow by so much of a load, and better walls carry a better door.
    fn add_to_walls(&mut self, i: usize, h: usize, some: f64, rock: bool) {
        if rock {
            self.homes.rock[h] += some;
        } else {
            self.homes.timber[h] += some;
        }
        self.raise_home(i, h, some * (HOUSE - SOUND_HUT) / HOUSE_LOADS, HOUSE);
        self.homes.door[h] = self.homes.door[h].max(self.sound_door(h));
    }

    /// What the weather and fire took from a house is gone from its loads, and from both alike.
    pub(super) fn count_loads(&mut self, h: usize) {
        let house = (self.homes.strength[h] - SOUND_HUT).max(0.0) / (HOUSE - SOUND_HUT);
        let had = self.homes.timber[h] + self.homes.rock[h];
        if had > 0.0 {
            let left = house * HOUSE_LOADS / had;
            self.homes.timber[h] *= left;
            self.homes.rock[h] *= left;
        }
    }

    /// Has i just finished a step of its home, so that it is time to think again? With wood at hand a
    /// windbreak is not the end of it: its poles are the first of a hut.
    pub fn has_built(&self, i: usize) -> bool {
        let t = self.tile(i);
        let wood = self.map.wood_at(t) || self.has_wood(i, 1e-9);
        self.home_on(t).is_some_and(|h| {
            let goes_on = wood && self.homes.strength[h] < HUT;
            self.homes.done[h] == self.tick - 1 && !goes_on
        })
    }

    /// Has i a stone on its shoulder that is cut into blocks? Only those fit into the walls of a house.
    pub fn has_blocks(&self, i: usize) -> bool {
        let a = &self.agents;
        a.load[i] > 0.0 && a.rock[i] && !a.ore[i] && a.cut[i] >= 1.0
    }

    /// How much of a flame the walls of the home on tile t keep off.
    pub fn fireproof(&self, t: usize) -> f64 {
        self.home_on(t).map_or(0.0, |h| self.keeps_off_fire(h))
    }

    pub fn found_home(&mut self, t: usize) -> usize {
        let empty = (0..self.homes.len()).find(|&h| self.homes.strength[h] <= 0.0);
        let h = empty.unwrap_or_else(|| self.homes.push());
        self.homes.clear(h);
        self.homes.tile[h] = t as u32;
        self.homes.since[h] = self.tick;
        // The best of the ways to put it around this tile, or if none is free just the tile.
        let lot = self.begun_on(t);
        let near = lot.or_else(|| self.on_grid.then(|| self.best_around(A_WINDBREAK, t)).flatten());
        let (x, y) = self.map.grid.place(t);
        self.cover(h, near.unwrap_or(Plot { x, y, wide: 1, deep: 1, way: self.downhill(t) }));
        h
    }

    /// How many times as long home h stands up to age, storms and wet ground: whoever lives in a finished one looks
    /// after it in passing. One that is given up falls as ever, so that its place is free again. This is about
    /// the pace alone: a wall or a door that has worn so far withstands as little as ever, and so does a new one.
    pub fn kept_up(&self, h: usize) -> f64 {
        if !self.lasting || !self.is_lived_in(h) {
            1.0
        } else {
            self.facts[if self.homes.strength[h] > SOUND_HUT { HOUSE_STANDS } else { HUT_STANDS }]
        }
    }

    /// Is home h a finished one that somebody lives in, or the store of a village?
    fn is_lived_in(&self, h: usize) -> bool {
        self.homes.what[h] == 0 && self.homes.strength[h] >= HUT && !self.given_up(h)
    }

    /// The share of sparks that set tile t alight: whoever lives there stamps out the others.
    pub(super) fn sparks_take(&self, t: usize) -> f64 {
        if self.lasting && self.home_on(t).is_some_and(|h| self.is_lived_in(h)) { self.facts[HOMES_CATCH] } else { 1.0 }
    }

    /// Weather wears homes down, and an owner who died is followed by the next of the household.
    pub fn age_homes(&mut self) {
        let storm = if self.weather[0] > 0 { STORM_WEAR } else { 1.0 };
        let flood = if self.wetness() > FLOODS_ABOVE { FLOOD_WEAR } else { 1.0 };
        for h in 0..self.homes.len() {
            if self.homes.strength[h] <= 0.0 {
                continue;
            }
            let t = self.homes.tile[h] as usize;
            let mut low = false;
            // On a bank of earth or on pillars it stands above high water.
            let raised = self.map.dug[t] > 0 || self.map.props[t] > 0;
            for t in self.tiles_of(self.plot_of(h)) {
                self.map.grid.sides(t, |n| low |= self.map.kind[n] == FRESH && !raised);
            }
            if self.homes.what[h] > 0 {
                self.age_core(h, storm.max(if low { flood } else { 1.0 }));
                continue;
            }
            let mut burns = 0.0;
            // Where fire can get away, it does that to a home instead of eating at it from outside.
            if !self.fires.is_empty() && !self.set.has(STOCKS) {
                self.map.grid.sides(t, |n| burns += (self.tiles.fire[n] > 0) as u8 as f64);
            }
            let step = (self.homes.strength[h].ceil() as usize).clamp(1, 3) - 1;
            let lasts =
                if self.homes.strength[h] > SOUND_HUT { LASTS[2] } else { LASTS[step.min(1)] };
            let lasts = lasts * self.kept_up(h);
            let worn = storm.max(if low { flood } else { 1.0 }) / lasts;
            let sinks =
                if self.homes.strength[h] > self.borne(h) + SLIGHT { SINKS } else { 1.0 };
            let falls = if self.homes.strength[h] < HUT && self.is_ruin(h) { RUINS_FALL } else { 1.0 };
            self.homes.strength[h] -= worn * sinks * falls;
            if self.tiles_of(self.plot_of(h)).any(|t| self.swims(t)) {
                self.homes.strength[h] -= 1.0 / WASHED_AWAY;
            }
            self.homes.strength[h] -= WALLS_BURN * burns.min(1.0);
            self.count_loads(h);
            self.wear_door(h);
            self.homes.kettle[h] = (self.homes.kettle[h] - 1.0 / KETTLE_LASTS).max(0.0);
            self.homes.pot[h] = (self.homes.pot[h] - 1.0 / POT_LASTS).max(0.0);
            self.keep_home(h);
            if self.homes.kettle[h] > 0.0 && (self.tick + h as i32) % KETTLE_MOVES == 0 && self.is_left(h) {
                self.hand_on_kettle(h);
            }
            if self.homes.strength[h] <= 0.0 {
                self.hand_on_kettle(h);
                (self.homes.strength[h], self.homes.kettle[h], self.homes.pot[h], self.homes.herbs[h]) = (0.0, 0.0, 0.0, 0.0);
                self.uncover(h);
                self.note(Kind::Ruined, -1, self.homes.owner[h], t);
                self.mark(t);
            } else if self.homes.wide[h] > 1 || self.homes.deep[h] > 1 {
                self.draw_in(h);
            }
        }
    }

    /// The home of someone who died or left stays with whoever else lives there, children first. If
    /// nobody does, it stands open.
    pub fn bequeath(&mut self, i: usize) {
        let uid = self.agents.uid[i];
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0).collect::<Vec<_>>()
        {
            if self.homes.owner[h] != uid || self.homes.village[h] >= 0 {
                continue;
            }
            let rank = |j: usize| (self.parent_of(i, j), self.agents.age[j]);
            let heirs = (0..self.agents.len()).filter(|&j| {
                let lives_here = self.agents.home[j] == self.homes.tile[h] as i32;
                j != i && self.agents.energy[j] > 0.0 && lives_here
            });
            let heir = heirs.max_by_key(|&j| rank(j));
            self.homes.owner[h] = heir.map_or(-1, |j| self.agents.uid[j]);
            if let Some(j) = heir {
                self.homes.family[h] = self.agents.line[j];
                self.homes.house[h] = self.agents.house[j];
                self.note(Kind::Inherited, self.agents.uid[j], uid, self.homes.tile[h] as usize);
            }
        }
    }
}
