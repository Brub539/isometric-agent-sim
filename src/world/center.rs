//! The center of a village (constants/center.rs): a hall where people ask for work, and around it the parts that the
//! village adds one by one. It stands in the table of homes like the other core buildings, in a row of its own, and
//! what it is made of stands in `World::centers`. How many homes the village may have hangs on how much of it stands.
//! Without one people live in a camp: they may have a few homes, and word of work goes around by mouth.
//!
//! Nobody is told to build it. The planner offers the work, and whoever has a hand free takes it, as with a granary.

use super::squares::{Plot, Why};
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// One part of a center: which of PARTS_OF_CENTER, and where: the bay along x, the bay along y, and the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub kind: u8,
    pub at: [i8; 3],
    pub done: bool,
    /// OF_WOOD, TO_STONE or OF_STONE: whether its walls are made of stone, or are being changed to that.
    pub made: u8,
    /// When it was begun, and when it was finished.
    pub since: i32,
}

/// The center of one village: the ground that is kept for it, and what of it has been built.
#[derive(Clone, Debug)]
pub struct Center {
    /// The number of the village.
    pub of: i32,
    /// The first square of its quarter, and which way the door of the hall looks.
    pub corner: (i32, i32),
    pub way: u8,
    /// Bays that can be built on, a bit for each, and the first bay along x of the hall.
    pub usable: u8,
    pub hall: i8,
    /// The tile in the middle of the hall, on which everything lies that is in the center.
    pub tile: u32,
    /// In the order in which they were begun: the hall first.
    pub parts: Vec<Part>,
    /// The bay and floor of the part in which the core of the village lies, once a hall has stood: what makes it a
    /// village of its own. Nobody can take it yet.
    pub core: Option<[i8; 3]>,
}

const fn bit(x: i8, y: i8) -> u8 {
    1 << (y as i32 * BAYS[0] + x as i32)
}

impl Center {
    /// The row of bays at the door.
    fn front(&self) -> i8 {
        if self.way == 0 {
            BAYS[1] as i8 - 1
        } else {
            0
        }
    }

    fn plot(&self) -> Plot {
        let (x, y) = self.corner;
        Plot { x, y, wide: BAYS[0] * BAY, deep: BAYS[1] * BAY, way: self.way }
    }

    /// The bays that a part takes, each with its floor.
    fn bays_of(part: &Part) -> impl Iterator<Item = [i8; 3]> {
        let [x, y, floor] = part.at;
        (0..PARTS_OF_CENTER[part.kind as usize].bays).map(move |k| [x + k, y, floor])
    }

    /// The squares that a part takes on the ground. One above the ground or below it takes none.
    pub fn ground_of(&self, part: &Part) -> impl Iterator<Item = (i32, i32)> {
        let (x, y) = self.corner;
        Self::bays_of(part).filter(|b| b[2] == 0).flat_map(move |[a, b, _]| {
            let (x, y) = (x + a as i32 * BAY, y + b as i32 * BAY);
            (0..BAY).flat_map(move |v| (0..BAY).map(move |u| (x + u, y + v)))
        })
    }

    /// Those that stand.
    pub fn stands(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|p| p.done)
    }

    pub fn has(&self, kind: u8) -> bool {
        self.stands().any(|p| p.kind == kind)
    }

    /// The part in which the core of the village lies: in the hall, if the room has gone.
    pub fn holds_core(&self) -> Option<&Part> {
        let at = self.core?;
        self.parts.iter().find(|p| p.at == at).or(self.parts.first())
    }

    /// The safest part that stands.
    fn safest(&self) -> Option<&Part> {
        self.stands().max_by_key(|p| PARTS_OF_CENTER[p.kind as usize].safe)
    }

    /// Which part lies over this square of the quarter on the ground floor.
    pub fn part_on(&self, (x, y): (i32, i32)) -> Option<&Part> {
        let (bx, by) =
            ((x - self.corner.0).div_euclid(BAY) as i8, (y - self.corner.1).div_euclid(BAY) as i8);
        self.parts.iter().find(|p| Self::bays_of(p).any(|b| b == [bx, by, 0]))
    }

    /// Where a part of this kind can join: on a free bay with a finished one beside it on the same floor, and above the
    /// ground with one under it, below the ground with one over it.
    fn places_for(&self, kind: u8) -> Vec<[i8; 3]> {
        let module = &PARTS_OF_CENTER[kind as usize];
        let all: Vec<[i8; 3]> = self.parts.iter().flat_map(Self::bays_of).collect();
        let standing: Vec<[i8; 3]> = self.stands().flat_map(Self::bays_of).collect();
        let bears: Vec<[i8; 3]> = self
            .stands()
            .filter(|p| !OPEN_ABOVE.contains(&p.kind))
            .flat_map(Self::bays_of)
            .collect();
        let mut out = vec![];
        for floor in module.floors[0]..=module.floors[1] {
            for (y, x) in (0..BAYS[1] as i8)
                .flat_map(|y| (0..=BAYS[0] as i8 - module.bays).map(move |x| (y, x)))
            {
                let mut takes = (0..module.bays).map(|k| [x + k, y, floor]);
                let free =
                    takes.clone().all(|b| !all.contains(&b) && self.usable & bit(b[0], b[1]) != 0);
                let beside = |b: [i8; 3]| {
                    [[-1, 0], [1, 0], [0, -1], [0, 1]]
                        .iter()
                        .any(|d| standing.contains(&[b[0] + d[0], b[1] + d[1], floor]))
                };
                let next = if floor > 0 { &bears } else { &standing };
                let rests = |b: [i8; 3]| next.contains(&[b[0], b[1], floor - floor.signum()]);
                let joins = if floor == 0 { takes.any(beside) } else { takes.all(rests) };
                if free && joins {
                    out.push([x, y, floor]);
                }
            }
        }
        out
    }
}

impl World {
    /// The ground or the building of the center of village v.
    pub fn center(&self, v: usize) -> Option<&Center> {
        let number = self.villages.number[v];
        self.centers.iter().find(|c| c.of == number && number >= 0)
    }

    /// What the center is made of that stands in row h of the homes.
    pub fn center_at(&self, h: usize) -> Option<&Center> {
        self.centers.iter().find(|c| c.tile == self.homes.tile[h])
    }

    /// The row of the center of village v, if people can use it.
    pub fn hall_of(&self, v: usize) -> Option<usize> {
        self.core_of(v, THE_CENTER).filter(|&h| self.homes.sound[h])
    }

    /// The tile at which village v is run: its hall, or else its store.
    pub fn office_of(&self, v: usize) -> usize {
        self.hall_of(v).map_or(self.villages.tile[v], |h| self.homes.tile[h]) as usize
    }

    /// Is i where village v is run? In the hall that is anywhere under its roof.
    pub fn is_at_office(&self, i: usize, v: usize) -> bool {
        let t = self.office_of(v);
        let (x, y) = self.map.grid.centre(t);
        let under_it = self.hall_of(v).is_some() && self.heart(self.tile(i)) == t;
        under_it || (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= AT_WORK
    }

    /// Does water stand on the ground of the building in row h? What a center has not built on yet doesn't count: there
    /// may be a stream in its quarter.
    pub fn stands_in_water(&self, h: usize) -> bool {
        match self.center_at(h).filter(|_| self.homes.what[h] as usize == A_CENTER) {
            Some(c) => c
                .parts
                .iter()
                .flat_map(|p| c.ground_of(p))
                .filter_map(|(x, y)| self.map.grid.tile(x, y))
                .any(|t| self.swims(t)),
            None => self.tiles_of(self.plot_of(h)).any(|t| self.swims(t)),
        }
    }

    /// Do both tiles lie under the roof of one center?
    pub(super) fn in_one_center(&self, t: usize, u: usize) -> bool {
        let h = self.home_on(t);
        h.is_some() && h == self.home_on(u) && self.homes.what[h.unwrap()] as usize == A_CENTER
    }

    /// Does village v have a stewards' room, a storeroom, a workshop that stands?
    pub fn has_part(&self, v: usize, kind: u8) -> bool {
        self.has_centers
            && self.hall_of(v).and_then(|h| self.center_at(h)).is_some_and(|c| c.has(kind))
    }

    /// Can one look out from the building in row h: a watchtower, or a center with a tower?
    pub fn is_watched_from(&self, h: usize) -> bool {
        self.is_sound(h, 3)
            || self.is_sound(h, THE_CENTER) && self.center_at(h).is_some_and(|c| c.has(WATCH))
    }

    /// Does i stand up there? In a center only those do whose job it is, and not the stewards at their table.
    pub(super) fn is_up_there(&self, i: usize, h: usize) -> bool {
        let sent = || {
            self.agents.goal[i] == GUARD && self.job_of(i).is_some_and(|k| self.jobs.person[k] < 0)
        };
        self.is_watched_from(h) && (self.is_sound(h, 3) || sent())
    }

    /// The bed of i, who has no home, in the loft of its village, if that is near.
    pub fn bed_in_loft(&self, i: usize) -> Option<usize> {
        let v =
            self.village_of(i).filter(|&v| self.agents.home[i] < 0 && self.has_part(v, LOFT))?;
        let t = self.office_of(v);
        let (x, y) = self.map.grid.centre(t);
        ((x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= BED_WITHIN).then_some(t)
    }

    /// Share of the rot that a cellar keeps away from what lies on t, if that is the store of its village.
    pub(super) fn cellar_keeps(&self, t: usize) -> f64 {
        let v =
            self.home_on(t).and_then(|h| self.store_of(h)).filter(|&v| self.has_part(v, CELLAR));
        if v.is_some() {
            self.facts[CELLAR_KEEPS]
        } else {
            0.0
        }
    }

    // ---- How many homes ----

    /// How many homes village v may have.
    pub fn homes_allowed(&self, v: usize) -> usize {
        let free = self.facts[FREE_HOMES];
        let more = self.hall_of(v).and_then(|h| self.center_at(h)).map_or(0.0, |c| {
            let stone = |p: &Part| {
                if p.made == OF_STONE {
                    self.facts[STONE_HOMES] * PARTS_OF_CENTER[p.kind as usize].bays as f64
                } else {
                    0.0
                }
            };
            c.stands().map(|p| self.facts[PARTS_OF_CENTER[p.kind as usize].homes] + stone(p)).sum()
        });
        let ceiling = if self.places.earned { self.places.limits[OF_HOMES].most as usize } else { usize::MAX };
        ((free + more) as usize).min(ceiling)
    }

    /// Are there as many homes around tile t as its village may have?
    pub fn homes_are_enough(&self, t: usize) -> bool {
        if !self.has_centers {
            return false;
        }
        match self.governed_by(t) {
            Some(v) => self.places.homes_of.get(v).is_some_and(|&n| n >= self.homes_allowed(v)),
            None => false, // where there is no village yet only the size of the place counts
        }
    }

    /// The village that a home on tile t counts for: that of most of those who live around it, or else the nearest.
    pub(super) fn governed_by(&self, t: usize) -> Option<usize> {
        let there = self
            .places
            .village_at(t)
            .filter(|&v| self.villages.number.get(v).is_some_and(|&n| n >= 0));
        there.or_else(|| self.village_by(t))
    }

    /// The village whose store is nearest to tile t, if that is near.
    fn village_by(&self, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let far = |v: usize| {
            let (u, z) = self.map.grid.place(self.villages.tile[v] as usize);
            (x - u).abs().max((y - z).abs())
        };
        let all =
            (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).map(|v| (far(v), v));
        all.min().filter(|n| n.0 <= COUNTS_WITHIN).map(|n| n.1)
    }

    // ---- The ground that is kept for it ----

    /// Can this bay of a quarter be built on, and how high does it lie? All four squares on one level; a field there is
    /// given up.
    fn bay_lies(&self, corner: (i32, i32), x: i32, y: i32) -> Option<i32> {
        let mut level = None;
        for (a, b) in (0..BAY).flat_map(|b| (0..BAY).map(move |a| (a, b))) {
            let t = self.map.grid.tile(corner.0 + x * BAY + a, corner.1 + y * BAY + b)?;
            let lies = self.map.lies(t) as i32;
            let good = matches!(self.why_not(A_CENTER, t, None), Why::Free | Why::Field)
                && !self.litters(t)
                && !self.below.doors.iter().any(|d| d.tile as usize == t);
            if !good || *level.get_or_insert(lies) != lies {
                return None;
            }
        }
        level
    }

    /// How a center would lie on the quarter that begins on this square, and how many bays it would have.
    fn fit_center(&self, corner: (i32, i32), toward: i32) -> Option<(Center, u32)> {
        let lies: Vec<Option<i32>> = (0..BAYS[1])
            .flat_map(|y| (0..BAYS[0]).map(move |x| (x, y)))
            .map(|(x, y)| self.bay_lies(corner, x, y))
            .collect();
        let at = |x: i32, y: i32| lies[(y * BAYS[0] + x) as usize];
        let mut best: Option<(u32, Center)> = None;
        // The door looks to where the village is, if the ground allows it.
        for way in if toward > corner.1 { [0, 2] } else { [2, 0] } {
            let front = if way == 0 { BAYS[1] - 1 } else { 0 };
            for hall in 0..BAYS[0] - 1 {
                if at(hall, front).is_none() || at(hall, front) != at(hall + 1, front) {
                    continue;
                }
                // From the hall on each bay that can be reached over a step or none.
                let mut usable = bit(hall as i8, front as i8) | bit(hall as i8 + 1, front as i8);
                for _ in 0..BAYS[0] * BAYS[1] {
                    for (y, x) in (0..BAYS[1]).flat_map(|y| (0..BAYS[0]).map(move |x| (y, x))) {
                        let Some(own) = at(x, y) else { continue };
                        let joins = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(a, b)| {
                            let (u, z) = (x + a, y + b);
                            (0..BAYS[0]).contains(&u)
                                && (0..BAYS[1]).contains(&z)
                                && usable & bit(u as i8, z as i8) != 0
                                && at(u, z).is_some_and(|l| (l - own).abs() <= STEPS_BETWEEN)
                        });
                        usable |= if joins { bit(x as i8, y as i8) } else { 0 };
                    }
                }
                let bays = usable.count_ones();
                if best.as_ref().is_some_and(|b| b.0 >= bays) {
                    continue;
                }
                let heart = self
                    .map
                    .grid
                    .tile(corner.0 + hall * BAY + 1, corner.1 + front * BAY + (way == 2) as i32)
                    .unwrap();
                best = Some((
                    bays,
                    Center {
                        of: -1,
                        corner,
                        way,
                        usable,
                        hall: hall as i8,
                        tile: heart as u32,
                        parts: vec![],
                        core: None,
                    },
                ));
            }
        }
        best.map(|(bays, center)| (center, bays))
    }

    /// Village v sets a quarter near its store aside for its center, where it can grow as large as possible. What fields
    /// there are go wild.
    pub fn keep_ground_for_center(&mut self, v: usize) {
        if !self.has_centers || self.villages.number[v] < 0 || self.center(v).is_some() {
            return;
        }
        let (x, y) = self.map.grid.place(self.villages.tile[v] as usize);
        let mut best: Option<(f64, Center)> = None;
        let quarters =
            self.quarters_near(self.villages.tile[v] as usize, CENTER_WITHIN).collect::<Vec<_>>();
        for (far, q) in quarters {
            let corner = (q.0 * BLOCK_WIDE + 1, q.1 * BLOCK_DEEP + 1);
            let Some(what) = self.map.grid.tile(corner.0, corner.1).map(|t| self.meant_for(t))
            else {
                continue;
            };
            let more = match what {
                WILD => 0.0,
                FIELDS_HERE => ON_FIELDS,
                GREEN => ON_THE_GREEN,
                _ => continue,
            };
            if best.as_ref().is_some_and(|b| far as f64 + more >= b.0) {
                continue;
            }
            let Some((center, bays)) = self.fit_center(corner, y) else { continue };
            let middle = (corner.0 + 3 - x).abs().max((corner.1 + 2 - y).abs()) as f64;
            // People go there every day, and carry their loads there: a way around a tall step counts.
            let Some((way, _)) =
                self.paths.way(&self.map, center.tile as usize, self.villages.tile[v] as usize)
            else {
                continue;
            };
            let around = (way - 1.5 * middle).max(0.0);
            let cost =
                middle + around + more + A_BAY_LESS * (BAYS[0] * BAYS[1] - bays as i32) as f64;
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, center));
            }
        }
        if let Some((_, mut center)) = best {
            center.of = self.villages.number[v];
            self.set_quarter(center.corner, CENTER_HERE);
            self.centers.push(center);
        }
    }

    /// Gives up what was kept for villages that are no more, or where nothing stands that was built.
    pub(super) fn look_over_centers(&mut self) {
        if !self.has_centers {
            return;
        }
        let gone: Vec<Center> = {
            let stands = |c: &Center| {
                self.home_on(c.tile as usize).is_some_and(|h| {
                    self.homes.what[h] as usize == A_CENTER && self.homes.tile[h] == c.tile
                })
            };
            let lives = |c: &Center| self.villages.number.contains(&c.of);
            self.centers
                .iter()
                .filter(|c| !stands(c) && !(lives(c) && c.parts.is_empty()))
                .cloned()
                .collect()
        };
        for center in gone {
            self.centers.retain(|c| c.tile != center.tile);
            self.set_quarter(center.corner, WILD);
        }
        // Where something has come to lie, or has been built, another place is better.
        for v in 0..self.villages.len() {
            if self.center(v).is_some_and(|c| c.parts.is_empty()) && self.center_ground(v).is_none()
            {
                let corner = self.center(v).unwrap().corner;
                self.centers.retain(|c| c.corner != corner);
                self.set_quarter(corner, WILD);
            }
        }
        // One that lost its village belongs to the one that lives around it now.
        for v in 0..self.villages.len() {
            if let Some(h) = self.core_of(v, THE_CENTER) {
                let (tile, number) = (self.homes.tile[h], self.villages.number[v]);
                if self.centers.iter().any(|c| c.tile == tile && c.of != number) {
                    self.centers.retain(|c| c.of != number || !c.parts.is_empty());
                    self.centers.iter_mut().filter(|c| c.tile == tile).for_each(|c| c.of = number);
                }
            }
            self.keep_ground_for_center(v);
            if let Some(h) = self.core_of(v, THE_CENTER) {
                self.look_over_center(h, self.villages.planner[v]);
            }
            self.plans_center(v);
            self.hides_core(v);
        }
    }

    /// Somebody who runs village v and is at it in the hall brings the village core to the safest room that stands.
    pub fn hides_core(&mut self, v: usize) {
        let (number, at_work) = (self.villages.number[v], !self.stewards_at_work(v).is_empty());
        if let Some(c) = self.centers.iter_mut().find(|c| c.of == number) {
            let lies = c.holds_core().map(|p| p.at);
            let safest = c.safest().filter(|_| at_work && lies.is_some()).map(|p| p.at);
            c.core = safest.or(lies);
        }
    }

    // ---- Building it ----

    /// The ground on which village v would begin its hall, if it is still free.
    pub(super) fn center_ground(&self, v: usize) -> Option<usize> {
        let center = self.center(v).filter(|c| c.parts.is_empty())?;
        let front = center.front() as i32;
        let free =
            (0..2).all(|k| self.bay_lies(center.corner, center.hall as i32 + k, front).is_some());
        free.then_some(center.tile as usize)
    }

    /// Is tile t where a village means to begin its hall?
    pub(super) fn is_center_ground(&self, t: usize) -> bool {
        self.centers.iter().any(|c| c.tile as usize == t && c.parts.is_empty())
    }

    /// Stakes out the hall of village v. Whatever is still to come of the building belongs to its yard.
    pub(super) fn found_center(&mut self, v: usize) -> Option<usize> {
        let number = self.villages.number[v];
        let c = self.centers.iter().position(|c| c.of == number && c.parts.is_empty())?;
        Some(self.stake_out(self.centers[c].clone()))
    }

    fn stake_out(&mut self, center: Center) -> usize {
        let t = center.tile as usize;
        self.set_trees(t, 0.0);
        let empty = (0..self.homes.len()).find(|&h| self.homes.strength[h] <= 0.0);
        let h = empty.unwrap_or_else(|| self.homes.push());
        self.homes.clear(h);
        (self.homes.tile[h], self.homes.since[h], self.homes.what[h]) =
            (t as u32, self.tick, A_CENTER as u8);
        let plot = center.plot();
        let corner = self.map.grid.tile(plot.x, plot.y).unwrap();
        (self.homes.corner[h], self.homes.way[h]) = (corner as u32, plot.way);
        (self.homes.wide[h], self.homes.deep[h]) = (plot.wide as u8, plot.deep as u8);
        self.begin_part(h, HALL, [center.hall, center.front(), 0]);
        self.weigh_core(h);
        h
    }

    /// Begins a part of the center in row h there, and takes the ground for it.
    fn begin_part(&mut self, h: usize, kind: u8, at: [i8; 3]) {
        let (tile, tick) = (self.homes.tile[h], self.tick);
        let Some(c) = self.centers.iter_mut().find(|c| c.tile == tile) else { return };
        let part = Part { kind, at, done: false, made: OF_WOOD, since: tick };
        c.parts.push(part);
        let ground = c.ground_of(&part);
        for t in ground.filter_map(|(x, y)| self.map.grid.tile(x, y)).collect::<Vec<_>>() {
            self.stand_on(h, t, tile as usize);
        }
        self.mark(tile as usize);
    }

    /// Takes away a part of the center in row h, by its number. Its ground is free again, if nothing else lies on it.
    fn lose_part(&mut self, h: usize, k: usize) {
        let tile = self.homes.tile[h];
        let Some(c) = self.centers.iter_mut().find(|c| c.tile == tile) else { return };
        let part = c.parts.remove(k);
        let kept: Vec<(i32, i32)> = c.parts.iter().flat_map(|p| c.ground_of(p)).collect();
        let free: Vec<(i32, i32)> = c.ground_of(&part).filter(|s| !kept.contains(s)).collect();
        for t in free.into_iter().filter_map(|(x, y)| self.map.grid.tile(x, y)).collect::<Vec<_>>()
        {
            (self.tiles.home[t], self.tiles.heart[t]) = (-1, -1);
            self.mark(t);
        }
        self.mark(tile as usize);
    }

    /// The hall in row h has come down: what joined it goes too, and it has to be built again.
    pub(super) fn hall_falls(&mut self, h: usize) {
        while let Some(k) = self.center_at(h).map(|c| c.parts.len() - 1).filter(|&k| k > 0) {
            self.lose_part(h, k);
        }
        let tile = self.homes.tile[h];
        if let Some(hall) =
            self.centers.iter_mut().find(|c| c.tile == tile).and_then(|c| c.parts.first_mut())
        {
            hall.done = false;
        }
    }

    /// Loads of wood and stone, and barrels, that a part takes.
    pub fn part_takes(&self, kind: u8) -> [f64; 3] {
        let module = &PARTS_OF_CENTER[kind as usize];
        let fact = |line: Option<usize>| line.map_or(0.0, |line| self.facts[line]);
        [self.facts[module.wood], fact(module.stone), fact(module.barrels)]
    }

    /// The same for all parts of the center in row h that stand, or also for what has been begun.
    pub(super) fn center_takes(&self, h: usize, begun: bool) -> [f64; 2] {
        let Some(center) = self.center_at(h) else { return self.loads_of(THE_CENTER) };
        let mut all = [0.0; 2];
        for part in center.parts.iter().filter(|p| p.done || begun || center.parts.len() == 1) {
            let takes = self.part_takes(part.kind);
            // Of stone, it needs wood only for its roof and its floors.
            let wood = if part.made == OF_STONE { WOOD_LEFT * takes[0] } else { takes[0] };
            let in_stone = part.made == OF_STONE || part.made == TO_STONE && begun;
            let stone = if in_stone { self.stone_for(part.kind) } else { 0.0 };
            all = [all[0] + wood, all[1] + takes[1] + stone];
        }
        if all[0] <= 0.0 {
            self.loads_of(THE_CENTER)
        } else {
            all
        }
    }

    /// Loads of stone to have the walls of a part of this kind in stone.
    pub fn stone_for(&self, kind: u8) -> f64 {
        self.facts[STONE_A_BAY] * PARTS_OF_CENTER[kind as usize].bays as f64
    }

    /// The part there whose walls are being changed to stone.
    pub fn turning_part(&self, h: usize) -> Option<Part> {
        self.center_at(h)?.parts.iter().find(|p| p.made == TO_STONE).copied()
    }

    /// The next of its parts above the ground that the center in row h could have in stone: what bears the others comes
    /// first. What lies below is of stone already, and a tower stays as light as it is.
    pub fn next_in_stone(&self, h: usize) -> Option<Part> {
        let wooden = |p: &&Part| p.made == OF_WOOD && p.at[2] >= 0 && p.kind != WATCH;
        self.center_at(h)?.stands().filter(wooden).min_by_key(|p| p.at[2]).copied()
    }

    /// Begins to change a part to stone, if nothing else is being built there.
    pub fn begin_stone(&mut self, h: usize) -> bool {
        let busy = self.begun_part(h).is_some() || self.turning_part(h).is_some();
        let Some(next) = self.next_in_stone(h).filter(|_| !busy) else { return false };
        let (tile, tick) = (self.homes.tile[h], self.tick);
        let center = self.centers.iter_mut().find(|c| c.tile == tile);
        let Some(p) = center.and_then(|c| c.parts.iter_mut().find(|p| p.at == next.at)) else {
            return false;
        };
        (p.made, p.since) = (TO_STONE, tick);
        true
    }

    /// The part that is being built there.
    pub fn begun_part(&self, h: usize) -> Option<Part> {
        self.center_at(h)?.parts.iter().find(|p| !p.done).copied()
    }

    /// How much of what has been built there still stands, from 0 to 1.
    pub(super) fn share_of_center(&self, h: usize) -> f64 {
        let [wood, stone] = self.center_takes(h, false);
        (self.homes.timber[h].min(wood) + self.homes.rock[h].min(stone)) / (wood + stone)
    }

    /// Is there something to bring to the center in row h: for what is being built, or to mend it?
    pub(super) fn center_lacks_work(&self, h: usize) -> bool {
        let lacks: f64 = self.lacks_loads(h).iter().sum();
        let begun =
            !self.homes.sound[h] || self.begun_part(h).is_some() || self.turning_part(h).is_some();
        lacks >= if begun { 1e-6 } else { MEND_FROM }
    }

    /// How much stands of the part that is being built there, from 0 to 1.
    pub fn begun_share(&self, center: &Center) -> f64 {
        let Some(h) = self.home_on(center.tile as usize) else { return 0.0 };
        let Some(part) = self.begun_part(h) else { return 1.0 };
        let [wood, stone, _] = self.part_takes(part.kind);
        let lacks: f64 = self.lacks_loads(h).iter().sum();
        (1.0 - lacks / (wood + stone)).clamp(0.0, 1.0)
    }

    /// Barrels that should lie there.
    pub(super) fn barrels_asked(&self, h: usize) -> f64 {
        self.begun_part(h).map_or(0.0, |p| self.part_takes(p.kind)[2])
    }

    /// Barrels that are still to be made for what is being built.
    pub(super) fn lacks_barrels(&self, h: usize) -> f64 {
        (self.barrels_asked(h) - self.homes.barrels[h].floor()).max(0.0)
    }

    /// All the stone is there for the walls that are being changed: they are of stone now, and the old wood is left over. If
    /// nobody brings any for days it stays as it was.
    fn look_over_stone(&mut self, h: usize, lacks: f64, by: i32) {
        let Some(part) = self.turning_part(h) else { return };
        let (tile, tick) = (self.homes.tile[h], self.tick);
        let none_came = lacks >= self.stone_for(part.kind) - NEARLY_DONE
            && tick - part.since > STAKES_LAST * DAY;
        if lacks > NEARLY_DONE && !none_came {
            return;
        }
        let center = self.centers.iter_mut().find(|c| c.tile == tile);
        if let Some(p) = center.and_then(|c| c.parts.iter_mut().find(|p| p.made == TO_STONE)) {
            (p.made, p.since) = (if none_came { OF_WOOD } else { OF_STONE }, tick);
        }
        if !none_came {
            self.homes.timber[h] = self.homes.timber[h].min(self.center_takes(h, true)[0]);
            self.asked_for[0] += 1;
            self.note(Kind::CoreBuilt, by, -1, tile as usize);
        }
        self.weigh_core(h);
    }

    /// Everything is there for the part that is being built: it is finished.
    pub(super) fn look_over_center(&mut self, h: usize, by: i32) {
        let [wood, stone] = self.lacks_loads(h);
        self.look_over_stone(h, stone, by);
        let Some(part) = self
            .begun_part(h)
            .filter(|_| wood + stone <= NEARLY_DONE && self.lacks_barrels(h) <= 0.0)
        else {
            return;
        };
        let (tile, tick) = (self.homes.tile[h], self.tick);
        self.homes.barrels[h] = (self.homes.barrels[h] - self.part_takes(part.kind)[2]).max(0.0);
        if let Some(p) = self
            .centers
            .iter_mut()
            .find(|c| c.tile == tile)
            .and_then(|c| c.parts.iter_mut().find(|p| !p.done))
        {
            (p.done, p.since) = (true, tick);
        }
        self.drives_animals_off(h);
        if part.kind == HALL {
            if let Some(c) = self.centers.iter_mut().find(|c| c.tile == tile) {
                c.core = c.core.or(Some(part.at));
            }
            self.finish_core(h, by);
        } else {
            self.asked_for[0] += 1;
            self.note(Kind::CoreBuilt, by, -1, tile as usize);
            self.weigh_core(h);
        }
    }

    /// Animals that stand where a roof has just gone up are driven out: each to the nearest open ground around it.
    fn drives_animals_off(&mut self, h: usize) {
        let Some(center) = self.center_at(h) else { return };
        let under: Vec<(i32, i32)> =
            center.parts.iter().flat_map(|p| center.ground_of(p)).collect();
        let (wide, (x, y)) = (BAYS[0] * BAY + 4, center.corner);
        let open: Vec<(i32, i32)> = (y - 4..y + wide)
            .flat_map(|v| (x - 4..x + wide).map(move |u| (u, v)))
            .filter(|s| !under.contains(s))
            .filter(|&(u, v)| {
                self.map.grid.tile(u, v).is_some_and(|t| {
                    self.map.kind[t] > FRESH
                        && !self.swims(t)
                        && self.home_on(t).is_none()
                        && self.work_on(t).is_none()
                })
            })
            .collect();
        for a in 0..self.animals.len() {
            let (u, v) = (self.animals.x[a] as i32, self.animals.y[a] as i32);
            if !under.contains(&(u, v)) {
                continue;
            }
            let far = |s: &&(i32, i32)| (s.0 - u).pow(2) + (s.1 - v).pow(2);
            if let Some(&(u, v)) = open.iter().min_by_key(far) {
                (self.animals.x[a], self.animals.y[a]) = (u as f64 + 0.5, v as f64 + 0.5);
                (self.animals.range_x[a], self.animals.range_y[a]) =
                    (self.animals.x[a], self.animals.y[a]);
            }
        }
    }

    /// Of a center that has lost much the last part falls first, and the hall goes on. Its ground is free for another.
    pub(super) fn drop_parts(&mut self, h: usize) {
        loop {
            let Some(center) = self.center_at(h) else { return };
            let Some((k, last)) = center
                .parts
                .iter()
                .copied()
                .enumerate()
                .rfind(|(_, p)| p.done)
                .filter(|&(k, _)| k > 0)
            else {
                return;
            };
            let [wood, stone, _] = self.part_takes(last.kind);
            let all: f64 = self.center_takes(h, false).iter().sum();
            if self.homes.timber[h] + self.homes.rock[h] > all - PART_FALLS * (wood + stone) {
                return;
            }
            self.lose_part(h, k);
            self.note(Kind::Ruined, -1, self.homes.owner[h], self.homes.tile[h] as usize);
        }
    }

    /// What village v does about its center now: begins the hall when it wants more homes than a camp may have, and the
    /// next part when it will soon have as many homes as it may, or when one would be of real use to it and nobody has
    /// to go hungry for that.
    pub(super) fn plans_center(&mut self, v: usize) {
        let Some(h) = self
            .hall_of(v)
            .filter(|&h| self.has_centers && self.begun_part(h).is_none() && !self.lacks_work(h))
        else {
            return;
        };
        if self.pays_for_steps() {
            // What it adds its planners have chosen.
            if let Some(kind) = self.part_to_add(v) {
                self.begin_chosen(v, kind);
            } else if self.villages.ways[v] >> STONE_HALL_WAY & 1 == 1 {
                self.begin_stone(h);
            }
            return;
        }
        let full = self.wants_more_homes(v);
        if !full && !self.can_spare_hands(v) {
            return;
        }
        // Whoever has the people for the next stage takes any room that brings it nearer.
        let soon = full || self.waits_for_upgrades(v);
        self.begin_next_part(v, h, if soon { 0.0 } else { OF_REAL_USE });
        // Once there is nothing to add, a large village has what stands in stone.
        let may = !self.by_stages() || self.villages.stage[v] >= STONE_WALLS_FROM;
        if may && self.begun_part(h).is_none() && (full || self.villages.grown[v] >= STONE_FROM) {
            self.begin_stone(h);
        }
    }

    /// Begins the part that the village can use most, if that is of so much use and there is room for it. Planners who choose what comes next can
    /// take the place of this rule: they ask `part_fits` and call `begin_chosen`.
    fn begin_next_part(&mut self, v: usize, h: usize, from: f64) {
        let mut best: Option<(f64, u8, [i8; 3])> = None;
        for kind in HALL + 1..PARTS_OF_CENTER.len() as u8 {
            let fits = self.part_fits(h, kind).filter(|_| self.opens_room(v, kind));
            let Some((at, before)) = fits else { continue };
            let good = self.use_of_part(v, kind) - before;
            if best.is_none_or(|b| good > b.0) {
                best = Some((good, kind, at));
            }
        }
        if let Some((_, kind, at)) = best.filter(|b| b.0 >= from) {
            self.begin_part(h, kind, at);
        }
    }

    /// Where a part of this kind would join the center in row h, if it lacks one and there is room, and how much worse
    /// that place is than another: it stands behind the hall sooner than beside it.
    pub fn part_fits(&self, h: usize, kind: u8) -> Option<([i8; 3], f64)> {
        let center = self.center_at(h).filter(|c| c.parts.iter().all(|p| p.kind != kind))?;
        let free = |at: &[i8; 3]| {
            at[2] != 0 || self.bay_lies(center.corner, at[0] as i32, at[1] as i32).is_some()
        };
        let before = |at: &[i8; 3]| at[1] == center.front();
        let places: Vec<[i8; 3]> = center.places_for(kind).into_iter().filter(free).collect();
        // The first of the highest: a tower stands on the loft sooner than beside it.
        let highest = |front: bool| {
            places.iter().rev().filter(|&at| before(at) == front).max_by_key(|at| at[2])
        };
        let at = highest(false).or(highest(true))?;
        Some((*at, if before(at) { 0.1 } else { 0.0 }))
    }

    /// Village v begins this part, if its hall stands, nothing else is being built there, and there is room.
    pub fn begin_chosen(&mut self, v: usize, kind: u8) -> bool {
        let Some(h) = self.hall_of(v).filter(|&h| self.has_centers && self.begun_part(h).is_none())
        else {
            return false;
        };
        let fits = self.part_fits(h, kind).filter(|_| self.opens_room(v, kind));
        let Some((at, _)) = fits else { return false };
        self.begin_part(h, kind, at);
        true
    }

    fn wants_more_homes(&self, v: usize) -> bool {
        self.places.homes_of.get(v).is_some_and(|&n| n + SOON_FULL >= self.homes_allowed(v))
    }

    /// Of how much use this part would be to village v: so no two centers grow alike.
    fn use_of_part(&self, v: usize, kind: u8) -> f64 {
        let a = &self.agents;
        let ours =
            |i: &usize| a.energy[*i] > 0.0 && a.age[*i] >= ADULT && a.village[*i] == v as i32;
        let grown = self.villages.grown[v].max(1) as f64;
        match kind {
            // The more people there are to find work for.
            OFFICE => grown / 20.0,
            STOREROOM => 1.2 * self.stored(v) / self.room_for_food(self.villages.tile[v] as usize).max(1.0) + 0.2,
            // The more of them have a trade that one learns under a roof.
            WORKSHOP => 3.0 * (0..a.len()).filter(ours).filter(|&i| matches!(a.trade[i], t if t == WOODWORK as i8 || t == STONEWORK as i8 || t == IRONWORK as i8)).count() as f64 / grown + 0.2,
            // The more that is in the store and rots, as in a hut and not in a granary.
            CELLAR => if self.core_of(v, 0).is_some_and(|h| self.homes.sound[h]) { 0.1 } else { self.stored(v) / 60.0 },
            // The more of them have no home.
            LOFT => 2.0 * (0..a.len()).filter(ours).filter(|&i| a.home[i] < 0).count() as f64 / grown + 0.1,
            // Who has a watchtower needs it less.
            WATCH => if self.core_of(v, 3).is_some() { 0.05 } else { grown / 25.0 },
            // Something to hide is what every village has.
            VAULT => 0.15,
            _ => 0.0,
        }
    }

    /// Where there is something to do at the center of village v, and how many can still be of use there.
    pub(crate) fn center_work(&self, v: usize) -> Option<(usize, usize)> {
        if !self.has_centers {
            return None;
        }
        let (t, lacks) = match self.core_of(v, THE_CENTER) {
            Some(h) if self.lacks_work(h) => {
                (self.homes.tile[h] as usize, self.lacks_loads(h).iter().sum::<f64>())
            }
            Some(_) => return None,
            None if self.wants_more_homes(v)
                || self.wants_more_places(v)
                || self.waits_for_rooms(v) && self.can_spare_hands(v) =>
            {
                (self.center_ground(v)?, self.loads_of(THE_CENTER).iter().sum::<f64>())
            }
            None => return None,
        };
        // Some will be held up on the way, so a few more are called than there are loads to bring.
        let most = (self.villages.grown[v] / GROWN_A_HAND).clamp(BUILD_CENTER, 3 * BUILD_CENTER);
        (lacks > 0.0).then_some((t, (lacks.ceil() as i32 + BUILD_CENTER / 2).min(most) as usize))
    }

    /// The same for the first hall of a village alone. That is work for everybody who has a hand free. Whatever is added
    /// to it or mended later is given out in the hall, and those come first whose trade it is.
    pub(crate) fn first_hall(&self, v: usize) -> Option<(usize, usize)> {
        let planned = || {
            let plan = usize::try_from(self.villages.plan[v]).ok();
            self.pays_for_steps() && plan.is_some_and(|k| OPENINGS[k].part.is_some() || k == STONE_HALL_WAY)
        };
        let work = self.center_work(v).filter(|_| self.hall_of(v).is_none() || planned());
        // What its planners chose is everybody's business too, a few at a time.
        work.map(|(t, hands)| (t, if self.hall_of(v).is_some() { hands.min(BUILD_CENTER as usize) } else { hands }))
    }

    // ---- Where work is given out ----

    /// Does i know of job k of its own village? Word of it gets around by itself, soon where there is a hall and late where
    /// there is none. Whoever was in the hall since, or has talked with somebody who was, knows it at once. Nobody has to
    /// ask anew for work that is theirs already: a round, something they broke off, or a seat in the stewards' room.
    pub(super) fn word_got_around(&self, i: usize, k: usize) -> bool {
        if !self.has_centers {
            return true;
        }
        let (a, j) = (&self.agents, &self.jobs);
        let Ok(v) = usize::try_from(j.village[k]) else { return true };
        let number = j.number[k];
        let takes = if self.hall_of(v).is_some() { WORD_TAKES } else { WORD_TAKES_ALONE };
        self.tick - j.begun[k] >= takes
            || a.news[i] > number
            || j.goal[k] == ANSWER_FIRE
            || j.goal[k] == GUARD && j.person[k] == a.uid[i]
            || a.had_job[i] == number
            || self.keeper_of(k) == Some(i)
            || self.is_at_office(i, v)
    }

    /// Whoever stands in the hall hears what work there is, and tells it to those of the village they talk with.
    pub(crate) fn hears_in_the_hall(&mut self) {
        if !self.has_centers || self.villages.tile.is_empty() {
            return;
        }
        let halls: Vec<Option<(usize, (f64, f64))>> = (0..self.villages.len())
            .map(|v| self.hall_of(v).map(|h| (self.homes.tile[h] as usize, self.door_of(h))))
            .collect();
        for i in 0..self.agents.len() {
            let a = &self.agents;
            let Some((t, (x, y))) = usize::try_from(a.village[i]).ok().and_then(|v| halls[v])
            else {
                continue;
            };
            if a.energy[i] <= 0.0 || a.asleep[i] > 0 {
                continue;
            }
            if self.heart(self.tile(i)) == t || (x - a.x[i]).hypot(y - a.y[i]) <= WITHIN_HEARING {
                (self.agents.news[i], self.agents.inquired[i]) = (self.next_job, self.tick);
                self.learns_what_is_lacking(i);
            }
        }
        for k in 0..self.talks.len() {
            let (i, j) = (self.talks[k].0 as usize, self.talks[k].1 as usize);
            let a = &mut self.agents;
            if a.village[i] >= 0 && a.village[i] == a.village[j] && a.news[i] != a.news[j] {
                let most = a.news[i].max(a.news[j]);
                (a.news[i], a.news[j]) = (most, most);
                self.asked_for[2] += 1;
            }
        }
    }

    /// Whoever has no trade and stands before the board sees which one the village lacks the most, for the work that waits,
    /// and takes that up: sooner one that it has a gift for.
    fn learns_what_is_lacking(&mut self, i: usize) {
        let a = &self.agents;
        if !self.trades
            || a.trade[i] >= 0
            || a.age[i] < HIRED_FROM
            || self.tick - a.looked[i] < LOOKS_IN_AGAIN
        {
            return;
        }
        self.agents.looked[i] = self.tick;
        let (a, v) = (&self.agents, self.agents.village[i]);
        let mut waits = [0.0; TRADES];
        for k in (0..self.jobs.len()).filter(|&k| {
            self.jobs.village[k] == v && self.jobs.person[k] != a.uid[i] && self.is_open(k)
        }) {
            if let Some(trade) = self.trade_for(k).filter(|&t| t != STEWARDSHIP && (t != UPKEEP || !usize::try_from(v).is_ok_and(|v| self.has_its_maintainers(v)))) {
                waits[trade] += (self.jobs.parts[k] - self.jobs.taken[k]).clamp(1, 4) as f64;
            }
        }
        let mut have = [0.0; TRADES];
        for j in (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.village[j] == v && a.trade[j] >= 0)
        {
            have[a.trade[j] as usize] += 1.0;
        }
        // While the store runs low, hands that bring food are what it lacks most.
        let low = usize::try_from(v).is_ok_and(|v| self.to_spare(v) < 1.0);
        let feeds = |t: usize| if low && BRINGS_FOOD.contains(&t) { FOOD_FIRST } else { 1.0 };
        let need = |t: usize| feeds(t) * waits[t] / (1.0 + have[t]) * GIFTED.powf(a.gift[i][t]);
        let best = (0..TRADES)
            .filter(|&t| waits[t] > 0.0)
            .max_by(|&s, &t| need(s).total_cmp(&need(t)).then(t.cmp(&s)));
        if let Some(trade) = best {
            self.take_up_trade(i, trade);
            self.asked_for[3] += 1;
        }
    }

    /// Just before the door of the hall.
    fn door_of(&self, h: usize) -> (f64, f64) {
        let (x, y) = self.map.grid.centre(self.homes.tile[h] as usize);
        (x, y + if self.homes.way[h] == 0 { 1.0 } else { -1.0 })
    }

    /// Whoever has nothing to do goes to the hall now and then and asks. True if it set out.
    pub(super) fn asks_in_the_hall(&mut self, i: usize) -> bool {
        let Some(h) = self.village_of(i).filter(|_| self.has_centers).and_then(|v| self.hall_of(v))
        else {
            return false;
        };
        let (a, t) = (&self.agents, self.homes.tile[h] as usize);
        let tried = a.failed[i] == EXPLORE && self.tick < a.failed_until[i];
        // Those who run the village are there whenever they have nothing else to do.
        let again = if self.village_of(i).is_some_and(|v| self.runs_village(i, v)) {
            LOOKS_IN_AGAIN / 4
        } else {
            LOOKS_IN_AGAIN
        };
        // Who is hungry sees to that first.
        let fed = a.energy[i] + a.broth[i] >= ASKS_FED * a.cap[i];
        let fit =
            fed && a.age[i] >= HIRED_FROM && !a.ordered[i] && a.sick[i] <= 0 && self.light() >= 0.3;
        if tried
            || !fit
            || self.tick - a.inquired[i] < again
            || self.apart(self.tile(i), t) > ASKS_FROM * ASKS_FROM
        {
            return false;
        }
        self.agents.inquired[i] = self.tick;
        self.asked_for[1] += 1;
        self.begin_goal(i, EXPLORE, t, None);
        true
    }

    /// Stewards beside the planner for whom there is a seat: as many as the village has people for.
    pub(super) fn seats(&self, v: usize) -> usize {
        if !self.has_part(v, OFFICE) {
            return 0;
        }
        ((self.villages.grown[v] / GROWN_A_STEWARD) as usize).min(DEPUTIES)
    }

    /// Those who run village v: the planner first, and then whoever helps.
    pub(super) fn stewards_of(&self, v: usize) -> Vec<usize> {
        let who = std::iter::once(self.villages.planner[v]).chain(self.villages.deputies[v]);
        who.filter(|&uid| uid >= 0).filter_map(|uid| self.row_of(uid)).collect()
    }

    pub(super) fn is_steward(&self, uid: i32, v: usize) -> bool {
        uid >= 0 && (self.villages.planner[v] == uid || self.villages.deputies[v].contains(&uid))
    }

    /// Does i run village v, or help to?
    pub(super) fn runs_village(&self, i: usize, v: usize) -> bool {
        self.is_steward(self.agents.uid[i], v)
    }

    /// Those of them who are at it in the hall now.
    pub(super) fn stewards_at_work(&self, v: usize) -> Vec<usize> {
        if !self.has_centers || self.hall_of(v).is_none() {
            return vec![];
        }
        let mut all = self.stewards_of(v);
        all.retain(|&i| self.agents.asleep[i] <= 0 && self.is_at_office(i, v));
        all
    }

    /// Whoever of the grown people of village v, next to the planner, the others trust the most has a seat there.
    pub(super) fn choose_deputies(&mut self, v: usize, all: &[usize]) {
        let seats = if self.has_centers { self.seats(v) } else { 0 };
        let (was, planner) = (self.villages.deputies[v], self.villages.planner[v]);
        let mut now = [-1; DEPUTIES];
        if seats > 0 {
            let a = &self.agents;
            let trust = |i: usize| {
                all.iter().filter(|&&j| j != i).map(|&j| self.follows_word_of(j, i)).sum::<f32>()
            };
            let rank = |i: usize| trust(i) * if was.contains(&a.uid[i]) { OUTDOES } else { 1.0 };
            let mut next: Vec<(f32, usize)> =
                all.iter().filter(|&&i| a.uid[i] != planner).map(|&i| (rank(i), i)).collect();
            next.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
            next.iter().take(seats).enumerate().for_each(|(k, n)| now[k] = a.uid[n.1]);
        }
        self.villages.deputies[v] = now;
    }

    /// Where there are as many homes as there can be, the village has the hut of a large family made a house, which has room
    /// for more than twice as many: of wood by its carpenters, or with a workshop of stone by its masons.
    pub(super) fn offers_house(
        &mut self,
        v: usize,
        i: usize,
        board: &[usize],
        pay: f64,
    ) -> Option<usize> {
        if !self.has_centers || self.hall_of(v).is_none() || !self.wants_more_homes(v) {
            return None;
        }
        let begun = board.iter().filter(|&&k| self.jobs.larger[k]).count();
        if begun > self.stewards_at_work(v).len().max(1) {
            return None;
        }
        let a = &self.agents;
        let mut live = std::collections::HashMap::new();
        for j in (0..a.len())
            .filter(|&j| a.energy[j] > 0.0 && a.village[j] == v as i32 && a.home[j] >= 0)
        {
            *live.entry(a.home[j]).or_insert(0) += 1;
        }
        let meant = |t: usize| {
            board.iter().any(|&k| self.jobs.larger[k] && self.jobs.tile[k] as usize == t)
        };
        let hut = |h: &usize| {
            self.homes.what[*h] == 0
                && self.homes.village[*h] < 0
                && (HUT..HOUSE - SLIGHT).contains(&self.homes.strength[*h])
        };
        let ours = (0..self.homes.len()).filter(hut).filter_map(|h| {
            let t = self.homes.tile[h];
            let owner = self.row_of(self.homes.owner[h]).filter(|&j| a.village[j] == v as i32)?;
            let many = *live.get(&(t as i32)).filter(|&&n| n >= A_LARGE_FAMILY)?;
            // One that is begun is finished first.
            let begun = (self.homes.strength[h] > SOUND_HUT + SLIGHT) as i32;
            (!meant(t as usize)).then_some((begun, many, std::cmp::Reverse(h), owner))
        });
        let mut all: Vec<_> = ours.collect();
        all.sort_unstable_by(|p, q| q.cmp(p));
        let (.., std::cmp::Reverse(h), owner) =
            all.into_iter().take(4).find(|n| self.at_best(n.2 .0) >= HOUSE)?;
        let t = self.homes.tile[h] as usize;
        let goal =
            if self.has_part(v, WORKSHOP) && self.map.quarry[t] >= 0 { MASON } else { SETTLE };
        let lacks = (HOUSE - self.homes.strength[h]) / (HOUSE - SOUND_HUT) * HOUSE_LOADS;
        let k = self.offer_work(
            i,
            goal,
            t,
            Some(owner),
            pay * super::council::usual(MASON).1,
            false,
            lacks.ceil().clamp(1.0, LOADS_AT_ONCE) as i32,
        )?;
        self.jobs.larger[k] = true;
        Some(k)
    }

    /// How many pieces of work more village v can have on offer with a hall, and with so many who see to it.
    pub(super) fn board_of_hall(&self, v: usize, at_work: usize) -> usize {
        if !self.has_centers || self.hall_of(v).is_none() {
            return 0;
        }
        HALL_BOARD + STEWARDS_BOARD * at_work
    }

    // ---- What its rooms are for ----

    /// Food that fits into the store in row h besides, because its village has a storeroom.
    pub(super) fn storeroom_of(&self, h: usize) -> f64 {
        let v = usize::try_from(self.homes.village[h]).ok().filter(|_| self.has_centers);
        if v.is_some_and(|v| self.has_part(v, STOREROOM)) {
            self.facts[STOREROOM_FOOD]
        } else {
            0.0
        }
    }

    /// How many times as fast i learns a trade that is done under a roof, because its village has a workshop.
    pub(crate) fn workshop_teaches(&self, i: usize, trade: usize) -> f64 {
        let indoors = self.has_centers && matches!(trade, WOODWORK | STONEWORK | IRONWORK);
        let has = indoors && self.village_of(i).is_some_and(|v| self.has_part(v, WORKSHOP));
        if has {
            self.facts[WORKSHOP_TEACHES]
        } else {
            1.0
        }
    }

    // ---- Put there from outside ----

    /// Everything that is being built at the center in row h is there at once.
    fn fill_center(&mut self, h: usize) {
        [self.homes.timber[h], self.homes.rock[h]] = self.center_takes(h, true);
        self.homes.barrels[h] = self.homes.barrels[h].max(self.barrels_asked(h));
        self.look_over_center(h, -1);
    }

    /// Village v has a hall from now on, or one part more. False if it has all of them, or no ground.
    pub fn give_center(&mut self, v: usize) -> bool {
        if !self.has_centers {
            return false;
        }
        if let Some(h) = self.hall_of(v) {
            if self.begun_part(h).is_none() {
                self.begin_next_part(v, h, 0.0);
            }
            let some = self.begun_part(h).is_some()
                || self.turning_part(h).is_some()
                || self.begin_stone(h);
            if some {
                self.fill_center(h);
            }
            return some;
        }
        self.keep_ground_for_center(v);
        let h = self
            .core_of(v, THE_CENTER)
            .or_else(|| self.center_ground(v).and_then(|_| self.found_center(v)));
        let Some(h) = h else { return false };
        (self.homes.village[h], self.homes.owner[h]) = (v as i32, self.villages.by[v]);
        self.villages.core[v][THE_CENTER] = h as i32;
        self.fill_center(h);
        true
    }

    /// Where training begins with people who have lived there for a while, some have a hall by now and some of its parts.
    pub(super) fn begin_with_center(&mut self, v: usize) {
        if !self.has_centers {
            return;
        }
        let mut more = 0.6;
        while self.rng.unit() < more && self.give_center(v) {
            more = 0.5;
        }
    }

    /// Somebody who watches puts a hall here. It belongs to whoever lives around it.
    pub(super) fn put_up_center(&mut self, plot: Plot) -> Result<(), (Why, usize)> {
        let (corner, t) = ((plot.x, plot.y), self.map.grid.tile(plot.x, plot.y).unwrap());
        let toward = if plot.way == 0 { corner.1 + 1 } else { corner.1 };
        let Some((center, _)) = self.fit_center(corner, toward) else {
            return Err((Why::Steep, t));
        };
        self.centers.retain(|c| c.corner != corner);
        self.set_quarter(corner, CENTER_HERE);
        self.centers.push(center.clone());
        let h = self.stake_out(center);
        self.fill_center(h);
        if !self.on_plan {
            // On the board that shows what a size means it has all its parts, and its whole ground to itself.
            for kind in HALL + 1..PARTS_OF_CENTER.len() as u8 {
                if let Some(at) = self.center_at(h).and_then(|c| c.places_for(kind).pop()) {
                    self.begin_part(h, kind, at);
                    self.fill_center(h);
                }
            }
            for t in self.tiles_of(plot).collect::<Vec<_>>() {
                self.stand_on(h, t, self.homes.tile[h] as usize);
            }
        }
        Ok(())
    }
}
