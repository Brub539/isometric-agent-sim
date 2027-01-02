//! The wall around the center of a village: one row of squares outside the lane that runs around
//! its quarter of the plan, with a gate on each side where a lane goes out. Homes that stand in
//! that row are part of it. Once it is closed it grows, by the quarter where its people are robbed
//! the most.
//!
//! A village that has been robbed begins one by itself and pays for it load by load, like for any
//! other work. Its pieces are the same as all others (see works.rs): its own people and the animals
//! they lead go through the gates, and strangers climb, break the door, or stay outside. Nothing
//! here tells anybody to guard, to attack or to keep away.

use super::mines::Ware;
use super::Kind;
use crate::constants::*;
use crate::goals::Do;
use crate::simulation::World;

/// The wall of one village.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ring {
    /// The number of the village.
    pub of: i32,
    /// The first squares of the quarters that lie inside. None before it is begun. Whoever wants a
    /// longer wall adds one.
    pub around: Vec<(i32, i32)>,
    /// The tiles that it stands on, and which of them are gates.
    pub squares: Vec<(u32, bool)>,
    /// What strangers did to the village lately, blows at doors and thefts, and how much of it in
    /// which quarter.
    pub harm: f64,
    pub harmed: Vec<((i32, i32), f64)>,
    /// When it was begun, and when nothing was missing for the first time. -1: not yet.
    pub since: i32,
    pub closed: i32,
}

/// The first square of the quarter that a square lies in, or that the lane on its near sides
/// belongs to.
fn corner_of((x, y): (i32, i32)) -> (i32, i32) {
    (x - x.rem_euclid(BLOCK_WIDE) + 1, y - y.rem_euclid(BLOCK_DEEP) + 1)
}

/// What lies inside a wall around these quarters: they and the lanes around them.
fn inside(around: &[(i32, i32)], (x, y): (i32, i32)) -> bool {
    around.iter().any(|&(cx, cy)| {
        (cx - 1..cx + BLOCK_WIDE).contains(&x) && (cy - 1..cy + BLOCK_DEEP).contains(&y)
    })
}

/// Where a gate could be on each side of a quarter: the two lanes that go out there.
fn ways_out((x, y): (i32, i32)) -> [[(i32, i32); 2]; 4] {
    let (right, low) = (x + BLOCK_WIDE - 1, y + BLOCK_DEEP - 1);
    [
        [(right, y - 2), (x - 1, y - 2)],
        [(x - 1, low + 1), (right, low + 1)],
        [(x - 2, y - 1), (x - 2, low)],
        [(right + 1, low), (right + 1, y - 1)],
    ]
}

impl World {
    /// The wall of village v.
    pub fn ring(&self, v: usize) -> Option<&Ring> {
        let number = self.villages.number[v];
        self.rings.iter().find(|r| r.of == number && number >= 0)
    }

    /// What tile t is in the wall of a village: NO_RING, RING_WALL or RING_GATE.
    #[inline]
    pub fn ring_on(&self, t: usize) -> u8 {
        self.ring_at.get(t).copied().unwrap_or(NO_RING)
    }

    /// Does the wall of a village go over tile n, or beside it? Nobody lights a fire there.
    pub(super) fn beside_ring(&self, n: usize) -> bool {
        let mut beside = self.ring_on(n) != NO_RING;
        if self.has_rings {
            self.map.grid.sides(n, |m| beside |= self.ring_on(m) != NO_RING);
        }
        beside
    }

    /// Is there something missing of a wall on tile t, where somebody could build? A home there, or
    /// the sea, closes it.
    fn lacks_piece(&self, t: usize) -> bool {
        let free = self.map.kind[t] > FRESH
            && self.tiles.home[t] < 0
            && self.tiles.site[t] < 0
            && self.tiles.fire[t] <= 0;
        let (loads, door, gate) = self.work_on(t).map_or((0.0, 1.0, false), |k| {
            (self.works.wood[k] + self.works.stone[k], self.works.door[k], self.works.gate[k])
        });
        let meant = self.ring_on(t) == RING_GATE;
        free && (loads <= RING_LOADS - RING_WORN
            || loads > 0.0 && meant && (!gate || door < RING_DOOR))
    }

    /// Does anything stand on tile t of a wall that keeps strangers from walking in there?
    pub fn is_closed(&self, t: usize) -> bool {
        self.map.kind[t] <= FRESH
            || self.tiles.home[t] >= 0
            || self.work_on(t).is_some_and(|k| !self.works.gate[k] || self.works.door[k] > 0.0)
    }

    /// Pieces of the wall of village v at which there is something to do.
    pub fn ring_lacks(&self, v: usize) -> usize {
        self.ring(v)
            .map_or(0, |r| r.squares.iter().filter(|s| self.lacks_piece(s.0 as usize)).count())
    }

    /// The piece on which i goes on with the wall of the village whose hall stands on tile t: first
    /// where nothing stands, and of those the nearest that nobody is on the way to.
    pub(super) fn ring_piece(&self, i: usize, t: usize) -> Option<usize> {
        if !self.has_rings {
            return None;
        }
        let v = self.home_on(t).and_then(|h| usize::try_from(self.homes.village[h]).ok())?;
        let (a, (x, y)) = (&self.agents, self.map.grid.place(self.ground(i)));
        let taken = |n: u32| {
            (0..a.len()).any(|j| {
                j != i && a.goal[j] == WALL && a.goal_at[j] == n as i32 && a.energy[j] > 0.0
            })
        };
        let all = self
            .ring(v)?
            .squares
            .iter()
            .map(|s| s.0)
            .filter(|&n| self.lacks_piece(n as usize) && !taken(n));
        let far = |n: u32| {
            let (nx, ny) = self.map.grid.place(n as usize);
            (nx - x).abs().max((ny - y).abs())
        };
        let mut all: Vec<u32> = all.collect();
        all.sort_by_key(|&n| (self.rise(n as usize) > 0.0, far(n), n));
        let here = self.ground(i);
        let leads_there = |&n: &usize| n == here || self.way(i, here, n).is_some();
        all.into_iter().take(4).map(|n| n as usize).find(leads_there)
    }

    /// The village on whose wall i works: for pay, or because all who have a hand free were called.
    fn raises_for(&self, i: usize) -> Option<usize> {
        let called = || self.village_of(i).filter(|_| self.agents.chore[i] == WALL as i32);
        self.works_for(i).or_else(called).filter(|_| self.agents.goal[i] == WALL)
    }

    /// Does i work for the village whose wall goes over tile n?
    pub(crate) fn raises_ring(&self, i: usize, n: usize) -> bool {
        self.ring_on(n) != NO_RING
            && self
                .raises_for(i)
                .and_then(|v| self.ring(v))
                .is_some_and(|r| r.squares.iter().any(|s| s.0 as usize == n))
    }

    /// What i fetches for a piece of wall on tile n: wood, and for the wall of a village stone as
    /// well, whichever it has in less time.
    pub(crate) fn wall_ware(&self, i: usize, n: usize) -> Ware {
        if !self.raises_ring(i, n) {
            return Ware::Wood;
        }
        if let Some(has) = self.ware_of(i).filter(|w| matches!(w, Ware::Wood | Ware::Stone)) {
            return has;
        }
        let (t, edge) = (self.tile(i), self.edge(i));
        let (x, y) = self.map.grid.place(t);
        let takes = |from: &[i32], kind: usize| {
            let there = [from[t], from[n]].into_iter().find(|&m| m >= 0)?;
            let (a, b) = self.map.grid.place(there as usize);
            let way = (a - x).abs().max((b - y).abs()) as f64 * (2.0 + LOAD_SLOWS[kind]);
            Some(way + 1.0 / (WINNING[kind] + TOOL_WINNING[kind] * edge))
        };
        match (takes(&self.map.wood, 0), takes(&self.map.quarry, 1)) {
            (Some(wood), Some(stone)) if stone < wood => Ware::Stone,
            (None, Some(_)) => Ware::Stone,
            _ => Ware::Wood,
        }
    }

    /// How much of a load goes into the piece on tile n now.
    pub(crate) fn ring_takes(&self, n: usize) -> f64 {
        let had = self.work_on(n).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
        if had <= 0.0 {
            RING_BEGUN
        } else {
            (RING_LOADS - had).clamp(0.0, 1.0)
        }
    }

    /// Nothing is missing any more on the square of the wall that i is at.
    pub(crate) fn ring_is_whole(&self, i: usize, n: usize) -> bool {
        self.raises_ring(i, n) && !self.lacks_piece(n)
    }

    /// Whoever stands where a piece of the wall is to go steps back toward the hall first, and
    /// waits while others stand there.
    pub(crate) fn steps_off_ring(&self, i: usize, n: usize) -> Option<Do> {
        if self.raises_ring(i, n) && self.at_hand(self.ground(i), n) && self.in_use(i, n) {
            return Some(Do::Act(REST));
        }
        let in_the_way =
            self.ring_on(n) == RING_WALL && self.ground(i) == n && self.raises_ring(i, n);
        let hall = self
            .raises_for(i)
            .filter(|_| in_the_way)
            .and_then(|v| self.hall_of(v))
            .map(|h| self.homes.tile[h] as usize)?;
        self.step_towards(i, hall).map(Do::Act)
    }

    /// Can i set its load down there?
    pub(super) fn fits_ring(&self, i: usize, n: usize) -> bool {
        let good = matches!(self.ware_of(i), Some(Ware::Wood | Ware::Stone));
        good && self.agents.load[i] >= self.ring_takes(n) - 0.05
            && self.lacks_piece(n)
            && !self.map.floored(n)
            && !self.shuts_in(n, LOAD_RISE)
    }

    /// Does somebody but i, or an animal, stand on tile n? People walk there all the time, so that
    /// only counts once i is beside it.
    fn in_use(&self, i: usize, n: usize) -> bool {
        let (x, y) = self.map.grid.centre(n);
        let mut taken = false;
        self.crowd.each(x, y, 1.0, |j| {
            taken |= j != i && self.agents.energy[j] > 0.0 && self.ground(j) == n
        });
        self.game_near
            .each(x, y, 1.0, |a| taken |= self.animals.food[a] > 0.0 && self.animal_tile(a) == n);
        taken
    }

    /// Sets a load down on a square of the wall, or hangs a new door with it. What others had put
    /// there belongs to the village now.
    pub(super) fn lay_ring(&mut self, i: usize, n: usize) {
        let v = self.raises_for(i);
        let had = self.work_on(n).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
        let gate = self.ring_on(n) == RING_GATE;
        let some = self.ring_takes(n).min(self.agents.load[i]);
        self.agents.load[i] =
            if had < RING_LOADS - 1e-6 { self.agents.load[i] - some } else { 0.0 };
        if self.agents.load[i] < 0.1 {
            (self.agents.load[i], self.agents.cut[i]) = (0.0, 0.0);
        }
        let (wood, stone) = if self.agents.rock[i] { (0.0, some) } else { (some, 0.0) };
        self.pile_up(n, wood, stone, gate, Some(i).filter(|_| had <= 0.0));
        if let (Some(k), Some(v)) = (self.work_on(n), v) {
            let plain = self.works.gate[k] && !gate;
            self.works.village[k] = v as i32;
            if plain {
                self.works.gate[k] = false;
            }
            // Somebody else can open it from now on, and a door may have become a wall.
            self.way_changed(n);
        }
    }

    /// Strangers struck at a door of a village, or took something there. It remembers that for a
    /// while.
    pub(super) fn remembers_harm(&mut self, kind: Kind, who: i32, whom: i32, t: usize) {
        if !matches!(kind, Kind::Raided | Kind::Stole | Kind::Robbed) || self.rings.is_empty() {
            return;
        }
        let of =
            |uid: i32| self.row_of(uid).and_then(|i| usize::try_from(self.agents.village[i]).ok());
        let place = self.home_on(t).and_then(|h| usize::try_from(self.homes.village[h]).ok());
        let Some(v) = place.or_else(|| of(whom)).filter(|&v| of(who) != Some(v)) else { return };
        let number = self.villages.number[v];
        let at = corner_of(self.map.grid.place(t));
        for r in self.rings.iter_mut().filter(|r| r.of == number) {
            r.harm += 1.0;
            match r.harmed.iter_mut().find(|h| h.0 == at) {
                Some(h) => h.1 += 1.0,
                None => r.harmed.push((at, 1.0)),
            }
        }
    }

    /// Once in a while: which villages have a wall, where it goes, and whether it is closed.
    pub fn look_over_rings(&mut self) {
        if !self.has_rings {
            return;
        }
        let mut rings = std::mem::take(&mut self.rings);
        let stays = |w: &World, r: &Ring| {
            w.villages.number.contains(&r.of) && w.centers.iter().any(|c| c.of == r.of)
        };
        let lost: Vec<Ring> = rings.iter().filter(|r| !stays(self, r)).cloned().collect();
        rings.retain(|r| stays(self, r));
        // The gates of a village that is no more stand open.
        for (t, _) in lost.iter().flat_map(|r| r.squares.iter().filter(|s| s.1)) {
            if let Some(k) = self.work_on(*t as usize) {
                self.harm_door(k, 1.0);
            }
        }
        for v in 0..self.villages.len() {
            let number = self.villages.number[v];
            if number >= 0 && self.hall_of(v).is_some() && rings.iter().all(|r| r.of != number) {
                rings.push(Ring { of: number, since: -1, closed: -1, ..Ring::default() });
            }
        }
        let fades = 0.5f64.powf(self.every(VILLAGE_EVERY) as f64 / (HARM_FADES * DAY as f64));
        for r in &mut rings {
            r.harm *= fades;
            let corner = self.centers.iter().find(|c| c.of == r.of).map(|c| c.corner);
            r.harmed.iter_mut().for_each(|h| h.1 *= fades);
            r.harmed.retain(|h| h.1 > 0.1);
            if r.around.is_empty() && r.harm >= HARMED_ENOUGH {
                r.around.extend(corner);
                r.since = self.tick;
            } else if r.closed >= 0 {
                if let Some(next) = self.next_inside(r) {
                    (r.closed, r.since) = (-1, self.tick);
                    r.around.push(next);
                }
            }
            r.squares = self.squares_of_ring(&r.around);
        }
        self.ring_at.clear();
        self.ring_at.resize(self.map.kind.len(), NO_RING);
        for &(t, gate) in rings.iter().flat_map(|r| &r.squares) {
            self.ring_at[t as usize] = if gate { RING_GATE } else { RING_WALL };
        }
        for r in &mut rings {
            let whole =
                !r.squares.is_empty() && r.squares.iter().all(|s| self.is_closed(s.0 as usize));
            if r.closed < 0 && whole {
                r.closed = self.tick;
            }
        }
        self.rings = rings;
    }

    /// The quarter that a wall that is closed takes in next: of those that it touches, the one
    /// where its people are robbed the most for each square of wall that it would take.
    fn next_inside(&self, r: &Ring) -> Option<(i32, i32)> {
        if r.around.len() >= RING_MOST {
            return None;
        }
        let beside = |c: (i32, i32)| {
            r.around
                .iter()
                .any(|a| ((c.0 - a.0).abs() / BLOCK_WIDE).max((c.1 - a.1).abs() / BLOCK_DEEP) == 1)
                && !r.around.contains(&c)
        };
        let worth = |&(c, harm): &((i32, i32), f64)| {
            let with: Vec<(i32, i32)> = r.around.iter().copied().chain([c]).collect();
            let more = self
                .squares_of_ring(&with)
                .iter()
                .filter(|s| !self.is_closed(s.0 as usize))
                .count();
            harm / (4 + more) as f64
        };
        let all = r.harmed.iter().filter(|h| h.1 >= HARMED_ENOUGH && beside(h.0));
        all.max_by(|a, b| worth(a).total_cmp(&worth(b)).then(b.0.cmp(&a.0))).map(|h| h.0)
    }

    /// Does whoever has a home on tile `home` live inside the wall that the gate in row k of the
    /// works belongs to?
    pub(super) fn lives_inside(&self, home: i32, k: usize) -> bool {
        let Ok(home) = usize::try_from(home) else { return false };
        let t = self.works.tile[k];
        self.ring_on(t as usize) == RING_GATE
            && self.rings.iter().any(|r| {
                r.squares.iter().any(|s| s.0 == t) && inside(&r.around, self.map.grid.place(home))
            })
    }

    /// The squares of a wall around these quarters, and its gates: one on each side that looks out,
    /// where a lane goes through.
    fn squares_of_ring(&self, around: &[(i32, i32)]) -> Vec<(u32, bool)> {
        let grid = self.map.grid;
        let open = |s: (i32, i32)| {
            !inside(around, s)
                && grid
                    .tile(s.0, s.1)
                    .is_some_and(|t| self.map.kind[t] > FRESH && self.tiles.home[t] < 0)
        };
        let gates: Vec<(i32, i32)> = around
            .iter()
            .flat_map(|&c| ways_out(c))
            .filter_map(|side| side.into_iter().find(|&s| open(s)))
            .collect();
        let mut all = vec![];
        for &(cx, cy) in around {
            for s in (cy - 2..=cy + BLOCK_DEEP)
                .flat_map(|y| (cx - 2..=cx + BLOCK_WIDE).map(move |x| (x, y)))
            {
                let beside = [(0, 1), (1, 0), (0, -1), (-1, 0)]
                    .iter()
                    .any(|d| inside(around, (s.0 + d.0, s.1 + d.1)));
                if let Some(t) = grid.tile(s.0, s.1).filter(|_| beside && !inside(around, s)) {
                    if all.iter().all(|a: &(u32, bool)| a.0 != t as u32) {
                        all.push((t as u32, gates.contains(&s)));
                    }
                }
            }
        }
        all
    }

    /// The hall of village v, if there is a lot to do on its wall, and how many it calls for that.
    /// To raise it is work for all who have nothing of their own to do; to mend it is paid.
    pub(super) fn wall_work(&self, v: usize) -> Option<(usize, usize)> {
        let (h, lacks) = (self.hall_of(v).filter(|_| self.has_rings)?, self.ring_lacks(v));
        let most = (self.villages.grown[v] / GROWN_A_LOAD).max(1) as usize;
        (lacks as i32 > RING_AT_ONCE).then_some((self.homes.tile[h] as usize, lacks.min(most)))
    }

    /// Has the village of i been robbed lately?
    pub(super) fn fears_robbers(&self, i: usize) -> bool {
        self.village_of(i).and_then(|v| self.ring(v)).is_some_and(|r| r.harm >= HARMED_ENOUGH)
    }

    /// Is there still something to do on the wall of the village of i, whose hall stands on tile t?
    pub(super) fn goes_on_with_wall(&self, i: usize, t: usize) -> bool {
        self.village_of(i).is_some_and(|v| {
            self.hall_of(v).is_some_and(|h| self.homes.tile[h] as usize == t)
                && self.ring_lacks(v) > 0
        })
    }

    /// What village v offers for mending its wall: so many loads at a time.
    pub(super) fn offers_ring(
        &mut self,
        v: usize,
        i: usize,
        board: &[usize],
        pay: f64,
    ) -> Option<usize> {
        if !self.has_rings || board.iter().any(|&k| self.jobs.goal[k] == WALL) {
            return None;
        }
        let (h, lacks) = (self.hall_of(v)?, self.ring_lacks(v) as i32);
        if lacks <= 0 || lacks > RING_AT_ONCE {
            return None;
        }
        let most = (self.villages.grown[v] / GROWN_A_LOAD).clamp(1, RING_AT_ONCE);
        let t = self.homes.tile[h] as usize;
        self.offer_work(
            i,
            WALL,
            t,
            None,
            pay * super::council::usual(WALL).1,
            false,
            lacks.min(most),
        )
    }

    /// For trials: the wall of village v goes around these quarters from now on, or nowhere.
    pub fn set_ring(&mut self, v: usize, around: Vec<(i32, i32)>) {
        let number = self.villages.number[v];
        self.look_over_rings();
        for (t, _) in self.ring(v).map_or(vec![], |r| r.squares.clone()) {
            self.pile_up(t as usize, -MOST_LOADS, -MOST_LOADS, false, None);
        }
        self.rings
            .iter_mut()
            .filter(|r| r.of == number)
            .for_each(|r| (r.around, r.closed) = (around.clone(), -1));
        self.look_over_rings();
    }

    /// For trials and tests: the whole wall of village v at once, as if it had been built.
    pub fn give_ring(&mut self, v: usize) -> bool {
        let number = self.villages.number[v];
        self.look_over_rings();
        let Some(r) = self.rings.iter_mut().find(|r| r.of == number) else { return false };
        r.harm += 2.0 * HARMED_ENOUGH;
        self.look_over_rings();
        for (t, gate) in self.ring(v).map_or(vec![], |r| r.squares.clone()) {
            let t = t as usize;
            if self.lacks_piece(t) {
                self.set_trees(t, 0.0);
                self.pile_up(t, RING_LOADS, 0.0, gate, None);
                let k = self.work_on(t).unwrap();
                self.works.village[k] = v as i32;
                self.way_changed(t);
            }
        }
        self.look_over_rings();
        self.ring(v).is_some_and(|r| r.closed >= 0)
    }
}
