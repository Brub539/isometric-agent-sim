//! Animals that work for people: of the cattle that a family keeps (see pens.rs), those that have learnt to pull go before
//! a plow or a sledge, and find their own way home with a load or without one. Others whom the family lives with borrow them.
//! Nobody is told to have one. Who tends a field or brings in grain, and has a team at hand, goes with it.

use super::animals::*;
use super::fish::FISH;
use super::owners::Whose;
use super::Kind;
use crate::agent::hands::Food;
use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;
use crate::world::passage::Who;

/// What an animal is about: nothing in particular, and then it lives like any other that is kept.
pub const IDLES: u8 = 0;
/// Goes before whoever plows, or beside whoever loads its sledge.
pub const LED: u8 = 1;
/// Goes to the home that the load is for, on its own.
pub const DELIVERS: u8 = 2;
/// Goes back to the field from which it came.
pub const GOES_BACK: u8 = 3;
/// Stands for a while where it was let go, and then goes home.
pub const COMES_HOME: u8 = 4;

/// Tiles behind its leader at which one goes, and from which on the two have lost each other.
const BEHIND: f64 = 0.9;
const BEFORE: f64 = 1.1;
const LOST: f64 = 5.0;
/// Tiles from a home within which somebody of it can unload a sledge.
const UNLOADS: f64 = 4.0;
impl World {
    /// The team of a family: its gear, and whatever of its cattle can work.
    pub fn team_of(&self, house: i32) -> Option<usize> {
        self.teams.house.iter().position(|&h| h >= 0 && h == house)
    }

    /// The same, begun if there is none yet.
    pub fn begin_team(&mut self, house: i32) -> usize {
        if let Some(p) = self.team_of(house) {
            return p;
        }
        let p = self.teams.house.iter().position(|&h| h < 0).unwrap_or_else(|| self.teams.push());
        self.teams.clear(p);
        self.teams.house[p] = house;
        p
    }

    /// The living cattle of the family of team p.
    pub fn cattle_of(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        let (w, house) = (&self.animals, self.teams.house[p]);
        (0..w.len()).filter(move |&a| {
            w.owner[a] == house && house >= 0 && w.kind[a] == GRAZER && w.food[a] > 0.0
        })
    }

    /// Gives every family that has a home, but no team, all it takes: a plow, a sledge, seed, and the next strong one of the
    /// wild cattle, which has learnt to pull. Nobody lives like that by themselves: it is for whoever watches, and for trials.
    pub fn give_teams(&mut self) {
        for i in 0..self.agents.len() {
            let a = &self.agents;
            let first = |j: usize| a.energy[j] > 0.0 && a.age[j] >= ADULT && a.home[j] >= 0;
            let house = a.house[i];
            if !first(i)
                || (0..i).any(|j| a.house[j] == house && first(j))
                || self.team_of(house).is_some()
            {
                continue;
            }
            let yard = self.beside_home(a.home[i] as usize);
            let (x, y) = self.map.grid.centre(yard);
            let p = self.begin_team(house);
            let g = &mut self.teams;
            (g.plow[p], g.sledge[p], g.seed[p], g.seed_look[p]) = (1.0, 1.0, SEED_MOST, 0);
            let w = &self.animals;
            let far = |k: usize| (w.x[k] - x).hypot(w.y[k] - y);
            let fits = |k: &usize| {
                let free = w.owner[*k] < 0 && w.led[*k] < 0;
                w.kind[*k] == GRAZER
                    && w.food[*k] > 0.0
                    && (free || w.owner[*k] == house)
                    && self.strength(*k) > 0.25
            };
            let Some(k) = (0..w.len()).filter(fits).min_by(|&j, &k| far(j).total_cmp(&far(k)))
            else {
                continue;
            };
            let w = &mut self.animals;
            (w.x[k], w.y[k], w.range_x[k], w.range_y[k]) = (x, y, x, y);
            (w.owner[k], w.taught[k], w.calm[k], w.drove[k]) = (house, 1.0, 1.0, -1);
            w.food[k] = w.food[k].max(USUAL_STORES);
        }
    }

    /// How far families have come with animals where an island begins lived in, by lot: one that has to learn, one that
    /// has no plow yet, or all of it. What takes days of work is too rare to learn from else.
    pub(crate) fn begin_with_teams(&mut self) {
        if !self.drafts {
            return;
        }
        self.give_teams();
        for p in 0..self.teams.len() {
            let lot = self.rng.unit();
            if lot < 0.4 {
                for a in self.cattle_of(p).collect::<Vec<_>>() {
                    self.animals.taught[a] = 0.0;
                }
            }
            let g = &mut self.teams;
            g.plow[p] = if lot < 0.6 { 0.0 } else { g.plow[p] };
            g.sledge[p] = if lot < 0.75 { 0.0 } else { g.sledge[p] };
        }
    }

    /// Those of team p that can be put to work now.
    pub fn fit_to_work(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        let w = &self.animals;
        // With a load on the sledge it is the one that stands before it, and no other.
        let (waits, laden) = (self.waits_for_more(p), self.teams.load[p] > 0.0);
        self.cattle_of(p).filter(move |&a| {
            w.taught[a] >= BROKEN_IN
                && if laden {
                    waits && w.errand[a] == DELIVERS
                } else {
                    matches!(w.errand[a], IDLES | COMES_HOME)
                }
                && w.led[a] < 0
                && w.spent[a] < 0.5
                && w.food[a] > 1.2 * TOO_LEAN
                && self.strength(a) > 0.0
                && w.mode[a] != FLEEING
        })
    }

    /// Does the sledge of team p stand on the field half full, until somebody goes on loading it?
    pub fn waits_for_more(&self, p: usize) -> bool {
        self.teams.used_by[p] < 0 && self.teams.load[p] > 0.0 && self.teams.waits[p] >= self.tick
    }

    /// Where what i cuts is to go: the tile of a store, or -1 for its home.
    fn cuts_for(&self, i: usize) -> i32 {
        if self.agents.goal[i] == CARRY {
            self.agents.goal_at[i]
        } else {
            -1
        }
    }

    /// Would what i cuts go to the same place as what lies on the sledge of team p?
    fn same_way(&self, i: usize, p: usize) -> bool {
        let g = &self.teams;
        let to = self.cuts_for(i);
        g.load[p] <= 0.0 || g.load_to[p] == to && (to >= 0 || g.load_for[p] == self.agents.house[i])
    }

    /// The nearest team that i could take to tile t, its own family's first and else that of a family it lives with, with
    /// a plow or a sledge.
    pub fn team_at_hand(&self, i: usize, t: usize, plow: bool) -> Option<usize> {
        if !self.drafts
            || self.agents.leads[i] >= 0
            || self.agents.age[i] < HIRED_FROM
            || self.light() < 0.3
        {
            return None;
        }
        let house = self.agents.house[i];
        let far = |p: usize, x: f64, y: f64| {
            self.team_stands(p)
                .map_or(f64::MAX, |a| (self.animals.x[a] - x).hypot(self.animals.y[a] - y))
        };
        let gets_in = |p: usize| {
            let pen = self.team_stands(p).and_then(|a| self.pen_around(self.animal_tile(a)));
            let gate = pen.and_then(|q| self.work_on(self.pens[q].gate));
            gate.is_none_or(|k| self.knows_latch(Who::Person(i), k))
        };
        let (x, y) = self.map.grid.centre(t);
        let reach = if plow { TEAM_REACH } else { SLEDGE_REACH };
        let fits = |&p: &usize| {
            let gear = if plow { self.teams.plow[p] } else { self.teams.sledge[p] };
            self.teams.house[p] >= 0
                && gear > 0.05
                && self.teams.used_by[p] < 0
                && (self.teams.load[p] <= 0.0
                    || !plow && self.waits_for_more(p) && self.same_way(i, p))
                && self.is_ours(i, self.teams.house[p])
                && far(p, x, y) <= reach
                && far(p, self.agents.x[i], self.agents.y[i]) <= reach
                && (self.teams.house[p] == house || gets_in(p))
        };
        (0..self.teams.len())
            .filter(fits)
            .min_by_key(|&p| (self.teams.house[p] != house, far(p, x, y) as i32))
    }

    /// The animal that somebody goes to who fetches team p.
    pub fn team_stands(&self, p: usize) -> Option<usize> {
        self.fit_to_work(p).next()
    }

    /// i takes the team p out, for work around tile t: those of it that stand near by.
    pub fn hitch(&mut self, i: usize, p: usize, t: usize) -> bool {
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let near = |a: usize| (self.animals.x[a] - x).hypot(self.animals.y[a] - y) < LOST;
        let team: Vec<usize> = self.fit_to_work(p).filter(|&a| near(a)).take(TEAM_HOLDS).collect();
        if team.is_empty() || self.teams.used_by[p] >= 0 {
            return false;
        }
        // A young one walks along, and learns beside those that know.
        let w = &self.animals;
        let young = self.cattle_of(p).find(|&a| {
            w.taught[a] < BROKEN_IN
                && w.age[a] >= GROWN_AT
                && w.led[a] < 0
                && w.food[a] > TOO_LEAN
                && near(a)
        });
        for a in team.into_iter().chain(young) {
            let w = &mut self.animals;
            (w.errand[a], w.led[a], w.led_row[a], w.mode[a]) =
                (LED, self.agents.uid[i], i as i32, ROAMING);
        }
        self.agents.leads[i] = p as i32;
        self.teams.waits[p] = -1;
        (self.teams.used_by[p], self.teams.field[p]) = (self.agents.uid[i], t as i32);
        if self.teams.house[p] != self.agents.house[i] {
            self.teams.lent[p] += 1.0;
        }
        // The dung of their pen goes along.
        if let Some(pen) = self.pens.iter().find(|q| q.house == self.teams.house[p]).copied() {
            for n in pen
                .plot
                .squares()
                .filter(|&s| pen.is_inside(s))
                .filter_map(|(x, y)| self.map.grid.tile(x, y))
                .collect::<Vec<_>>()
            {
                self.teams.muck[p] += std::mem::take(&mut self.tiles.dung[n]);
            }
        }
        // And the heap by their home.
        let home = self.at_home_of(self.teams.house[p]).map(|h| h.0).filter(|_| self.dungs);
        if let Some(n) = home.and_then(|home| self.heap_by(home)) {
            self.teams.muck[p] += std::mem::take(&mut self.tiles.dung[n]);
        }
        true
    }

    /// i lets go of what it leads. The animals find their way: first with their load, and then home.
    pub fn unhitch(&mut self, i: usize) {
        let Ok(p) = usize::try_from(std::mem::replace(&mut self.agents.leads[i], -1)) else {
            return;
        };
        self.agents.furrow[i] = -1;
        self.send_off(p);
    }

    fn send_off(&mut self, p: usize) {
        self.teams.used_by[p] = -1;
        let load = self.teams.load[p];
        let errand = if load > 0.0 { DELIVERS } else { COMES_HOME };
        self.teams.by[p] = self.tick + GETS_HOME;
        // It stands where it is for a while: whoever plowed may only have gone for a drink.
        self.teams.waits[p] = if self.in_furrow(p) { self.tick + STANDS } else { -1 };
        // A sledge with room left stays as well, for whoever goes on cutting there.
        let field = usize::try_from(self.teams.field[p]).ok();
        if load > 0.0 && load < SLEDGE - 1.0 && field.is_some_and(|t| self.has_grain_by(t)) {
            self.teams.waits[p] = self.tick + STANDS_LOADED;
            self.teams.by[p] += STANDS_LOADED;
        }
        for a in self.cattle_of(p).collect::<Vec<_>>() {
            if self.animals.errand[a] == LED {
                (self.animals.errand[a], self.animals.led[a]) = (errand, -1);
            }
        }
    }

    /// Does enough ripe grain stand around tile t to go on loading there today?
    fn has_grain_by(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.place(t);
        let tiles = (-4..=4).flat_map(|dy| (-4..=4).map(move |dx| (x + dx, y + dy)));
        let all = tiles.filter_map(|(x, y)| self.map.grid.tile(x, y)).map(|t| self.grain_at(t));
        self.is_ripe() && self.light() > 0.3 && all.sum::<f64>() > 2.0
    }

    /// The share of its pace that is left to i with what it leads.
    pub(crate) fn led_pace(&self, i: usize) -> f64 {
        let Ok(p) = usize::try_from(self.agents.leads[i]) else { return 1.0 };
        if self.agents.furrow[i] >= 0 {
            if !self.in_furrow(p) {
                return 1.0;
            }
            let pull: f64 = self
                .cattle_of(p)
                .filter(|&a| self.animals.errand[a] == LED)
                .map(|a| self.strength(a))
                .sum();
            return PLOW_PACE * (ONE_PULLS * pull).clamp(0.3, 1.0);
        }
        between(SLEDGE_PACE, (self.teams.load[p] / SLEDGE).min(1.0))
    }

    /// Is the plow of team p in the ground?
    fn in_furrow(&self, p: usize) -> bool {
        self.teams.cuts[p] >= self.tick - 1
    }

    /// What a plow would do some good to on tile t, for i: what grows there without care, or bare
    /// ground at the edge of the field, if there is seed for it. Never a lane, a yard or what is ripe.
    pub fn wants_plow(&self, i: usize, p: usize, t: usize) -> bool {
        let fenced = self.tiles.plant_at[t] < 0 && self.pen_around(t).is_some();
        let soil =
            !fenced && matches!(self.map.kind[t], GRASS | SAND | MARSH) || self.map.floored(t);
        let free = self.home_on(t).is_none()
            && self.site_on(t).is_none()
            && self.work_on(t).is_none()
            && self.tiles.fire[t] <= 0
            && self.may_till(t);
        if !soil || !free || self.tiles.wet[t] || self.tiles.trees[t] >= CLEARED {
            return false;
        }
        if self.before_a_door(t) || self.grows_for_others(i, t) > 0.0 {
            return false;
        }
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            let ripe = self.harvests && self.is_ripe() && self.plants.grain[f] > 0.3;
            return !ripe
                && (self.plants.care[f] < WANTS_PLOW || self.tiles.tilled[t] < WANTS_PLOW);
        }
        let seed = self.teams.seed[p] >= SEEDLING || self.sows(i);
        if !seed {
            return false;
        }
        let mut goes_on = false;
        self.map
            .grid
            .sides(t, |n| goes_on |= self.is_field(n) && self.map.lies(n) == self.map.lies(t));
        goes_on && self.vacant(t) && self.carries_plant(t)
    }

    /// Has i seed in its hands?
    fn sows(&self, i: usize) -> bool {
        self.in_hands(i).is_some_and(|f| f.look != MEAT && f.look != FISH && f.amount >= SEEDLING)
    }

    /// Where the plow of i goes next around tile `at`. It is drawn along a line as far as that goes, and only then turned
    /// into the nearest end of another one, because to turn costs time.
    pub fn next_furrow(&self, i: usize, p: usize, at: usize) -> Option<usize> {
        let (here, grid) = (self.ground(i), self.map.grid);
        let wants = |x: i32, y: i32| grid.tile(x, y).filter(|&t| self.wants_plow(i, p, t));
        // The last tile of a line that goes on from (x, y) to one side, over gaps of a tile but up no step.
        let end = |x: i32, y: i32, side: i32| {
            let (mut last, mut x, mut gap) = (None, x, 0);
            while gap < 2 {
                x += side;
                let t = wants(x, y).filter(|&t| self.map.lies(t) == self.map.lies(here));
                gap = if t.is_some() { 0 } else { gap + 1 };
                last = t.or(last);
            }
            last
        };
        let (x, y) = grid.place(here);
        let onward = if DX[self.agents.facing[i] as usize] < 0.0 { -1 } else { 1 };
        // On along this line.
        if let Some(t) = end(x, y, onward) {
            let back = if wants(x - onward, y).is_some() { end(x, y, -onward) } else { None };
            // Whoever comes into the middle of one begins at its nearer end.
            let nearer =
                back.filter(|&b| (grid.place(b).0 - x).abs() < (grid.place(t).0 - x).abs());
            return Some(nearer.unwrap_or(t));
        }
        let begun = self.agents.furrow[i] == here as i32
            && self.is_field(here)
            && self.tiles.turned[here] < 1.0;
        if begun || wants(x, y).is_some() {
            return end(x, y, -onward).or(Some(here));
        }
        self.best_line(i, p, at, here).map(|b| b.1)
    }

    /// The line around tile `at` that gives most for the way there from tile `from`, a long one farther off before a single
    /// bed close by: the tiles of way for each bed, and where it begins.
    fn best_line(&self, i: usize, p: usize, at: usize, from: usize) -> Option<(f64, usize)> {
        let grid = self.map.grid;
        let wants = |x: i32, y: i32| grid.tile(x, y).is_some_and(|t| self.wants_plow(i, p, t));
        let ((x, y), (cx, cy)) = (grid.place(from), grid.place(at));
        let mut best: Option<(f64, usize)> = None;
        for ty in cy - LINES_REACH..=cy + LINES_REACH {
            let (mut tx, to) = (cx - LINE_REACH, cx + LINE_REACH);
            while tx <= to {
                if !wants(tx, ty) {
                    tx += 1;
                    continue;
                }
                let (mut far, mut beds, mut inner, mut gap, mut u) = (tx, 0, 0, 0, tx);
                let level = grid.tile(tx, ty).map(|t| self.map.lies(t));
                while gap < 2 {
                    if wants(u, ty) && grid.tile(u, ty).map(|t| self.map.lies(t)) == level {
                        let (up, down) = (wants(u, ty - 1), wants(u, ty + 1));
                        (far, gap, beds) = (u, 0, beds + 1 + (up || down) as i32);
                        inner += (up && down) as i32;
                    } else {
                        gap += 1;
                    }
                    u += 1;
                }
                for x0 in [tx, far] {
                    let way = TURNING + ((x0 - x).abs() + (ty - y).abs()) as f64;
                    // Near home comes first. Far out it is worth it just as well, if there is enough to do.
                    let out = FAR_OUT * (cx - cx.clamp(tx, far)).abs().max((ty - cy).abs()) as f64;
                    // Two lines go at once, so a field is begun at its edge and not one line in, or single lines are left.
                    let splits = if 2 * inner > far - tx { SPLITS } else { 1.0 };
                    let (each, t) = (
                        splits * (WAY_COUNTS * way + out) / beds as f64,
                        grid.tile(x0, ty).unwrap(),
                    );
                    if way <= WAY_A_BED * beds as f64 && best.is_none_or(|b| (each, t) < b) {
                        best = Some((each, t));
                    }
                }
                tx = far + 1;
            }
        }
        best
    }

    /// Is there a line around tile `at` that is worth it to fetch team p?
    pub fn waits_for_plow(&self, i: usize, p: usize, at: usize) -> bool {
        let from = self.team_stands(p).map(|a| self.animal_tile(a));
        from.is_some_and(|from| self.best_line(i, p, at, from).is_some())
    }

    /// i has gone so far behind its plow: the ground under that is turned, and the next line beside it.
    pub(crate) fn plow_behind(&mut self, i: usize, far: f64) {
        let (Ok(p), true) = (usize::try_from(self.agents.leads[i]), self.agents.furrow[i] >= 0)
        else {
            return;
        };
        let t = self.ground(i);
        let begun = |w: &World, t: usize| {
            w.tiles.turned[t] > 0.0 && w.tiles.turned[t] < 1.0 && w.is_field(t)
        };
        let cuts = |w: &World, t: usize| begun(w, t) || w.wants_plow(i, p, t);
        if !cuts(self, t) {
            return;
        }
        let (x, y) = self.map.grid.place(t);
        let beside = [1, -1]
            .into_iter()
            .filter_map(|d| self.map.grid.tile(x, y + d))
            .find(|&n| cuts(self, n));
        self.turn_ground(i, p, t, far);
        if let Some(n) = beside {
            self.turn_ground(i, p, n, far);
        }
        let by = self.teams.by[p].max(self.tick + GETS_THERE[0]);
        (self.teams.cuts[p], self.teams.by[p]) = (self.tick, by);
        self.teams.plow[p] = (self.teams.plow[p] - GEAR_WEARS).max(0.0);
        self.practise(i, FIELDWORK);
    }

    /// The weeds go under, and seed and dung go in.
    fn turn_ground(&mut self, i: usize, p: usize, t: usize, far: f64) {
        let (before, was) = (self.tiles.turned[t], self.is_field(t));
        let done = (before.max(0.0) + TURNS_UP * far).min(1.0);
        self.tiles.turned[t] = done;
        self.tiles.tilled[t] = self.tiles.tilled[t].max(done);
        if !was && self.is_field(t) {
            self.one_more(OF_FIELDS, t);
        }
        self.tiles.grass[t] = self.tiles.grass[t].min(1.0 - done);
        if let Ok(f) = usize::try_from(self.tiles.plant_at[t]) {
            self.plants.care[f] = self.plants.care[f].max(PLOWED_CARE * done);
        }
        if done >= 1.0 && before < 1.0 {
            self.teams.plowed[p] += 1.0;
            self.sow_behind(i, p, t);
            let most = if self.dungs && self.feeds_beds(self.village_of(i), DUNG_WAY) { PLOWS_IN } else { MUCK };
            let muck = most.min(self.teams.muck[p]).min((1.0 - self.tiles.rich[t]).max(0.0));
            self.teams.muck[p] -= muck;
            self.tiles.rich[t] += muck;
        }
        self.mark(t);
    }

    /// The tile around which i looks for ground to plow first: its home, if the field is anywhere near that, because what
    /// grows a step from the door feeds the children. Else where it meant to go.
    pub fn works_around(&self, i: usize) -> usize {
        let at = self.agents.goal_at[i].max(0) as usize;
        let home = usize::try_from(self.agents.home[i]).unwrap_or(at);
        let ((x, y), (u, v)) = (self.map.grid.place(at), self.map.grid.place(home));
        if (x - u).abs().max((y - v).abs()) <= LINE_REACH {
            home
        } else {
            at
        }
    }

    /// How fast weeds come back on tile t and its ground sets, next to ground that was worked by hand.
    #[inline]
    pub(super) fn weeds_come(&self, t: usize) -> f64 {
        1.0 - TURNED_KEEPS * self.tiles.turned[t]
    }

    /// Seed out of the bag, or out of the hand, goes into a bare furrow.
    fn sow_behind(&mut self, i: usize, p: usize, t: usize) {
        if !self.vacant(t) || !self.carries_plant(t) {
            return;
        }
        let g = &mut self.teams;
        let seed = if g.seed[p] >= SEEDLING {
            g.seed[p] -= SEEDLING;
            super::plants::Seed {
                look: g.seed_look[p] as u8,
                toxin: g.seed_toxin[p],
                bitter: g.seed_bitter[p],
            }
        } else if let Some(food) = self.in_hands(i).filter(|_| self.sows(i)) {
            self.use_held(i, SEEDLING);
            super::plants::Seed { look: food.look, toxin: food.toxin, bitter: food.bitter }
        } else {
            return;
        };
        self.sprout(t, seed, SPROUT, super::plants::SOWN);
        let f = self.tiles.plant_at[t] as usize;
        self.plants.care[f] = PLOWED_CARE;
    }

    /// The sledge that i can put food on from where it stands: that of the team which it leads.
    pub fn sledge_beside(&self, i: usize) -> Option<usize> {
        let p = usize::try_from(self.agents.leads[i]).ok()?;
        let near = |a: usize| {
            (self.animals.x[a] - self.agents.x[i]).hypot(self.animals.y[a] - self.agents.y[i])
                <= ALONGSIDE_IT
        };
        (self.agents.furrow[i] < 0
            && self.teams.load[p] < SLEDGE
            && self.same_way(i, p)
            && self.cattle_of(p).any(|a| self.animals.errand[a] == LED && near(a)))
        .then_some(p)
    }

    /// What i has just cut goes onto the sledge, and not into its arms.
    pub(crate) fn put_on_sledge(&mut self, i: usize) {
        let (Some(p), Some(food)) = (self.sledge_beside(i), self.in_hands(i)) else { return };
        if food.look == MEAT {
            return;
        }
        let all = self.on_sledge(p).map_or(food, |there| there.with(food));
        self.use_held(i, food.amount);
        let (house, to) = (self.agents.house[i], self.cuts_for(i));
        let g = &mut self.teams;
        if g.load[p] <= 0.0 {
            (g.load_for[p], g.load_to[p]) = (house, to);
        }
        (g.load[p], g.load_look[p], g.load_dry[p]) = (all.amount, all.look as i8, all.dry);
        (g.load_toxin[p], g.load_bitter[p], g.load_foul[p]) = (all.toxin, all.bitter, all.foul);
    }

    fn on_sledge(&self, p: usize) -> Option<Food> {
        let g = &self.teams;
        (g.load[p] > 0.0).then(|| Food {
            look: g.load_look[p] as u8,
            amount: g.load[p],
            toxin: g.load_toxin[p],
            bitter: g.load_bitter[p],
            foul: g.load_foul[p],
            dry: g.load_dry[p],
        })
    }

    /// Where a family lives, and somebody of it who could unload a sledge there now.
    fn at_home_of(&self, house: i32) -> Option<(usize, Option<usize>)> {
        let a = &self.agents;
        let mut home = None;
        for i in
            (0..a.len()).filter(|&i| a.house[i] == house && a.energy[i] > 0.0 && a.home[i] >= 0)
        {
            let t = a.home[i] as usize;
            let (x, y) = self.map.grid.centre(t);
            let near = (x - a.x[i]).hypot(y - a.y[i]) <= UNLOADS;
            if near && a.asleep[i] <= 0 && a.age[i] >= WORKS_FROM {
                return Some((t, Some(i)));
            }
            home = home.or(Some((t, None)));
        }
        home
    }

    /// The store that the load of team p is for, and somebody of that village who could unload it there now.
    fn at_store_of(&self, p: usize) -> Option<(usize, Option<usize>)> {
        let t = usize::try_from(self.teams.load_to[p]).ok()?;
        let v = self.home_on(t).and_then(|h| self.store_of(h))?;
        let (a, (x, y)) = (&self.agents, self.map.grid.centre(t));
        let there = |&i: &usize| {
            let near = (x - a.x[i]).hypot(y - a.y[i]) <= UNLOADS;
            near && a.energy[i] > 0.0
                && a.asleep[i] <= 0
                && a.age[i] >= WORKS_FROM
                && self.village_of(i) == Some(v)
        };
        Some((t, (0..a.len()).find(there)))
    }

    /// Where the load of team p is to go, and somebody there who could unload it now.
    fn load_goes_to(&self, p: usize) -> Option<(usize, Option<usize>)> {
        let home = || self.at_home_of(self.teams.load_for[p]);
        self.at_store_of(p).or_else(home).or_else(|| self.at_home_of(self.teams.house[p]))
    }

    /// What is on the sledge of team p goes into the home on tile t: some of it stays with the team as seed, and a family that lent its team has a tenth.
    fn unload(&mut self, p: usize, t: usize) {
        let Some(mut food) = self.on_sledge(p) else { return };
        let owner = self.teams.house[p];
        let grain = food.amount * food.dry;
        self.teams.hauled[p] += food.amount;
        let kept = (SEED_KEPT * grain).min((SEED_MOST - self.teams.seed[p]).max(0.0));
        if kept > 0.0 {
            food.amount -= kept;
            let g = &mut self.teams;
            g.seed[p] += kept;
            (g.seed_look[p], g.seed_toxin[p], g.seed_bitter[p]) =
                (food.look as i8, food.toxin, food.bitter);
        }
        let store = self.home_on(t).and_then(|h| self.store_of(h));
        if let Some(v) = store {
            self.villages.brought[v] += food.amount;
        }
        if self.teams.load_for[p] != owner {
            if let Some((theirs, _)) = self.at_home_of(owner).filter(|h| h.0 != t) {
                self.lay_for(theirs, food.portion(FOR_THE_LOAN * food.amount), Whose::House(owner));
                food.amount *= 1.0 - FOR_THE_LOAN;
            }
        }
        self.lay_for(t, food, Whose::House(self.teams.load_for[p]));
        (self.teams.load[p], self.teams.load_look[p]) = (0.0, -1);
        (self.teams.load_for[p], self.teams.load_to[p]) = (-1, -1);
        self.teams.sledge[p] = (self.teams.sledge[p] - 20.0 * GEAR_WEARS).max(0.0);
    }

    /// Everything about teams that goes by itself, once in a tick, after people have done what they do.
    pub(crate) fn see_to_teams(&mut self) {
        if self.drafts && self.gives_teams && self.tick % self.every(ESTATES_EVERY) == 0 {
            self.give_teams();
        }
        if !self.drafts || self.teams.house.is_empty() {
            return;
        }
        for p in 0..self.teams.len() {
            if self.teams.house[p] < 0 {
                continue;
            }
            if self.tick % self.every(ESTATES_EVERY) == 0 {
                self.settle_team(p);
                self.put_seed_by(p);
            }
            if self.teams.used_by[p] < 0 {
                self.leave_lying(p);
                continue;
            }
            // Whoever does something else now has let go.
            let i = self.row_of(self.teams.used_by[p]).filter(|&i| {
                let a = &self.agents;
                let at_it = (matches!(a.goal[i], TEND | GATHER | CARRY) || a.rolls[i] >= 0) && a.goal_at[i] >= 0;
                a.leads[i] == p as i32 && a.asleep[i] <= 0 && at_it
            });
            match i {
                Some(i) => {
                    let lost = |a: usize| {
                        (self.animals.x[a] - self.agents.x[i])
                            .hypot(self.animals.y[a] - self.agents.y[i])
                            > LOST
                    };
                    let team: Vec<usize> =
                        self.cattle_of(p).filter(|&a| self.animals.errand[a] == LED).collect();
                    if team.is_empty() || team.into_iter().any(lost) {
                        self.unhitch(i);
                    }
                }
                None => {
                    if let Some(i) = (0..self.agents.len())
                        .find(|&i| self.agents.uid[i] == self.teams.used_by[p])
                    {
                        (self.agents.leads[i], self.agents.furrow[i]) = (-1, -1);
                    }
                    self.send_off(p);
                }
            }
        }
    }

    /// The load of a sledge whose animal has died or run away lies in the field where it was cut, for whoever comes by.
    fn leave_lying(&mut self, p: usize) {
        if self.teams.load[p] <= 0.0
            || self.cattle_of(p).any(|a| self.animals.errand[a] == DELIVERS)
        {
            return;
        }
        let home = || self.at_home_of(self.teams.house[p]).map(|h| h.0);
        if let Some(t) = usize::try_from(self.teams.field[p]).ok().or_else(home) {
            self.unload(p, t);
        }
    }

    /// Of the grain in its store the family of team p keeps some back as seed.
    fn put_seed_by(&mut self, p: usize) {
        let wants = SEED_MOST - self.teams.seed[p];
        if self.teams.house[p] < 0 || wants < 0.1 {
            return;
        }
        let Some((t, _)) = self.at_home_of(self.teams.house[p]) else { return };
        let store = self.pile_on(t);
        if self.tiles.pile_look[t] < 0 || store.look == MEAT || store.look == FISH {
            return;
        }
        let kept = wants.min(SEED_KEPT * store.amount);
        self.shrink_pile(t, kept);
        let g = &mut self.teams;
        g.seed[p] += kept;
        (g.seed_look[p], g.seed_toxin[p], g.seed_bitter[p]) =
            (store.look as i8, store.toxin, store.bitter);
    }

    /// The gear of a family that is gone falls apart. What it taught its cattle they still know.
    fn settle_team(&mut self, p: usize) {
        let (house, a) = (self.teams.house[p], &self.agents);
        if (0..a.len()).any(|i| a.energy[i] > 0.0 && a.house[i] == house) {
            return;
        }
        for b in self.cattle_of(p).collect::<Vec<_>>() {
            (self.animals.errand[b], self.animals.led[b]) = (IDLES, -1);
        }
        self.teams.clear(p);
    }

    /// A tick of work of an animal: it goes with whoever leads it, brings a load home, or goes home itself.
    pub(super) fn live_at_work(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let Some(p) = self.team_of(self.animals.owner[a]) else {
            (self.animals.errand[a], self.animals.led[a]) = (IDLES, -1);
            return;
        };
        let w = &mut self.animals;
        w.milk[a] = (w.milk[a] - 1).max(0);
        let drops = DROPS * w.waste[a];
        w.waste[a] -= drops;
        self.tiles.dung[t] += drops;
        if self.animals.mode[a] == ROAMING {
            self.beware(a);
        }
        if self.animals.mode[a] == FLEEING {
            return self.flee(a);
        }
        let errand = self.animals.errand[a];
        // To walk along with nothing behind it is no work, and a sledge that stands still while it is loaded is none either.
        let waits = self.waits_for_more(p);
        let from = (self.animals.x[a], self.animals.y[a]);
        let pulls = errand == LED && {
            let led = self.row_of(self.teams.used_by[p]);
            let walks = led.is_some_and(|i| matches!(self.agents.last_action[i], 1..=8));
            let laden = self.teams.load[p] > 0.0 || led.and_then(|i| self.cart_of(i)).is_some_and(|k| self.lines[k].cart.load > 0.0);
            self.in_furrow(p) || laden && walks
        };
        if pulls {
            self.pulled(a);
        }
        match errand {
            LED => {
                self.learns_beside(a, p);
                self.follow(a, p);
            }
            DELIVERS if waits => {
                self.crop_grass(a);
                let field = usize::try_from(self.teams.field[p]).unwrap_or(t);
                if self.tick % 10 == 0 && !self.has_grain_by(field) {
                    self.teams.waits[p] = -1;
                }
            }
            // Whoever finds no way lets the load lie at last, and under the roof if it has come that far: somebody will have
            // passed by. A tired animal goes on at half its pace.
            DELIVERS if self.tick > self.teams.by[p] => {
                let near = |&(n, _): &(usize, Option<usize>)| {
                    let (x, y) = self.map.grid.centre(n);
                    (x - self.animals.x[a]).hypot(y - self.animals.y[a]) <= UNLOADS
                };
                let under = self.load_goes_to(p).filter(near).map_or(t, |n| n.0);
                self.unload(p, under);
                self.animals.errand[a] = COMES_HOME;
                self.teams.by[p] = self.tick + GETS_HOME;
            }
            DELIVERS if self.animals.spent[a] >= 1.0 && self.tick % 2 == 0 => {}
            DELIVERS => self.deliver_load(a, p),
            GOES_BACK => self.go_back(a, p),
            _ => {
                self.crop_grass(a);
                if self.teams.waits[p] >= self.tick {
                    return;
                }
                let home = (self.animals.range_x[a], self.animals.range_y[a]);
                if self.goes_near(a, home, 1.5, BASE_SPEED) || self.tick > self.teams.by[p] {
                    self.animals.errand[a] = IDLES;
                }
            }
        }
        // One that stands before a door with its load rests meanwhile.
        if errand == DELIVERS && from != (self.animals.x[a], self.animals.y[a]) {
            self.pulled(a);
        }
    }

    /// Animal a has pulled something heavy for a tick.
    fn pulled(&mut self, a: usize) {
        self.animals.spent[a] = (self.animals.spent[a] + 1.0 / PULLS_FOR).min(1.0);
        self.animals.food[a] = (self.animals.food[a] - PULLING).max(0.0);
    }

    /// May animal a, which is at work, go through the gate of the fence on tile t by itself? Through that of its own family.
    pub(super) fn is_sent_through(&self, a: usize, t: usize) -> bool {
        let (w, here) = (&self.animals, self.animal_tile(a));
        // One that is hungry in a bare pen is let out to graze, and back in, if it is used to people.
        let hungry =
            self.drives && w.owner[a] >= 0 && w.calm[a] >= TAME && w.food[a] < USUAL_STORES;
        let goes = w.errand[a] != IDLES
            || hungry && self.tiles.grass[here] < GRAZED_DOWN && self.tiles.hay[here] <= 1.0;
        goes && self.pens.iter().any(|q| q.house >= 0 && q.house == w.owner[a] && q.gate == t)
    }

    /// One step along the way to tile t. Says whether it is there.
    fn goes_to(&mut self, a: usize, t: usize, near: f64) -> bool {
        let (gx, gy) = self.map.grid.centre(t);
        self.goes_near(a, (gx, gy), near, BASE_SPEED)
    }

    /// The same to any point, at most so far in a tick.
    pub(super) fn goes_near(
        &mut self,
        a: usize,
        (gx, gy): (f64, f64),
        near: f64,
        pace: f64,
    ) -> bool {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let far = (gx - x).hypot(gy - y);
        if far <= near {
            return true;
        }
        let (here, there) = (self.animal_tile(a), self.map.grid.tile(gx as i32, gy as i32));
        let next = there.filter(|&t| t != here).and_then(|t| self.hoofed_way(a, here, t));
        let (tx, ty) = next.map_or((gx, gy), |n| self.map.grid.centre(n));
        let long = (tx - x).hypot(ty - y).max(1e-9);
        let step = pace.min(long);
        self.go_round(a, (tx - x) / long * step, (ty - y) / long * step);
        false
    }

    /// The next tile on the way of animal a: ways that people know lead through homes and over what four legs don't get
    /// over, so it looks for its own, or for the nearest it can get to.
    fn hoofed_way(&self, a: usize, here: usize, there: usize) -> Option<usize> {
        const R: i32 = 9;
        const SIDE: usize = (2 * R + 1) as usize;
        let ((x, y), (gx, gy)) = (self.map.grid.place(here), self.map.grid.place(there));
        let cell = |cx: i32, cy: i32| (cy - y + R) as usize * SIDE + (cx - x + R) as usize;
        // For each tile that was come to: the first step of the way there.
        let mut first = [0u32; SIDE * SIDE];
        first[cell(x, y)] = u32::MAX;
        let mut line = Vec::with_capacity(SIDE * SIDE);
        line.push((x, y, 0));
        let (mut k, mut best) = (0, (f64::MAX, None));
        while k < line.len() {
            let (cx, cy, n) = line[k];
            k += 1;
            let left = ((gx - cx) as f64).hypot((gy - cy) as f64);
            let sum = n as f64 + 1.5 * left;
            if k > 1 && sum < best.0 {
                best = (sum, Some(first[cell(cx, cy)] as usize));
            }
            if left == 0.0 {
                return Some(first[cell(cx, cy)] as usize);
            }
            let from = self.map.grid.tile(cx, cy).unwrap();
            // Straight on before across corners.
            for d in [1, 3, 5, 7, 2, 4, 6, 8] {
                let (nx, ny) = (cx + STEP_X[d], cy + STEP_Y[d]);
                if (nx - x).abs() > R || (ny - y).abs() > R || first[cell(nx, ny)] != 0 {
                    continue;
                }
                let Some(to) = self.map.grid.tile(nx, ny) else { continue };
                let open = |t: usize| {
                    (!self.swims(t) || self.is_flooded(t))
                        && self.tiles.blaze[t] <= 0.0
                        && self.passes(from, t, Who::Animal(a))
                };
                let corner = |cx: i32, cy: i32| self.map.grid.tile(cx, cy).is_some_and(open);
                if !open(to) || d % 2 == 0 && !(corner(nx, cy) && corner(cx, ny)) {
                    continue;
                }
                first[cell(nx, ny)] = if n == 0 { to as u32 } else { first[cell(cx, cy)] };
                line.push((nx, ny, n + 1));
            }
        }
        best.1
    }

    /// One that is led along with an animal that knows how it is done learns it too.
    fn learns_beside(&mut self, a: usize, p: usize) {
        if self.animals.taught[a] >= BROKEN_IN {
            return;
        }
        let shown = self
            .cattle_of(p)
            .any(|b| self.animals.errand[b] == LED && self.animals.taught[b] >= BROKEN_IN);
        if shown {
            self.learns(a, 1.0 / TAUGHT_IN, self.teams.used_by[p], self.animal_tile(a));
        }
    }

    /// Animal a has learnt so much more of its work, from the person with this uid.
    pub(crate) fn learns(&mut self, a: usize, more: f64, from: i32, t: usize) {
        let w = &mut self.animals;
        w.taught[a] = (w.taught[a] + more).min(1.0);
        if w.taught[a] >= BROKEN_IN {
            w.taught[a] = 1.0;
            self.note(Kind::BrokeIn, from, self.animals.owner[a], t);
        }
    }

    /// Goes behind whoever leads it, and before the plow when that is in the ground.
    fn follow(&mut self, a: usize, p: usize) {
        let Some(i) = self.row_of(self.teams.used_by[p]) else { return };
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let d = self.agents.facing[i] as usize;
        let ahead = if self.in_furrow(p) { BEFORE } else { 0.0 };
        let to = (x + ahead * DX[d], y + ahead * DY[d]);
        let to = if self.map.grid.tile(to.0 as i32, to.1 as i32).is_some() { to } else { (x, y) };
        let far = (to.0 - self.animals.x[a]).hypot(to.1 - self.animals.y[a]);
        let gap = if ahead > 0.0 { 0.1 } else { BEHIND };
        self.goes_near(a, to, gap, (far - gap).clamp(0.02, 1.6 * BASE_SPEED));
        if self.animals.spent[a] >= 1.0
            || self.animals.food[a] < TOO_LEAN && self.animals.taught[a] >= BROKEN_IN
        {
            self.unhitch(i);
        }
    }

    /// With its load to the home that it is for. Somebody there has to unload it.
    fn deliver_load(&mut self, a: usize, p: usize) {
        if self.teams.load[p] <= 0.0 {
            // Another one of the team was there first.
            self.animals.errand[a] = if self.wants_back(p) { GOES_BACK } else { COMES_HOME };
            return;
        }
        let Some((t, somebody)) = self.load_goes_to(p) else {
            // Nobody lives anywhere that it could bring it to.
            self.unload(p, self.animal_tile(a));
            return;
        };
        if !self.goes_to(a, t, 1.5) {
            return;
        }
        // Nobody is at home: it grazes before the door for a while, and then whoever passes by unloads it.
        if somebody.is_none() {
            self.crop_grass(a);
            self.teams.by[p] = self.teams.by[p].min(self.tick + STANDS);
        } else {
            self.unload(p, t);
            self.animals.errand[a] = if self.wants_back(p) { GOES_BACK } else { COMES_HOME };
        }
    }

    /// Does somebody still cut grain where the team came from?
    fn wants_back(&self, p: usize) -> bool {
        let Ok(t) = usize::try_from(self.teams.field[p]) else { return false };
        self.reaper_at(t, p).is_some() && self.light() > 0.3
    }

    /// Whoever cuts grain around tile t and may use team p.
    fn reaper_at(&self, t: usize, p: usize) -> Option<usize> {
        let (x, y) = self.map.grid.centre(t);
        let a = &self.agents;
        (0..a.len()).find(|&i| {
            let cuts = a.energy[i] > 0.0
                && a.asleep[i] <= 0
                && (a.goal[i] == GATHER || a.goal[i] == CARRY && a.errand[i] == Good::Food as u8)
                && a.goal_at[i] >= 0
                && a.leads[i] < 0;
            cuts && self.is_ripe()
                && self.is_ours(i, self.teams.house[p])
                && (a.x[i] - x).hypot(a.y[i] - y) <= LINE_REACH as f64
        })
    }

    /// Back to whoever cuts grain there, and on with that one.
    fn go_back(&mut self, a: usize, p: usize) {
        let reaper = usize::try_from(self.teams.field[p]).ok().and_then(|t| self.reaper_at(t, p));
        let Some(i) =
            reaper.filter(|_| self.animals.spent[a] < 0.9 && self.animals.food[a] > TOO_LEAN)
        else {
            self.animals.errand[a] = COMES_HOME;
            return;
        };
        if self.goes_to(a, self.ground(i), 1.5) {
            let w = &mut self.animals;
            (w.errand[a], w.led[a], w.led_row[a]) = (LED, self.agents.uid[i], i as i32);
            if self.teams.used_by[p] < 0 {
                self.agents.leads[i] = p as i32;
                self.teams.used_by[p] = self.agents.uid[i];
            }
        }
    }
}
