//! Places: how many people can be in or at a thing at once (constants/limits.rs), who has one, and where each of
//! them stands. Whoever comes near a thing to work on it takes one of its places, and keeps it for as long as it is at
//! it. A thing without a free place isn't offered to anybody else, and whoever finds it full looks for another.

use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;
use crate::world::mines::Ware;

const NO_LIMIT: usize = u8::MAX as usize;

/// The table of limits, for trials with other numbers in LIMITS="what:most what:most".
pub fn usual_limits() -> [u8; USES] {
    let mut all = std::array::from_fn(|k| LIMITS[k].most);
    for (what, most) in std::env::var("LIMITS").iter().flat_map(|v| v.split(' ')).filter_map(|v| v.split_once(':')) {
        if let (Ok(what), Ok(most)) = (what.parse::<usize>(), most.parse::<u8>()) {
            all[what] = most;
        }
    }
    all
}

impl World {
    /// The most people at once for one of LIMITS.
    #[inline]
    fn most(&self, what: usize) -> usize {
        // While the grain is ripe more hands fit on a field.
        let reaping = match what {
            AT_BED => REAPERS_ON_A_BED,
            AT_FIELD => REAPERS_ON_A_FIELD,
            _ => 0,
        };
        let more = if reaping > 0 && self.harvests && self.is_ripe() { reaping } else { 0 };
        self.limits[what].max(more) as usize
    }

    /// How many fit into home h.
    pub fn room_in(&self, h: usize) -> usize {
        if !self.has_limits {
            return gives(&ROOM, self.homes.strength[h]).ceil() as usize;
        }
        self.most(self.use_of_home(h))
    }

    /// Which limit holds in home h.
    fn use_of_home(&self, h: usize) -> usize {
        if let Some(k) = self.core_kind(h) {
            return IN_CORES + k;
        }
        if self.homes.village[h] >= 0 {
            return IN_STORE;
        }
        [IN_WINDBREAK, IN_HUT, IN_HOUSE][crate::world::squares::home_kind(self.homes.strength[h])]
    }

    /// Is there room for i in home h? Small children always find some with their own, and so does everybody who
    /// defends it. When it is full the household itself moves closer together for those who come in out of the cold.
    pub(super) fn finds_room(&self, i: usize, h: usize) -> bool {
        let (small, own) = (self.is_small(i), self.belongs(i, h));
        if own && (small || self.raided(h)) {
            return true;
        }
        let mut inside = 0;
        self.each_inside(h, |j| inside += (j != i && !self.agents.carried[j] && !self.is_small(j)) as usize);
        let cold = own && (self.light() < 0.05 || self.agents.core[i] < COLD_COMES_IN);
        inside < self.room_in(h) + if cold { FROM_THE_COLD } else { 0 }
    }

    /// The same for whoever is on its way there, or lives there.
    pub(crate) fn finds_place_at_home(&self, i: usize, h: usize) -> bool {
        self.finds_room(i, h)
    }

    #[inline]
    pub(crate) fn is_small(&self, i: usize) -> bool {
        self.agents.age[i] < WORKS_FROM
    }

    /// Does i live with so many others that there is no room for it? Then it can begin a home of its own. Whoever
    /// owns the home is never the one too many.
    pub fn crowded_out(&self, i: usize) -> bool {
        let Some(h) = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t)) else { return false };
        if !self.has_limits || self.homes.owner[h] == self.agents.uid[i] || self.agents.age[i] < ADULT {
            return false;
        }
        let t = self.agents.home[i];
        let live = (0..self.agents.len()).filter(|&j| self.agents.energy[j] > 0.0 && self.agents.home[j] == t && !self.is_small(j));
        live.count() > self.room_in(h)
    }

    /// Which limit holds for somebody who does this act on tile t, if any.
    pub fn use_of(&self, i: usize, act: u8, t: usize) -> Option<usize> {
        let home = self.home_on(t);
        match act {
            EAT | TAKE if home.is_none() => self.food_use(t),
            FARM => Some(if self.is_field(t) || self.joins_field(t) { AT_BED } else { AT_PLANT }),
            BUILD => Some(if home.is_some_and(|h| self.homes.strength[h] >= SOUND_HUT - SLIGHT) { AT_HOUSE_SITE } else { AT_HUT_SITE }),
            HEW if home.is_none() => Some(match self.ware_at(i, t) {
                Some(Ware::Stone) => AT_ROCK,
                Some(Ware::Ore) => AT_ORE,
                _ => AT_TREES,
            }),
            DRINK_UP if self.agents.pail[i] <= 0.0 || self.drinks_from(i, t).is_some() => Some(AT_SHORE),
            _ => None,
        }
    }

    /// The limit for eating or picking on a tile in the open.
    pub fn food_use(&self, t: usize) -> Option<usize> {
        if self.tiles.plant_at[t] >= 0 {
            Some(if self.is_field(t) { AT_BED } else { AT_PLANT })
        } else {
            (self.tiles.pile_look[t] >= 0).then_some(AT_FOOD)
        }
    }

    /// Where the places of a thing on tile t are counted: those around a fire apart from those on its tile.
    #[inline]
    fn key(&self, what: usize, t: usize) -> usize {
        if what == AT_FIRE {
            t + self.map.kind.len()
        } else {
            t
        }
    }

    /// How many have a place there now.
    pub fn taken(&self, what: usize, t: usize) -> usize {
        self.spots[self.key(what, t)].count_ones() as usize
    }

    fn has_place(&self, i: usize, what: usize, t: usize) -> bool {
        self.agents.spot[i] == self.key(what, t) as i32
    }

    /// Would i find a free place there? In a field there is none either when so many work on its other beds.
    pub fn has_room(&self, i: usize, what: usize, t: usize) -> bool {
        if !self.has_limits || self.is_small(i) || self.has_place(i, what, t) {
            return true;
        }
        if self.most(what) == NO_LIMIT {
            return true;
        }
        if self.taken(what, t) >= self.most(what) {
            return false;
        }
        if what != AT_BED {
            return true;
        }
        let here = usize::try_from(self.agents.spot[i]).ok();
        let all = |n: usize| self.spots[n].count_ones() as usize - (here == Some(n) && self.spots[n] > 0) as usize;
        self.block_of_field(t).filter(|&n| self.tiles.tilled[n] > 0.0).map(all).sum::<usize>() < self.most(AT_FIELD)
    }

    /// Whose place on tile t it is before others: family 3, those who live with it 2, friends of somebody there and
    /// everybody on ground that nobody holds 1, strangers 0.
    fn claim(&self, i: usize, t: usize) -> u8 {
        if let Some(h) = self.home_on(t) {
            return if self.belongs(i, h) { 3 } else { 0 };
        }
        let holder = self.holds_at(t).iter().filter(|h| h.family >= 0 && h.how >= 0.3).max_by(|a, b| a.how.total_cmp(&b.how));
        match holder {
            None => 1,
            Some(h) if h.family == self.household_of(i) => 3,
            Some(h) if self.is_ours(i, h.family) => 2,
            Some(_) => 0,
        }
    }

    /// Does i have one of the places there already?
    pub(crate) fn has_place_at(&self, i: usize, what: usize, t: usize) -> bool {
        self.agents.spot[i] == self.key(what, t) as i32
    }

    /// i takes a place there, or keeps the one it has. False if it is full. One who has set out for it but isn't there
    /// yet gives way to somebody with a better claim. Nobody who is at work does.
    pub fn take_place(&mut self, i: usize, what: usize, t: usize) -> bool {
        if !self.has_limits || self.is_small(i) || self.most(what) == NO_LIMIT {
            return true;
        }
        let key = self.key(what, t);
        if self.agents.spot[i] == key as i32 {
            self.agents.spot_till[i] = self.tick + KEPT_FOR;
            return true;
        }
        if !self.has_room(i, what, t) {
            let mine = self.claim(i, t);
            let late = (0..self.agents.len()).filter(|&j| self.agents.spot[j] == key as i32 && self.agents.energy[j] > 0.0);
            let late = late.filter(|&j| self.tile(j) != t && what != AT_FIRE).map(|j| (self.claim(j, t), j)).min();
            match late.filter(|l| mine > l.0) {
                Some((_, j)) => self.leave_place(j),
                None => return false,
            }
            if !self.has_room(i, what, t) {
                return false;
            }
        }
        self.leave_place(i);
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let free = (0..self.most(what).min(16)).filter(|&k| self.spots[key] >> k & 1 == 0);
        let far = |k: &usize| {
            let (sx, sy) = self.spot_of(what, t, *k);
            (sx - x).powi(2) + (sy - y).powi(2)
        };
        let Some(k) = free.min_by(|a, b| far(a).total_cmp(&far(b))) else { return false };
        self.spots[key] |= 1 << k;
        let a = &mut self.agents;
        (a.spot[i], a.spot_no[i], a.spot_till[i]) = (key as i32, k as u8, self.tick + KEPT_FOR);
        true
    }

    /// Is there a place for i to do this on tile t? Whoever is dying of thirst or hunger doesn't ask.
    pub(crate) fn may_work_here(&mut self, i: usize, act: u8, t: usize) -> bool {
        if !self.has_limits {
            return true;
        }
        let Some(what) = self.use_of(i, act, t) else { return true };
        self.take_place(i, what, t) || self.is_dying_for(i, what)
    }

    pub(crate) fn is_dying_for(&self, i: usize, what: usize) -> bool {
        let a = &self.agents;
        match what {
            AT_SHORE => a.water[i] < DYING_OF_THIRST * WATER_FULL,
            AT_BED | AT_PLANT | AT_FOOD => a.energy[i] + a.broth[i] < DYING_OF_HUNGER * a.cap[i],
            _ => false,
        }
    }

    pub fn leave_place(&mut self, i: usize) {
        if let Ok(key) = usize::try_from(std::mem::replace(&mut self.agents.spot[i], -1)) {
            self.spots[key] &= !(1 << self.agents.spot_no[i]);
        }
    }

    /// Counts anew who has a place, once a tick: those who have gone, died or not been heard of lose theirs.
    pub(crate) fn count_places(&mut self) {
        for t in self.spots_at.drain(..) {
            self.spots[t as usize] = 0;
        }
        for i in 0..self.agents.len() {
            let Ok(key) = usize::try_from(self.agents.spot[i]) else { continue };
            let sleeps = self.agents.asleep[i] > 0;
            if self.agents.energy[i] <= 0.0 || self.agents.carried[i] || !sleeps && self.agents.spot_till[i] < self.tick {
                self.agents.spot[i] = -1;
                continue;
            }
            self.spots[key] |= 1 << self.agents.spot_no[i];
            self.spots_at.push(key as u32);
        }
    }

    /// Where whoever has place k there stands.
    fn spot_of(&self, what: usize, t: usize, k: usize) -> (f64, f64) {
        let (x, y) = self.map.grid.centre(t);
        let (dx, dy) = if what == AT_FIRE {
            (RING * DX[1 + k % 8], RING * DY[1 + k % 8])
        } else {
            let spots = if matches!(what, AT_HUT_SITE | AT_HOUSE_SITE) { &CORNERS } else { &SPOTS };
            spots[k % 4]
        };
        (x + dx, y + dy)
    }

    /// The nearest tile around t, no further than so many, for which `fits` holds.
    pub(crate) fn nearest_around(&self, t: usize, reach: i32, fits: impl Fn(usize) -> bool) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let mut best: Option<(i32, usize)> = None;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let far = dx * dx + dy * dy;
                let Some(n) = self.map.grid.tile(x + dx, y + dy) else { continue };
                if far > 0 && best.is_none_or(|b| far < b.0) && fits(n) {
                    best = Some((far, n));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Dry ground without a roof or a wall on it, where somebody can stand.
    pub(crate) fn is_shore(&self, t: usize) -> bool {
        !self.swims(t) && !self.tiles.wet[t] && self.map.kind[t] != SEA && self.tiles.home[t] < 0 && self.tiles.work[t] < 0
    }

    /// The nearest free place on dry ground from which i can drink.
    pub(crate) fn free_shore(&self, i: usize, t: usize) -> Option<usize> {
        self.nearest_around(t, LOOKS_AROUND, |n| {
            self.is_shore(n) && self.drinks_from(i, n).is_some() && self.has_room(i, AT_SHORE, n) && self.clear_view(t, n)
        })
    }

    /// Everybody who stands about moves to its own spot, or out of the way of others: two bodies are never in one place.
    /// Nobody leaves the thing that it is at for that, or steps into water, a home or a wall.
    pub(crate) fn make_way(&mut self) {
        if !self.has_limits {
            return;
        }
        let n = self.agents.len();
        let tiles = self.map.kind.len();
        for i in 0..n {
            let a = &self.agents;
            if a.energy[i] <= 0.0 || a.carried[i] || a.climbed[i] > 0.0 || a.boat[i] >= 0 {
                continue;
            }
            let t = self.ground(i);
            if self.tiles.home[t] >= 0 && a.last_action[i] != BUILD || self.tiles.work[t] >= 0 {
                continue;
            }
            let (x, y) = (a.x[i], a.y[i]);
            let walks = a.moved[i] > 0.0;
            let spot = usize::try_from(a.spot[i]).ok();
            let at_fire = spot.filter(|&k| k >= tiles).map(|k| k - tiles);
            let at_work = spot.filter(|&k| k < tiles && k == self.heart(t));
            let goal = if walks {
                None
            } else if let Some(f) = at_fire {
                let (sx, sy) = self.spot_of(AT_FIRE, f, a.spot_no[i] as usize);
                ((sx - x).powi(2) + (sy - y).powi(2) < 4.0).then_some((sx, sy))
            } else {
                let what = if a.last_action[i] == BUILD { AT_HUT_SITE } else { AT_PLANT };
                at_work.map(|k| self.spot_of(what, k, a.spot_no[i] as usize))
            };
            let (mut dx, mut dy) = (0.0, 0.0);
            match goal {
                Some((gx, gy)) => (dx, dy) = (gx - x, gy - y),
                None => {
                    let wide = self.girth(i);
                    self.crowd.each(x, y, wide + STRETCHED_OUT * GIRTH, |j| {
                        if j == i || self.agents.carried[j] || self.agents.energy[j] <= 0.0 || self.agents.boat[j] >= 0 {
                            return;
                        }
                        let (mut ax, mut ay) = (x - self.agents.x[j], y - self.agents.y[j]);
                        let room = wide + self.girth(j);
                        let mut far = (ax * ax + ay * ay).sqrt();
                        if far >= room {
                            return;
                        }
                        if far < 0.02 {
                            // Exactly on one spot: each goes its own way.
                            let way = 1 + (self.agents.uid[i] as usize * 3 + 1) % 8;
                            (ax, ay, far) = (DX[way], DY[way], 1.0);
                            (dx, dy) = (dx + 0.5 * room * ax, dy + 0.5 * room * ay);
                            return;
                        }
                        let by = 0.5 * (room - far) / far;
                        (dx, dy) = (dx + by * ax, dy + by * ay);
                    });
                }
            }
            let far = (dx * dx + dy * dy).sqrt();
            if far < 0.005 {
                continue;
            }
            let most = if walks { 0.5 * SHUFFLES } else { SHUFFLES };
            let by = (most / far).min(1.0);
            let stays = at_work.is_some() || self.agents.last_action[i] > 8 && self.agents.asleep[i] <= 0 && at_fire.is_none();
            self.shift(i, t, x + by * dx, y + by * dy, stays);
        }
    }

    /// Half the width of a body, or of one that lies there, on the mean of its length and its width.
    #[inline]
    pub fn girth(&self, i: usize) -> f64 {
        let lies = if self.agents.asleep[i] > 0 { STRETCHED_OUT } else { 1.0 };
        lies * GIRTH * (0.42 + 0.58 * (self.agents.age[i] as f64 / ADULT as f64).min(1.0))
    }

    /// Moves i a little, as far as nothing is in the way, and never off its tile if it `stays` there.
    fn shift(&mut self, i: usize, t: usize, x: f64, y: f64, stays: bool) {
        const EDGE: f64 = 0.02;
        let grid = self.map.grid;
        let (tx, ty) = grid.place(t);
        let free = |n: Option<usize>| {
            n.is_some_and(|n| {
                n == t || !stays
                    && self.tiles.home[n] < 0
                    && self.tiles.work[n] < 0
                    && (self.is_shore(n) || self.swims(t))
                    && self.passes(t, n, crate::world::passage::Who::Person(i))
            })
        };
        // Along each axis by itself, so that one slides along what is in the way.
        let keep = |v: f64, k: i32| v.clamp(k as f64 + EDGE, k as f64 + 1.0 - EDGE);
        let x = if free(grid.tile(x.floor() as i32, ty)) { x } else { keep(x, tx) };
        let y = if free(grid.tile(x.floor() as i32, y.floor() as i32)) { y } else { keep(y, ty) };
        if grid.tile(x.floor() as i32, y.floor() as i32).is_some_and(|n| free(Some(n))) {
            (self.agents.x[i], self.agents.y[i]) = (x, y);
        }
    }

    /// What there is on tile t that people share: which limit holds, how many are there by now, and how many can be.
    pub fn places_on(&self, t: usize) -> Option<(usize, usize, usize)> {
        if !self.has_limits || t >= self.map.kind.len() {
            return None;
        }
        if let Some(h) = self.home_on(t) {
            let mut inside = 0;
            self.each_inside(h, |j| inside += (!self.agents.carried[j] && !self.is_small(j)) as usize);
            return Some((self.use_of_home(h), inside, self.room_in(h)));
        }
        let what = if self.tiles.fire[t] > 0 { Some(AT_FIRE) } else { self.food_use(t).or(self.is_field(t).then_some(AT_BED)) };
        let what = what.or(self.map.wood_at(t).then_some(AT_TREES))?;
        Some((what, self.taken(what, t), self.most(what)))
    }

    /// The table in force can be changed on a running island. 0 for no limit at all.
    pub fn set_limit(&mut self, what: usize, most: u8) -> bool {
        if what >= USES {
            return false;
        }
        self.limits[what] = if most == 0 { u8::MAX } else { most.min(16) };
        true
    }
}
