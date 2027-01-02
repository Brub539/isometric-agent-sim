//! The grid: which squares a building takes, whether a place is free for it, and how it is fitted in. The
//! sizes stand in constants/sizes.rs. Whoever builds chooses what, and about where; which squares exactly, and which
//! way the door looks, is worked out here from what stands there already.

use crate::constants::*;
use crate::simulation::World;

/// Where a door can look: along y, along x, against y, against x.
pub const WAYS_OUT: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
/// Share of a block from which on a family holds it.
const HOLDS: f32 = 0.3;

/// Why a building cannot stand somewhere. The page knows these by their numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Why {
    Free,
    /// The island ends there.
    Edge,
    Water,
    Snow,
    /// Too few of the 16 patches are firm.
    Soft,
    /// Taken: by a home, a wall, another building, a field, a fire, or by things that lie there.
    Home,
    Wall,
    Building,
    Field,
    Fire,
    Things,
    /// It is the free row before somebody's door.
    Doorway,
    /// Its squares do not all lie at one height.
    Steep,
    /// A roof is too near for something that burns, or it is too near such a thing.
    Roof,
    /// There is no way to its door.
    ShutIn,
    /// It has to stand beside running water.
    NoRiver,
    /// The dead lie there, or will.
    Resting,
    /// A lane of the village, or a quarter that is for something else.
    Lane,
}

/// The squares of one building. `wide` and `deep` are along x and y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    pub x: i32,
    pub y: i32,
    pub wide: i32,
    pub deep: i32,
    pub way: u8,
}

/// The size in force from the start.
pub fn usual_size(what: usize, before: bool) -> [u8; 2] {
    let size = &SIZES[what];
    size.before.filter(|_| before).unwrap_or(size.chosen)
}

/// What a home of this strength counts as.
pub fn home_kind(strength: f64) -> usize {
    if strength > SOUND_HUT + SLIGHT {
        A_HOUSE
    } else if strength > WINDBREAK {
        A_HUT
    } else {
        A_WINDBREAK
    }
}

impl Plot {
    /// So many squares across and deep, as seen from before the door.
    pub fn new((x, y): (i32, i32), [across, deep]: [u8; 2], way: u8) -> Self {
        let (across, deep) = (across as i32, deep as i32);
        let (wide, deep) = if way % 2 == 0 { (across, deep) } else { (deep, across) };
        Plot { x, y, wide, deep, way }
    }

    pub fn squares(self) -> impl Iterator<Item = (i32, i32)> {
        (0..self.deep).flat_map(move |b| (0..self.wide).map(move |a| (self.x + a, self.y + b)))
    }

    /// The row of squares before its door.
    pub fn front(self) -> impl Iterator<Item = (i32, i32)> {
        let (dx, dy) = WAYS_OUT[self.way as usize];
        self.squares().map(move |(x, y)| (x + dx, y + dy)).filter(move |&s| !self.covers(s))
    }

    /// The ground around it with room to walk: a wall goes along its edge.
    fn yard(self) -> Self {
        Plot { x: self.x - YARD, y: self.y - YARD, wide: self.wide + 2 * YARD, deep: self.deep + 2 * YARD, ..self }
    }

    fn on_edge(self, (x, y): (i32, i32)) -> bool {
        let ends = x == self.x || y == self.y || x == self.x + self.wide - 1 || y == self.y + self.deep - 1;
        self.covers((x, y)) && ends
    }

    pub fn covers(self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.wide).contains(&x) && (self.y..self.y + self.deep).contains(&y)
    }

    /// The square that everything in it lies on: its middle, or the one before that.
    pub fn heart(self) -> (i32, i32) {
        (self.x + (self.wide - 1) / 2, self.y + (self.deep - 1) / 2)
    }

    /// Squares between it and a tile, or another plot, along x and along y: below 0 where they overlap.
    fn gaps(self, other: Plot) -> (i32, i32) {
        let gap = |a: i32, long: i32, b: i32, other: i32| (b - a - long).max(a - b - other);
        (gap(self.x, self.wide, other.x, other.wide), gap(self.y, self.deep, other.y, other.deep))
    }

    /// Squares between two plots, 0 if they touch or overlap.
    pub fn apart(self, other: Plot) -> i32 {
        let (a, b) = self.gaps(other);
        a.max(b).max(0)
    }

    /// How far out its front lies, along the way its door looks.
    fn line(self) -> i32 {
        match self.way {
            0 => self.y + self.deep,
            1 => self.x + self.wide,
            2 => -self.y,
            _ => -self.x,
        }
    }

    /// How well two buildings line up: 1 for side by side with their doors in one row and a square between them, or face
    /// to face across a lane; below 0 for two that stand against each other anyhow.
    pub fn lines_up(self, other: Plot) -> f64 {
        let (gx, gy) = self.gaps(other);
        let (beside, ahead) = if self.way % 2 == 0 { (gx, gy) } else { (gy, gx) };
        if self.way == other.way && self.line() == other.line() && (0..=1).contains(&beside) {
            return if beside == 1 { 1.0 } else { 0.7 };
        }
        if (self.way + 2) % 4 == other.way && beside < 0 {
            // Face to face with a lane between them, or back to back.
            let faces = self.line() + other.line() <= 0;
            return match (faces, ahead) {
                (true, 1..=2) => 1.0,
                (false, 0..=1) => 0.6,
                _ => 0.0,
            };
        }
        if gx.max(gy) <= 0 {
            -0.5
        } else {
            0.0
        }
    }
}

impl World {
    /// The squares of home h.
    pub fn plot_of(&self, h: usize) -> Plot {
        let (x, y) = self.map.grid.place(self.homes.corner[h] as usize);
        let homes = &self.homes;
        Plot { x, y, wide: homes.wide[h] as i32, deep: homes.deep[h] as i32, way: homes.way[h] }
    }

    pub fn plot_of_site(&self, s: usize) -> Plot {
        let (x, y) = self.map.grid.place(self.sites.corner[s] as usize);
        let sites = &self.sites;
        Plot { x, y, wide: sites.wide[s] as i32, deep: sites.deep[s] as i32, way: sites.way[s] }
    }

    pub fn site_on(&self, t: usize) -> Option<usize> {
        usize::try_from(self.tiles.site[t]).ok()
    }

    /// Does a building with walls stand on tile t that nobody lives in?
    pub fn closed_site(&self, t: usize) -> bool {
        self.site_on(t).is_some_and(|s| !SIZES[self.sites.what[s] as usize].open)
    }

    /// The tiles of a plot, as far as the island goes.
    pub fn tiles_of(&self, plot: Plot) -> impl Iterator<Item = usize> + '_ {
        plot.squares().filter_map(|(x, y)| self.map.grid.tile(x, y))
    }

    /// Is tile t in the row before somebody's door, which stays free?
    pub fn before_a_door(&self, t: usize) -> bool {
        self.before_door_of(t, None)
    }

    /// The same, but for the door of home `own`.
    pub(super) fn before_door_of(&self, t: usize, own: Option<usize>) -> bool {
        if !self.on_grid {
            return false;
        }
        let (x, y) = self.map.grid.place(t);
        WAYS_OUT.iter().enumerate().any(|(way, (dx, dy))| {
            let Some(n) = self.map.grid.tile(x - dx, y - dy) else { return false };
            let home = self.home_on(n).filter(|&h| Some(h) != own && Some(h) != self.home_on(t));
            let site = self.site_on(n).filter(|&s| Some(s) != self.site_on(t));
            home.is_some_and(|h| self.homes.way[h] as usize == way)
                || site.is_some_and(|s| {
                    self.sites.way[s] as usize == way && SIZES[self.sites.what[s] as usize].door
                })
        })
    }

    /// Does somebody work the ground of tile t?
    pub fn is_field(&self, t: usize) -> bool {
        self.tiles.tilled[t] > WORKED
    }

    /// Why this building cannot take tile t, whatever is around it. `own` is the home that is to grow.
    pub fn why_not(&self, what: usize, t: usize, own: Option<usize>) -> Why {
        let kind = self.map.kind[t];
        if self.home_on(t).is_some_and(|h| Some(h) != own) {
            Why::Home
        } else if self.site_on(t).is_some() {
            Why::Building
        } else if self.work_on(t).is_some() {
            Why::Wall
        } else if self.on_track(t) && what != A_WALL {
            Why::Lane
        } else if self.before_door_of(t, own) {
            Why::Doorway
        } else if !self.map.floored(t) && (kind == SEA || kind == FRESH && what != A_WALL) {
            Why::Water
        } else if kind == SNOW && what != A_WALL {
            Why::Snow
        } else if self.set.has(EARTHWORKS) && self.firm(t) < SIZES[what].firm {
            Why::Soft
        } else if self.tiles.grave[t] || self.tiles.rest[t] {
            Why::Resting
        } else if self.on_grid && what != A_WALL && self.is_field(t) && !(self.on_plan && own.is_some()) {
            Why::Field
        } else if what > A_HOUSE && self.tiles.fire[t] > 0 {
            Why::Fire
        } else if own.is_none() {
            self.off_plan(what, t)
        } else {
            Why::Free
        }
    }

    /// Is there something on tile t that would be out of reach once a building stood over it?
    pub(super) fn litters(&self, t: usize) -> bool {
        let tiles = &self.tiles;
        let heaps = tiles.heap_wood[t] + tiles.heap_stone[t] + tiles.heap_ore[t] + tiles.heap_earth[t];
        tiles.pile_look[t] >= 0 || tiles.pit_look[t] >= 0 || tiles.arms[t] >= 0 || heaps > 0.0
    }

    /// Can this building stand on these squares? If not, why, and on which tile that is. `own` is the home that grows
    /// into them.
    pub fn fits_on(&self, what: usize, plot: Plot, own: Option<usize>) -> Result<(), (Why, usize)> {
        self.loads_for(what, plot, own, 0).map(|_| ())
    }

    /// The same where up to so many loads of earth may be moved to make the squares level, with the one that a home
    /// stands on already. Returns how many it takes.
    pub(super) fn loads_for(&self, what: usize, plot: Plot, own: Option<usize>, most: i32) -> Result<i32, (Why, usize)> {
        let grid = self.map.grid;
        if what == A_CENTER && self.has_centers && plot.way % 2 == 1 {
            return Err((Why::Lane, grid.tile(plot.x, plot.y).unwrap_or(0))); // its door looks along y
        }
        let heart = own.map(|h| self.homes.tile[h] as usize);
        let heart = heart.or_else(|| grid.tile(plot.heart().0, plot.heart().1));
        let ends = |(x, y): (i32, i32)| {
            let (x, y) = (x.clamp(0, grid.w as i32 - 1), y.clamp(0, grid.h as i32 - 1));
            (Why::Edge, grid.tile(x, y).unwrap())
        };
        let mut level = own.filter(|_| most > 0).map(|h| self.map.lies(self.homes.tile[h] as usize));
        let mut loads = 0;
        for s in plot.squares() {
            let t = grid.tile(s.0, s.1).ok_or_else(|| ends(s))?;
            let why = self.why_not(what, t, own);
            if why != Why::Free {
                return Err((why, t));
            }
            let level = *level.get_or_insert(self.map.lies(t));
            if level != self.map.lies(t) {
                loads += self.off_level(t, level).filter(|_| most > 0).ok_or((Why::Steep, t))?.abs();
                if loads > most {
                    return Err((Why::Steep, t));
                }
            }
            if Some(t) != heart && self.tiles.fire[t] > 0 {
                return Err((Why::Fire, t));
            }
            if Some(t) != heart && self.litters(t) {
                return Err((Why::Things, t));
            }
        }
        if !self.on_grid {
            return Ok(loads);
        }
        if SIZES[what].door {
            for s in plot.front() {
                let t = grid.tile(s.0, s.1).ok_or_else(|| ends(s))?;
                let taken = self.home_on(t).is_some_and(|h| Some(h) != own)
                    || self.site_on(t).is_some()
                    || self.work_on(t).is_some();
                let step = (self.map.lies(t) - level.unwrap()).abs();
                if taken || step > MAX_STEP || self.map.kind[t] <= FRESH && !self.map.floored(t) {
                    return Err((Why::ShutIn, t));
                }
            }
        }
        self.keeps_from_fire(what, plot, own)?;
        if what == A_MILL && !self.beside_a_stream(plot) {
            return Err((Why::NoRiver, heart.unwrap()));
        }
        Ok(loads)
    }

    /// What burns keeps its distance from roofs, and roofs from that.
    fn keeps_from_fire(&self, what: usize, plot: Plot, own: Option<usize>) -> Result<(), (Why, usize)> {
        let apart = SIZES[what].apart;
        if apart > 0 {
            for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0 && Some(h) != own) {
                if plot.apart(self.plot_of(h)) < apart {
                    return Err((Why::Roof, self.homes.tile[h] as usize));
                }
            }
        }
        if what == A_WALL || what == A_FIELD {
            return Ok(());
        }
        for h in (0..self.homes.len()).filter(|&h| self.homes.what[h] > 0 && self.homes.strength[h] > 0.0 && Some(h) != own) {
            if plot.apart(self.plot_of(h)) < SIZES[self.homes.what[h] as usize].apart {
                return Err((Why::Roof, self.homes.tile[h] as usize));
            }
        }
        for s in (0..self.sites.len()).filter(|&s| self.sites.wide[s] > 0) {
            let theirs = SIZES[self.sites.what[s] as usize].apart;
            if plot.apart(self.plot_of_site(s)) < theirs.max(apart) {
                return Err((Why::Roof, self.sites.corner[s] as usize));
            }
        }
        Ok(())
    }

    pub fn beside_a_stream(&self, plot: Plot) -> bool {
        let runs = |t: usize| self.map.flowx[t] != 0.0 || self.map.flowy[t] != 0.0;
        self.tiles_of(plot).any(|t| {
            let mut found = false;
            self.map.grid.sides(t, |n| found |= self.map.kind[n] == FRESH && runs(n));
            found
        })
    }

    /// Does a family that i does not live with hold tile t?
    pub(super) fn others_hold(&self, i: usize, t: usize) -> bool {
        let holder = self.holds_at(t).iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap();
        holder.how >= HOLDS && !self.is_ours(i, holder.family)
    }

    /// Could a home be begun on tile t, with its door on any side? This is asked of every place that a mind weighs.
    pub fn could_found(&self, t: usize) -> bool {
        if self.why_not(A_WINDBREAK, t, None) != Why::Free {
            return false;
        }
        !self.on_grid || (0..4).any(|way| self.fits_on(A_WINDBREAK, self.plot_around(A_WINDBREAK, t, way), None).is_ok())
    }

    /// The plot of a building whose heart is on tile t.
    pub fn plot_around(&self, what: usize, t: usize, way: u8) -> Plot {
        let (x, y) = self.map.grid.place(t);
        let plot = Plot::new((x, y), self.sizes[what], way);
        let (hx, hy) = plot.heart();
        Plot { x: 2 * x - hx, y: 2 * y - hy, ..plot }
    }

    /// The homes and buildings close enough to line up with.
    fn neighbours(&self, t: usize) -> Vec<Plot> {
        let (x, y) = self.map.grid.place(t);
        let here = Plot { x, y, wide: 1, deep: 1, way: 0 };
        let homes = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0).map(|h| self.plot_of(h));
        let sites = (0..self.sites.len()).filter(|&s| self.sites.wide[s] > 0).map(|s| self.plot_of_site(s));
        homes.chain(sites).filter(|p| p.apart(here) <= LINES_UP).collect()
    }

    /// How much worse than on the very spot that was chosen a building stands on this plot, in tiles. `i` is
    /// whoever builds it.
    fn cost_of(&self, what: usize, plot: Plot, near: &[Plot], i: Option<usize>) -> f64 {
        let mut cost = 0.0;
        // The best neighbour counts, and a second one a little.
        let mut lines: Vec<f64> = near.iter().map(|&other| plot.lines_up(other)).collect();
        lines.sort_by(|a, b| b.total_cmp(a));
        cost -= IN_LINE * lines.first().map_or(0.0, |&v| v.max(0.0));
        cost -= 0.2 * IN_LINE * lines.get(1).map_or(0.0, |&v| v.max(0.0));
        cost -= IN_LINE * lines.last().map_or(0.0, |&v| v.min(0.0));
        let (mut plants, mut theirs) = (0.0, false);
        for t in self.tiles_of(plot) {
            plants += (self.tiles.plant_at[t] >= 0) as u8 as f64;
            let holder = self.holds_at(t).iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap();
            theirs |= holder.how >= HOLDS && i.is_some_and(|i| !self.is_ours(i, holder.family));
        }
        cost += ON_A_PLANT * plants + if theirs { ON_THEIR_LAND } else { 0.0 };
        let level = |t: usize| self.map.level[t] as f64;
        let home = self.map.grid.tile(plot.x, plot.y).unwrap();
        let (mut falls, mut worn, mut beds, mut n) = (0.0, 0.0, 0.0, 0.0);
        for (x, y) in plot.front() {
            let Some(t) = self.map.grid.tile(x, y) else { continue };
            falls += (level(home) - level(t)).clamp(-1.0, 1.0);
            worn += self.tiles.worn[t].min(1.0);
            beds += self.is_field(t) as u8 as f64;
            n += 1.0;
        }
        if SIZES[what].door && n > 0.0 {
            cost += (ON_A_PLANT * beds - OUTLOOK * (falls + worn)) / n;
        }
        if what < A_HOUSE && !self.grows_out(A_HOUSE, plot, None) {
            cost += NO_ROOM_LATER;
        }
        cost
    }

    /// The best way to fit this building in at most `within` tiles from t: lined up with what stands there, with
    /// its door free. `i` is whoever builds it. None if it fits nowhere there.
    pub fn best_plot(&self, what: usize, t: usize, within: i32, i: Option<usize>) -> Option<Plot> {
        let (tx, ty) = self.map.grid.place(t);
        let near = self.neighbours(t);
        // Whoever has no wood needs the trees that stand on the spot.
        let trees = i.is_some_and(|i| !self.has_wood(i, 1e-3)) && self.map.wood_at(t);
        let mut best: Option<(f64, Plot)> = None;
        for way in 0..4 {
            let shape = Plot::new((0, 0), self.sizes[what], way);
            for y in ty - within - shape.deep + 1..=ty + within {
                for x in tx - within - shape.wide + 1..=tx + within {
                    let plot = Plot { x, y, ..shape };
                    let far = plot.apart(Plot { x: tx, y: ty, wide: 1, deep: 1, way: 0 });
                    let far = if plot.covers((tx, ty)) { 0 } else { far + 1 };
                    if best.is_some_and(|b| far as f64 - 1.3 * IN_LINE - 2.0 * OUTLOOK - AT_A_FIRE >= b.0)
                        || self.fits_on(what, plot, None).is_err()
                    {
                        continue;
                    }
                    let (hx, hy) = plot.heart();
                    let stands = self.map.grid.tile(hx, hy).unwrap();
                    let bare = if trees && !self.map.wood_at(stands) { 1.0 } else { 0.0 };
                    // A fire that burns there already is worth a home around it.
                    let warm = if what <= A_HOUSE && self.tiles.fire[stands] > 0 { AT_A_FIRE } else { 0.0 };
                    let cost = far as f64 + bare - warm + self.cost_of(what, plot, &near, i);
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, plot));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The best of the four ways to put a building so that its heart is on tile t.
    pub(super) fn best_around(&self, what: usize, t: usize) -> Option<Plot> {
        let near = self.neighbours(t);
        let ways = (0..4).map(|way| self.plot_around(what, t, way));
        let free = ways.filter(|&plot| self.fits_on(what, plot, None).is_ok());
        let costs = free.map(|plot| (self.cost_of(what, plot, &near, None), plot));
        costs.min_by(|a, b| a.0.total_cmp(&b.0)).map(|c| c.1)
    }

    /// Which way the ground falls away most around tile t.
    pub(super) fn downhill(&self, t: usize) -> u8 {
        let (x, y) = self.map.grid.place(t);
        let level = |(dx, dy): (i32, i32), k: i32| {
            let n = self.map.grid.tile(x + k * dx, y + k * dy).unwrap_or(t);
            self.map.level[n] as i32
        };
        let falls = |way: u8| level(WAYS_OUT[way as usize], -1) - level(WAYS_OUT[way as usize], 1);
        (0..4).rev().max_by_key(|&way| falls(way)).unwrap()
    }

    /// The tile on which somebody who wants a home about here begins it.
    pub fn home_place(&self, i: usize, t: usize) -> usize {
        if !self.on_grid || self.home_on(t).is_some() {
            return t;
        }
        if let Some(begun) = self.begun_home(i, t) {
            return begun;
        }
        let lot = if self.on_plan { self.best_lot(Some(i), t) } else { None };
        let plot = lot.or_else(|| self.best_plot(A_WINDBREAK, t, FITS_WITHIN, Some(i)));
        plot.and_then(|p| self.map.grid.tile(p.heart().0, p.heart().1)).unwrap_or(t)
    }

    /// And the tile for the next piece of a wall: where it goes on with a piece that stands there, rather than
    /// beside it or across a corner from it.
    /// Does tile t belong to a block of ground that somebody works, bare and still to be dug?
    pub fn joins_field(&self, t: usize) -> bool {
        self.on_grid
            && self.tiles.tilled[t] < DUG
            && self.vacant(t)
            && self.carries_plant(t)
            && self.map.kind[t] > FRESH
            && self.may_till(t)
            && !self.among_graves(t)
            && (self.opens_field(t) || self.fields_around(t).into_iter().any(|n| n != t && self.is_field(n) && self.map.lies(n) == self.map.lies(t)))
    }

    /// A bare square of the same field as t that has been dug and has no plant yet, or else tile n.
    pub(super) fn loose_beside(&self, t: usize, n: usize) -> usize {
        if !self.on_grid {
            return n;
        }
        self.fields_around(t).into_iter().find(|&m| m != t && self.is_field(m) && self.vacant(m)).unwrap_or(n)
    }

    /// The squares that lie in one block with tile t, if fields take several.
    pub(super) fn block_of_field(&self, t: usize) -> impl Iterator<Item = usize> + '_ {
        let [wide, deep] = self.sizes[A_FIELD].map(|n| n as i32);
        let (x, y) = self.map.grid.place(t);
        let field = self.field_number(t);
        // On the plan a field lies within its quarter, and in a lane there is none.
        let (left, top) = if self.on_plan { (x.div_euclid(BLOCK_WIDE) * BLOCK_WIDE + 1, y.div_euclid(BLOCK_DEEP) * BLOCK_DEEP + 1) } else { (0, 0) };
        let (x0, y0) = (left + field.0 * wide, top + field.1 * deep);
        let alone = self.in_lane(t);
        let all = (0..deep).flat_map(move |b| (0..wide).map(move |a| (x0 + a, y0 + b)));
        all.filter_map(|(x, y)| self.map.grid.tile(x, y)).filter(move |&n| if alone { n == t } else { !self.in_lane(n) })
    }

    /// The next square of the field on tile t: one to sow, for whoever has seed left, or one to dig.
    pub fn next_in_field(&self, i: usize, t: usize) -> Option<usize> {
        if !self.on_grid || !self.is_field(t) {
            return None;
        }
        let seed = self.in_hands(i).is_some_and(|f| f.look < MEAT && f.amount >= 2.0 * SEEDLING);
        let (x, y) = self.map.grid.place(t);
        let sows = |n: usize| seed && self.map.lies(n) == self.map.lies(t) && self.map.kind[n] > FRESH && self.vacant(n) && self.carries_plant(n);
        let grows = |n: usize| self.tiles.plant_at[n] >= 0 && self.tiles.tilled[n] < DUG && self.map.lies(n) == self.map.lies(t) && self.keeps_bed(n);
        let field = self.field_number(t);
        self.fields_around(t).into_iter().filter(|&n| n != t && (grows(n) || sows(n) || self.joins_field(n))).min_by_key(|&n| {
            let (u, v) = self.map.grid.place(n);
            (self.field_number(n) != field, (u - x).abs() + (v - y).abs())
        })
    }

    /// Where somebody sows who would sow on tile t: there, or on the free square next to it that fits a field better.
    /// Fields fill up blocks of their size, that lie side by side all over the island.
    pub fn field_place(&self, t: usize) -> usize {
        let t = if self.on_plan { self.best_bed(t) } else { t };
        if !self.on_grid || self.tiles.plant_at[t] >= 0 || self.on_plan && self.joins_field(t) || !self.keeps_bed(t) {
            return t;
        }
        let (x, y) = self.map.grid.place(t);
        let mut best = (f64::INFINITY, t);
        for a in 0..AROUND {
            let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
            let Some(n) = self.map.grid.tile(nx, ny) else { continue };
            let level = self.map.lies(n) == self.map.lies(t) && self.map.kind[n] > FRESH;
            if a > 0 && !(level && self.vacant(n) && self.carries_plant(n)) {
                continue;
            }
            let mut cost = if a == 0 { 0.0 } else { 0.5 };
            cost += if self.may_till(n) { 0.0 } else { 9.0 };
            for b in 1..AROUND {
                let (mx, my) = (nx + STEP_X[b], ny + STEP_Y[b]);
                if let Some(m) = self.map.grid.tile(mx, my).filter(|&m| self.is_field(m)) {
                    let side = STEP_X[b] == 0 || STEP_Y[b] == 0;
                    cost -= if side { 0.5 } else { 0.1 } + if self.field_number(n) == self.field_number(m) { 0.4 } else { 0.0 };
                }
            }
            if cost < best.0 {
                best = (cost, n);
            }
        }
        best.1
    }

    /// Where a fence goes that i would put around the plant on tile t: there, or around the one of its field that
    /// lies next to another fence.
    fn fence_place(&self, i: usize, t: usize) -> usize {
        let fenced = |n: usize| {
            let mut any = false;
            self.map.grid.sides(n, |m| any |= self.work_on(m).is_some_and(|k| self.works.gate[k]));
            any
        };
        let others = || self.block_of_field(t).filter(|&n| self.tiles.plant_at[n] >= 0 && self.may_raise(i, n));
        if fenced(t) { t } else { others().find(|&n| self.work_on(n).is_none() && fenced(n)).unwrap_or(t) }
    }

    /// Where a load goes that i would set down as a wall on tile t. A piece that stands there grows. Else it
    /// goes on with a wall near by, in one line if it can, or begins one around the yard of a home.
    pub fn wall_place(&self, i: usize, t: usize) -> usize {
        if let Some(n) = self.ring_piece(i, t) {
            return n;
        }
        if !self.on_grid || self.work_on(t).is_some() {
            return t;
        }
        let grid = self.map.grid;
        let (x, y) = grid.place(t);
        if self.tiles.plant_at[t] >= 0 {
            return self.fence_place(i, t);
        }
        if let Some(n) = self.on_plan.then(|| self.wall_at_edge(i, t)).flatten() {
            return n;
        }
        let wall = |x: i32, y: i32| grid.tile(x, y).is_some_and(|n| self.work_on(n).is_some_and(|k| !self.works.gate[k]));
        let yards: Vec<Plot> = self.neighbours(t).into_iter().map(Plot::yard).collect();
        let mut best = (f64::INFINITY, t);
        for dy in -JOINS_WITHIN..=JOINS_WITHIN {
            for dx in -JOINS_WITHIN..=JOINS_WITHIN {
                let (nx, ny) = (x + dx, y + dy);
                let Some(n) = grid.tile(nx, ny) else { continue };
                let mut cost = FAR_TO_JOIN * dx.abs().max(dy.abs()) as f64;
                if cost - JOINS - GOES_ON - AROUND_A_YARD >= best.0 || self.work_on(n).is_some() || self.tiles.plant_at[n] >= 0 || !self.may_raise(i, n) || self.off_plan(A_WALL, n) != Why::Free {
                    continue;
                }
                let sides = WAYS_OUT.map(|(dx, dy)| wall(nx + dx, ny + dy));
                // One side goes on with a wall and two close a gap. More make a heap.
                if (1..=2).contains(&sides.iter().filter(|&&s| s).count()) {
                    cost -= JOINS;
                    let on = |k: usize| sides[k] && wall(nx + 2 * WAYS_OUT[k].0, ny + 2 * WAYS_OUT[k].1);
                    cost -= if (0..4).any(on) { GOES_ON } else { 0.0 };
                }
                cost -= if yards.iter().any(|yard| yard.on_edge((nx, ny))) { AROUND_A_YARD } else { 0.0 };
                if cost < best.0 {
                    best = (cost, n);
                }
            }
        }
        best.1
    }

    /// The squares that a building on `plot` would take as something larger: with its door where it is if that can be,
    /// else moved, and at worst turned. `most`: loads of earth that may be moved for it; the fewer the better.
    pub(super) fn grown_plot(&self, what: usize, plot: Plot, own: Option<usize>, most: i32) -> Option<Plot> {
        let [across, deep] = self.sizes[what].map(|v| v as i32);
        let (wide, deep_) = if plot.way % 2 == 0 { (across, deep) } else { (deep, across) };
        if plot.wide >= wide && plot.deep >= deep_ {
            return Some(plot);
        }
        let mut best: Option<(i32, Plot)> = None;
        let lot = self.lot_of(plot).filter(|_| what <= A_HOUSE);
        for turn in 0..4u8 {
            let way = (plot.way + turn) % 4;
            let shape = Plot::new((0, 0), self.sizes[what], way);
            // One that is larger than this in one direction keeps that.
            let (wide, deep) = (shape.wide.max(plot.wide), shape.deep.max(plot.deep));
            for y in plot.y + plot.deep - deep..=plot.y {
                for x in plot.x + plot.wide - wide..=plot.x {
                    let new = Plot { x, y, wide, deep, way };
                    if lot.is_some_and(|lot| way != lot.way || !new.squares().all(|s| lot.covers(s))) {
                        continue;
                    }
                    let moved = if turn == 0 { (new.line() - plot.line()).abs() } else { 10 };
                    if best.is_some_and(|b| moved >= b.0) {
                        continue;
                    }
                    let Ok(loads) = self.loads_for(what, new, own, most) else { continue };
                    if best.is_none_or(|b| moved + 100 * loads < b.0) {
                        best = Some((moved + 100 * loads, new));
                    }
                }
            }
            if best.is_some() && most == 0 {
                break;
            }
        }
        best.map(|b| b.1)
    }

    fn grows_out(&self, what: usize, plot: Plot, own: Option<usize>) -> bool {
        self.grown_plot(what, plot, own, 0).is_some()
    }

    /// The strongest home that can stand where h does: by how firm its squares are, and by the squares that are free
    /// around it.
    pub fn could_be(&self, h: usize) -> f64 {
        if self.homes.what[h] > 0 {
            return HOUSE;
        }
        let most = self.borne(h);
        if most <= WINDBREAK {
            return most;
        }
        let plot = self.plot_of(h);
        if most > SOUND_HUT && self.house_plan(h).is_some() {
            HOUSE
        } else if self.grows_out(A_HUT, plot, Some(h)) {
            SOUND_HUT
        } else {
            WINDBREAK
        }
    }

    /// What whoever lives in h can hope to make of it. Without the grid nobody knew when the ground sets an end to it.
    pub fn at_best(&self, h: usize) -> f64 {
        if self.on_grid {
            self.could_be(h)
        } else {
            HOUSE
        }
    }

    /// The strongest home that the ground under h carries.
    pub fn borne(&self, h: usize) -> f64 {
        self.tiles_of(self.plot_of(h)).map(|t| self.carries_home(t)).fold(HOUSE, f64::min)
    }

    /// Home h takes the squares that it needs as this kind of home. False if they are not free.
    pub(super) fn spread_out(&mut self, h: usize, what: usize) -> bool {
        let old = self.plot_of(h);
        let Some(new) = self.grown_plot(what, old, Some(h), 0) else { return false };
        if new != old {
            self.cover(h, new);
        }
        true
    }

    /// Home h stands on these squares from now on, and on no others.
    pub(super) fn cover(&mut self, h: usize, plot: Plot) {
        self.uncover(h);
        let heart = self.homes.tile[h];
        let corner = self.map.grid.tile(plot.x, plot.y).unwrap();
        let homes = &mut self.homes;
        (homes.corner[h], homes.way[h]) = (corner as u32, plot.way);
        (homes.wide[h], homes.deep[h]) = (plot.wide as u8, plot.deep as u8);
        for t in self.tiles_of(plot).collect::<Vec<_>>() {
            self.stand_on(h, t, heart as usize);
        }
    }

    /// Home h, with its heart there, stands on tile t as well.
    pub(super) fn stand_on(&mut self, h: usize, t: usize, heart: usize) {
        self.tiles.home[t] = h as i32;
        self.clear_post(t);
        if t != heart {
            self.tiles.heart[t] = heart as i32;
            self.set_trees(t, 0.0);
        }
        self.takes_quarter(t, HOMES_HERE);
        if self.on_plan {
            // A home may grow over its garden.
            self.tiles.tilled[t] = 0.0;
        }
        if self.on_grid && self.tiles.plant_at[t] >= 0 {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        self.mark(t);
    }

    /// The squares of home h are free again.
    pub(super) fn uncover(&mut self, h: usize) {
        for t in self.tiles_of(self.plot_of(h)).collect::<Vec<_>>() {
            if self.tiles.home[t] == h as i32 {
                (self.tiles.home[t], self.tiles.heart[t]) = (-1, -1);
                self.mark(t);
            }
        }
    }

    /// A house that has come down to a hut gives back the squares that a hut does not take.
    pub(super) fn draw_in(&mut self, h: usize) {
        let plot = self.plot_of(h);
        let kind = home_kind(self.homes.strength[h]);
        let shape = Plot::new((0, 0), self.sizes[kind], plot.way);
        if plot.wide <= shape.wide && plot.deep <= shape.deep {
            return;
        }
        let (hx, hy) = self.map.grid.place(self.homes.tile[h] as usize);
        let (wide, deep) = (shape.wide.min(plot.wide), shape.deep.min(plot.deep));
        // As close to the old door as the heart allows.
        let near = |at: i32, long: i32, heart: i32, short: i32, end: bool| {
            let (low, high) = ((heart - short + 1).max(at), heart.min(at + long - short));
            if end { high } else { low }
        };
        let x = near(plot.x, plot.wide, hx, wide, plot.way == 1);
        let y = near(plot.y, plot.deep, hy, deep, plot.way == 0);
        self.cover(h, Plot { x, y, wide, deep, way: plot.way });
    }

    /// Somebody who watches puts a building here, by its number in SIZES, wherever the rules allow it: on these
    /// squares and no others. Homes stand open to whoever comes first, and what is only planned is a picture of
    /// itself.
    pub fn put_up(&mut self, what: usize, plot: Plot) -> Result<(), (Why, usize)> {
        self.fits_on(what, plot, None)?;
        let tiles: Vec<usize> = self.tiles_of(plot).collect();
        match what {
            A_WINDBREAK..=A_HOUSE => {
                let (hx, hy) = plot.heart();
                let t = self.map.grid.tile(hx, hy).unwrap();
                let strength = [WINDBREAK, SOUND_HUT, HOUSE][what];
                self.set_trees(t, 0.0);
                let h = self.found_home(t);
                self.homes.strength[h] = strength;
                self.cover(h, plot);
                self.homes.door[h] = self.sound_door(h);
                self.homes.timber[h] = if what == A_HOUSE { HOUSE_LOADS } else { 0.0 };
                self.mark(t);
            }
            A_WALL | A_TOWER => {
                for t in tiles {
                    self.set_trees(t, 0.0);
                    self.pile_up(t, 0.0, if what == A_TOWER { MOST_LOADS } else { 2.0 }, false, None);
                }
            }
            A_FIELD => {
                for t in tiles {
                    self.set_trees(t, 0.0);
                    self.tiles.tilled[t] = 1.0;
                }
            }
            A_CENTER if self.has_centers => self.put_up_center(plot)?,
            _ if self.has_cores && core_number(what).is_some_and(|k| k < ALONE) => {
                let k = core_number(what).unwrap();
                let h = self.found_core(k, plot);
                [self.homes.timber[h], self.homes.rock[h]] = self.loads_of(k);
                self.finish_core(h, -1);
            }
            _ => {
                let empty = (0..self.sites.len()).find(|&s| self.sites.wide[s] == 0);
                let s = empty.unwrap_or_else(|| self.sites.push());
                (self.sites.what[s], self.sites.corner[s]) = (what as u8, tiles[0] as u32);
                (self.sites.wide[s], self.sites.deep[s]) = (plot.wide as u8, plot.deep as u8);
                self.sites.way[s] = plot.way;
                for t in tiles {
                    self.tiles.site[t] = s as i32;
                    self.clear_post(t);
                    self.set_trees(t, 0.0);
                    if self.tiles.plant_at[t] >= 0 {
                        self.uproot(self.tiles.plant_at[t] as usize);
                    }
                    if !SIZES[what].open {
                        self.way_changed(t);
                    }
                }
            }
        }
        Ok(())
    }

    /// Takes the planned building on tile t away again. False if there is none.
    pub(super) fn take_down(&mut self, t: usize) -> bool {
        let Some(s) = self.site_on(t) else { return false };
        let open = SIZES[self.sites.what[s] as usize].open;
        for t in self.tiles_of(self.plot_of_site(s)).collect::<Vec<_>>() {
            self.tiles.site[t] = -1;
            if !open {
                self.way_changed(t);
            }
        }
        self.sites.clear(s);
        true
    }

    /// From now on this building takes so many squares. What stands already keeps its size.
    pub fn set_size(&mut self, what: usize, size: [u8; 2]) -> bool {
        let good = what < BUILDINGS && size.iter().all(|n| (1..=LONGEST).contains(n));
        if good {
            self.sizes[what] = size;
        }
        good
    }

    /// This building around tile t: with its door that way, or with 4 the best of the four ways, or if none is
    /// free the way that the ground falls.
    pub fn plot_for(&self, what: usize, t: usize, way: u8) -> Plot {
        if way < 4 {
            return self.plot_around(what, t, way);
        }
        self.best_around(what, t).unwrap_or_else(|| self.plot_around(what, t, self.downhill(t)))
    }

    /// For somebody who watches: what each square of the island is to this building. In one number, from its lowest bit
    /// on: five bits for why the square itself won't do, one for whether the whole building fits around it, and
    /// sixteen for its soft patches.
    pub fn squares_for(&self, what: usize, way: u8) -> Vec<f32> {
        let ways = if way < 4 { way..way + 1 } else { 0..4 };
        let one = |t: usize| {
            let why = match self.why_not(what, t, None) {
                Why::Free if self.tiles.fire[t] > 0 => Why::Fire,
                why => why,
            };
            let fits = || ways.clone().any(|way| self.fits_on(what, self.plot_around(what, t, way), None).is_ok());
            let fits = why == Why::Free && fits();
            (why as u32 | (fits as u32) << 5 | (self.soft_patches(t) as u32) << 6) as f32
        };
        (0..self.map.kind.len()).map(one).collect()
    }

    /// For somebody who watches: whether this building fits around tile t. Why not or 0, the tile that is to blame, how
    /// many of its patches are firm and how many should be, which family holds the ground or -1, then the
    /// plot: x, y, squares along x and y, and the way of its door.
    pub fn judge(&self, what: usize, t: usize, way: u8) -> Vec<f32> {
        let plot = self.plot_for(what, t, way);
        let (why, to_blame) = self.fits_on(what, plot, None).err().unwrap_or((Why::Free, t));
        let held = self.holds_at(t).iter().max_by(|a, b| a.how.total_cmp(&b.how)).filter(|h| h.how >= HOLDS);
        let told = [why as u8 as f32, to_blame as f32, self.firm(to_blame) as f32, SIZES[what].firm as f32];
        let lies = [plot.x, plot.y, plot.wide, plot.deep, plot.way as i32].map(|v| v as f32);
        [&told[..], &[held.map_or(-1.0, |h| h.family as f32)], &lies].concat()
    }
}
