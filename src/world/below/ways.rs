//! Ways through the ground: what each block costs whoever goes that way, hollow or not, and what people know of the ore
//! that lies behind an entrance.

use super::*;

/// Ticks that it takes to walk one block below.
const BLOCK_WALK: f64 = 5.0;
const SIDE: usize = 2 * MINE_REACH as usize + 1;
const NEVER: u32 = u32::MAX;
/// More than any one step costs.
const RING: usize = 512;

/// The nearest seam of one kind behind an entrance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Find {
    /// The block of ore, or -1; ticks of walking and digging until one stands before it; and how many blocks of soft
    /// rock have to be dug for that.
    pub cell: i32,
    pub ticks: u32,
    pub soft: u16,
}
const NO_FIND: Find = Find { cell: -1, ticks: 0, soft: 0 };

/// A way in, or a place where ore stains the grass and one could be dug.
#[derive(Clone, Debug)]
pub struct Door {
    pub cell: u32,
    pub tile: u32,
    pub open: bool,
    /// By the kind of ore, for a pick of stone and for one of iron.
    pub finds: [[Find; LODES.len()]; 2],
    /// Dug blocks behind it that nothing holds up, and blocks of a trail without rails.
    pub bare: u16,
    pub trail: u16,
    /// For how many of the two picks somebody has looked since anything changed.
    pub(crate) looked: usize,
}

impl Door {
    pub fn forget(&mut self) {
        self.finds = [[NO_FIND; LODES.len()]; 2];
    }
}

/// Which head of pick somebody has: 0 for stone, 1 for one that takes granite.
#[inline]
pub fn head_class(grade: f64) -> usize {
    (grade >= TAKES_HEAD[GRANITE as usize]) as usize
}

impl World {
    /// May anybody dig block c at all? Not where water stands on the grass near above, not under the footings of what
    /// people have built, and up to the grass only where the way in is to be.
    pub fn may_dig(&self, c: usize) -> bool {
        let b = &self.below;
        let (t, z) = b.place(c);
        let depth = self.map.level[t] as i32 - z;
        if z <= DEEPEST || depth < 1 || self.map.kind[t] <= FRESH && depth <= UNDER_WATER {
            return false;
        }
        if !self.vaults.is_empty() && self.beside_the_dead(c) {
            return false;
        }
        let built = self.tiles.home[t] >= 0 || self.tiles.work[t] >= 0;
        if built && depth <= FOOTINGS || depth == 1 && !b.doors.iter().any(|d| d.cell as usize == c) {
            return false;
        }
        let mut wet = false;
        b.grid.sides(t, |n| wet |= self.map.kind[n] <= FRESH && z >= self.map.level[n] as i32 - 1 && z < self.map.level[n] as i32);
        !wet
    }

    /// Ticks until somebody with a pick of this grade stands in block c, coming from beside it, or NEVER. With a grade
    /// below 0 nobody digs.
    fn enters(&self, c: usize, grade: f64) -> u32 {
        let b = &self.below;
        let rock = b.rock[c];
        if rock == HOLLOW {
            let (t, z) = b.place(c);
            return if b.water[c] > 0 || z >= self.map.level[t] as i32 { NEVER } else { BLOCK_WALK as u32 };
        }
        if grade < TAKES_HEAD[rock as usize] || !self.may_dig(c) {
            return NEVER;
        }
        let loads = b.left[c].max(1) as f64;
        (BLOCK_WALK + loads * BREAKS_IN[rock as usize] / (1.0 + HEAD * grade)) as u32
    }

    /// Looks around from block `from`, the cheapest way first, until `seen` says that it is enough. That is told each
    /// block, the ticks until one stands in it, the first step on the way there, and the blocks of soft rock on it.
    pub fn explore(&self, from: usize, grade: f64, mut seen: impl FnMut(usize, u32, usize, u16) -> bool) {
        let b = &self.below;
        let tiles = b.tiles();
        let (x0, y0) = b.grid.place(from % tiles);
        // A box around it is enough, and quickly swept. Where a block lies in the box, and where its corner lies.
        let (left, top) = (x0 - MINE_REACH, y0 - MINE_REACH);
        let local = |c: usize| {
            let (t, level) = (c % tiles, c / tiles);
            let (x, y) = (t % b.grid.w, t / b.grid.w);
            ((x as i32 - left) as usize, (y as i32 - top) as usize, level)
        };
        let at = |(x, y, level): (usize, usize, usize)| (level * SIDE + y) * SIDE + x;
        let wide = |x: i32, y: i32| {
            (0..SIDE as i32).contains(&x)
                && (0..SIDE as i32).contains(&y)
                && (0..b.grid.w as i32).contains(&(x + left))
                && (0..b.grid.h as i32).contains(&(y + top))
        };
        // The blocks that one can go on to: how far on they are along each side, and how much it climbs.
        let sides = SIDES.iter().flat_map(|&(sx, sy)| [0, -1, 1].map(|rise| (sx, sy, rise, rise)));
        let steps: Vec<(i32, i32, i32, i32)> = sides.chain([(0, 0, -1, -2), (0, 0, 1, 2)]).collect();
        // What it takes to get into each block, once somebody has asked, and the least that a way there costs.
        let mut enters = vec![0u16; SIDE * SIDE * STOREYS];
        let mut cost = vec![u16::MAX; SIDE * SIDE * STOREYS];
        // Those who wait at each cost. No step costs as much as there are places in the ring.
        let mut ring: Vec<Vec<(u32, u32, u16)>> = vec![vec![]; RING];
        let mut waits = 1;
        cost[at(local(from))] = 0;
        ring[0].push((from as u32, from as u32, 0));
        for far in 0..=MINE_FAR {
            let mut now = std::mem::take(&mut ring[far as usize % RING]);
            for &(c, first, soft) in &now {
                waits -= 1;
                let (c, first) = (c as usize, first as usize);
                let (x, y, level) = local(c);
                if far > cost[at((x, y, level))] as u32 {
                    continue;
                }
                if seen(c, far, first, soft) {
                    return;
                }
                for &(sx, sy, up, rise) in &steps {
                    let (u, v, w) = (x as i32 + sx, y as i32 + sy, level as i32 + up);
                    if !(0..STOREYS as i32).contains(&w) || !wide(u, v) {
                        continue;
                    }
                    let k = at((u as usize, v as usize, w as usize));
                    // No step costs less than one through the open.
                    if cost[k] as u32 <= far + BLOCK_WALK as u32 || enters[k] == u16::MAX {
                        continue;
                    }
                    let d = (c as i64 + (up * tiles as i32 + sy * b.grid.w as i32 + sx) as i64) as usize;
                    if enters[k] == 0 {
                        enters[k] = self.enters(d, grade).min(u16::MAX as u32) as u16;
                    }
                    if enters[k] == u16::MAX {
                        continue;
                    }
                    let climb = if rise.abs() == 2 { (BLOCK_WALK * (LADDER - 1.0)) as u32 } else { 0 };
                    let step = enters[k] as u32 + climb;
                    let all = far + step.min(RING as u32 - 1);
                    if all < cost[k] as u32 {
                        cost[k] = all as u16;
                        let falls = b.rock[d] != HOLLOW && self.is_weak(d);
                        waits += 1;
                        ring[all as usize % RING].push((d as u32, if c == from { d } else { first } as u32, soft + falls as u16));
                    }
                }
            }
            now.clear();
            ring[far as usize % RING] = now;
            if waits == 0 {
                return;
            }
        }
    }

    /// Would the roof over block c come down before long, if it were dug?
    pub fn is_weak(&self, c: usize) -> bool {
        let roof = self.below.roof(&self.map, c);
        roof.is_some_and(|rock| ROOF_STANDS[rock as usize] < 0.5 * ROOF_STANDS[GRANITE as usize])
    }

    /// Dug, under a weak roof, and without props.
    pub fn wants_props(&self, c: usize) -> bool {
        let b = &self.below;
        b.done[c] & (DUG_OUT | PROPPED) == DUG_OUT && b.rock[c] == HOLLOW && b.water[c] == 0 && self.is_weak(c)
    }

    /// Could something be laid in block c for good: a dead end that is dry, with a roof that holds, no ore in its walls that
    /// somebody would come for, and at least two blocks under the grass?
    pub fn is_a_room(&self, c: usize) -> bool {
        let b = &self.below;
        if !b.hollow(&self.map, c) || b.water[c] > 0 || b.out[c] == SHUT_IN || self.wants_props(c) || b.depth(&self.map, c) < 3 {
            return false;
        }
        let (mut ways, mut ore) = (0, false);
        b.around(c, |d, _| {
            ways += b.hollow(&self.map, d) as i32;
            ore |= b.rock[d] >= FIRST_LODE;
        });
        ways == 1 && !ore
    }

    /// The room that is reached first from behind the ways in within `reach` tiles of tile t, old mines and caves alike: the
    /// tile of its entrance, the block, and the ticks from the one to the other. `fits` may ask for more, such as room left.
    pub fn room_near(&self, t: usize, reach: i32, fits: impl Fn(usize) -> bool) -> Option<(usize, usize, u32)> {
        let (x, y) = self.map.grid.place(t);
        let far = |n: u32| {
            let (u, v) = self.map.grid.place(n as usize);
            (x - u).abs().max((y - v).abs())
        };
        let mut doors: Vec<&Door> = self.below.doors.iter().filter(|d| d.open && far(d.tile) <= reach).collect();
        doors.sort_by_key(|d| (far(d.tile), d.cell));
        doors.into_iter().find_map(|d| {
            let mut found = None;
            self.explore(d.cell as usize, -1.0, |c, ticks, _, _| {
                if self.is_a_room(c) && self.air_in(c) > 0.5 && fits(c) {
                    found = Some((d.tile as usize, c, ticks));
                }
                found.is_some()
            });
            found
        })
    }

    /// People have carried ore through here often, and there are no rails yet.
    pub fn wants_rails(&self, c: usize) -> bool {
        let b = &self.below;
        b.trod[c] >= TRAIL && b.done[c] & RAILS == 0 && b.rock[c] == HOLLOW && b.water[c] == 0
    }

    /// Can anybody know of the ore in this block? It shows in the wall of a hollow, or it stains the grass.
    fn is_known(&self, c: usize) -> bool {
        let b = &self.below;
        let (t, z) = b.place(c);
        if self.map.level[t] as i32 - z <= STAINS && b.stains[t] == b.rock[c] {
            return true;
        }
        let mut shows = false;
        b.around(c, |d, _| shows |= b.hollow(&self.map, d));
        shows
    }

    /// The ways in as they are now, and places to dig new ones. What is known behind those that were there stays known
    /// until somebody looks again.
    pub(super) fn list_doors(&mut self) {
        let b = &self.below;
        let mut doors: Vec<Door> = vec![];
        let mut add = |cell: u32, tile: u32, open: bool| {
            let mut door = b.doors.iter().find(|d| d.cell == cell).cloned().unwrap_or(Door {
                cell,
                tile,
                open,
                finds: [[NO_FIND; LODES.len()]; 2],
                bare: 0,
                trail: 0,
                looked: 0,
            });
            if door.open != open {
                door.looked = 0;
            }
            (door.tile, door.open) = (tile, open);
            doors.push(door);
        };
        for m in &b.mouths {
            add(m.cell, m.tile, true);
        }
        for &t in b.prospects.iter() {
            // Where people have heaped up earth on a peak there is no rock to begin at.
            let Some(c) = b.cell(t as usize, self.map.level[t as usize] as i32 - 1) else { continue };
            if b.rock[c] != HOLLOW {
                add(c as u32, t, false);
            }
        }
        self.below.doors = doors;
    }

    /// Somebody changed the ground at block c: whoever goes in near there finds other things.
    pub(super) fn forget_finds(&mut self, c: usize) {
        let b = &mut self.below;
        let (x, y) = b.grid.place(c % b.tiles());
        for door in &mut b.doors {
            let (dx, dy) = b.grid.place(door.tile as usize);
            if (dx - x).abs().max((dy - y).abs()) <= MINE_REACH {
                door.looked = 0;
            }
        }
    }

    /// Looks again behind one of the ways in where things have changed, if there is anybody about who could know of it.
    /// One at a time is soon enough.
    pub(crate) fn look_into_mines(&mut self) {
        if self.below.doors.iter().all(|d| d.looked == 2) {
            return;
        }
        let a = &self.agents;
        let grid = self.map.grid;
        // Nobody about who would dig, somebody with a pick of stone at most, or somebody with metal for one.
        let about = |d: &Door| {
            let (x, y) = grid.centre(d.tile as usize);
            let near = |i: usize| (a.x[i] - x).abs().max((a.y[i] - y).abs()) <= MINES_IN_MIND as f64 + 1.0;
            let fed = |i: usize| a.energy[i] >= THINKS_OF_MINES * a.cap[i];
            let there = (0..a.len()).filter(|&i| fed(i) && near(i) && self.could_dig(i));
            let most = there.map(|i| 1 + head_class(a.iron[i].max(a.pick_of[i]))).max().unwrap_or(0);
            let v = &self.villages;
            let ours = |&at: &u32| {
                let (u, w) = grid.centre(at as usize);
                (u - x).hypot(w - y) <= VILLAGE_REACH
            };
            most.max((0..v.len()).any(|k| v.number[k] >= 0 && ours(&v.tile[k])) as usize)
        };
        if let Some(k) = self.below.doors.iter().position(|d| d.looked < 2 && d.looked < about(d)) {
            self.look_behind(k, about(&self.below.doors[k]));
        }
    }

    /// Finds out what is to be had behind way in k.
    /// Which kinds of ore somebody knows of within reach of a way in.
    fn kinds_about(&self, cell: usize) -> [bool; LODES.len()] {
        let b = &self.below;
        let (x0, y0) = b.grid.place(cell % b.tiles());
        let wide = (x0 - MINE_REACH).max(0) as usize..((x0 + MINE_REACH + 1) as usize).min(b.grid.w);
        let mut known = [false; LODES.len()];
        for level in 0..STOREYS {
            for y in (y0 - MINE_REACH).max(0) as usize..((y0 + MINE_REACH + 1) as usize).min(b.grid.h) {
                let row = level * b.tiles() + y * b.grid.w;
                for c in row + wide.start..row + wide.end {
                    let rock = b.rock[c];
                    if rock >= FIRST_LODE && !known[(rock - FIRST_LODE) as usize] && self.is_known(c) {
                        known[(rock - FIRST_LODE) as usize] = true;
                    }
                }
            }
        }
        known
    }

    pub(crate) fn look_behind(&mut self, k: usize, picks: usize) {
        let (cell, open) = (self.below.doors[k].cell as usize, self.below.doors[k].open);
        let mut finds = [[NO_FIND; LODES.len()]; 2];
        let (mut bare, mut trail) = (0, 0);
        let first = if open { 0 } else { (BREAKS_IN[self.below.rock[cell] as usize]) as u32 };
        let shut = !open && !self.may_dig(cell);
        let known = if shut { [false; LODES.len()] } else { self.kinds_about(cell) };
        for (class, found) in finds.iter_mut().enumerate().take(picks).filter(|_| !shut) {
            // Once the nearest of each kind that is about and that such a pick can win is found, that is enough.
            let won = |l: &(usize, &Lode)| known[l.0] && TAKES_HEAD[l.1.what as usize] <= class as f64;
            let mut missing = LODES.iter().enumerate().filter(won).count();
            if missing == 0 {
                continue;
            }
            self.explore(cell, class as f64, |c, ticks, _, soft| {
                let rock = self.below.rock[c];
                if rock >= FIRST_LODE {
                    let kind = (rock - FIRST_LODE) as usize;
                    if found[kind].cell < 0 && self.is_known(c) {
                        found[kind] = Find { cell: c as i32, ticks: ticks + first, soft };
                        missing -= known[kind] as usize;
                    }
                }
                missing == 0
            });
        }
        if open && self.below.dug > 0 {
            self.explore(cell, -1.0, |c, _, _, _| {
                bare += self.wants_props(c) as u16;
                trail += self.wants_rails(c) as u16;
                false
            });
        }
        if picks < 2 {
            finds[1] = finds[0]; // better than nothing, until somebody looks who has one
        }
        let door = &mut self.below.doors[k];
        (door.finds, door.bare, door.trail, door.looked) = (finds, bare, trail, picks);
    }
}

impl World {
    /// Everything that can be known now, at once: for tests and trials.
    pub fn know_mines(&mut self) {
        for k in 0..self.below.doors.len() {
            if self.below.doors[k].looked < 2 {
                self.look_behind(k, 2);
            }
        }
    }

    /// The same, as far as i could be sent.
    pub fn know_mines_around(&mut self, i: usize) {
        let (x, y) = self.map.grid.place(self.tile(i));
        for k in 0..self.below.doors.len() {
            let (u, v) = self.map.grid.place(self.below.doors[k].tile as usize);
            if self.below.doors[k].looked < 2 && (x - u).abs().max((y - v).abs()) <= KNOWS_CAVES {
                self.look_behind(k, 2);
            }
        }
    }

    pub(crate) fn list_doors_first(&mut self) {
        if self.below.on {
            self.list_doors();
        }
    }
}
