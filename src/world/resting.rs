//! The ground that people set aside for their dead. Whoever buries somebody near homes that have none yet picks the
//! place: near enough to carry a body there, away from every door, from fields and from water. Nobody builds there, and
//! nobody sows or tends anything. It fills up grave by grave, another goes beside it, and once homes have come too close, or it cannot be used
//! any more, it is given up.

use crate::constants::*;
use crate::simulation::World;

/// A piece of ground for the dead: one quarter between the lanes of a village.
#[derive(Clone, Debug, Default)]
pub struct Resting {
    /// Its squares, and the middle of them.
    pub tiles: Vec<u32>,
    pub middle: (f64, f64),
    pub since: i32,
    /// How many have been laid here.
    pub laid: u32,
    /// Bodies are still brought here.
    pub open: bool,
}

impl World {
    /// The piece of ground that bodies from tile t are brought to, if there is one near with room left.
    pub fn resting_near(&self, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.centre(t);
        let far = |r: &Resting| (r.middle.0 - x).hypot(r.middle.1 - y);
        let fit = self.resting.iter().enumerate().filter(|(_, r)| r.open && far(r) <= BROUGHT_FROM);
        let mut near: Vec<(f64, usize)> = fit.map(|(k, r)| (far(r), k)).collect();
        near.sort_by(|p, q| p.0.total_cmp(&q.0));
        near.into_iter().map(|n| n.1).find(|&k| self.spot_in(k, t).is_some())
    }

    /// The nearest square there for a grave, seen from t, on which nobody lies yet.
    pub fn spot_in(&self, k: usize, t: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(t);
        let far = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            (u - x).pow(2) + (v - y).pow(2)
        };
        let taken: Vec<usize> = self.unburied().filter(|&b| self.bodies.by[b] < 0 && self.bodies.what[b] == A_PERSON).map(|b| self.lies_at(b)).collect();
        let free = self.resting[k].tiles.iter().map(|&n| n as usize);
        free.filter(|&n| self.takes_grave(n) && (n == t || !taken.contains(&n))).min_by_key(|&n| (far(n), n))
    }

    /// Where a body that lies on tile t is brought: to the ground of those who live there. If they have none, i sets
    /// some aside. None if nobody lives near, or nothing is fit for it.
    pub(crate) fn brought_to(&mut self, i: usize, t: usize) -> Option<usize> {
        if !self.rests {
            return None;
        }
        let k = self.resting_near(t).or_else(|| self.set_aside(i, t))?;
        self.spot_in(k, t)
    }

    /// How many homes that somebody lives in belong to the same place as tile t.
    pub(super) fn homes_around(&self, t: usize) -> usize {
        let (x, y) = self.map.grid.centre(t);
        let lived = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0 && self.homes.owner[h] >= 0);
        lived.map(|h| self.map.grid.centre(self.homes.tile[h] as usize)).filter(|(hx, hy)| (hx - x).hypot(hy - y) <= OF_ONE_PLACE).count()
    }

    /// i picks ground for the dead of those who live around tile t.
    fn set_aside(&mut self, i: usize, t: usize) -> Option<usize> {
        let grid = self.map.grid;
        let (x, y) = grid.centre(t);
        let lived = |h: &usize| self.homes.strength[*h] > 0.0 && self.homes.owner[*h] >= 0;
        let homes: Vec<(f64, f64)> = (0..self.homes.len()).filter(lived).map(|h| grid.centre(self.homes.tile[h] as usize)).collect();
        if self.homes_around(t) < HOMES_WITH_GROUND {
            return None;
        }
        let (px, py) = grid.place(t);
        let (qx, qy) = (px.div_euclid(QUARTER[0]), py.div_euclid(QUARTER[1]));
        let round = (BROUGHT_FROM / QUARTER[1] as f64) as i32;
        let mut best: Option<(f64, Vec<u32>, (f64, f64))> = None;
        for (a, b) in (-round..=round).flat_map(|b| (-round..=round).map(move |a| (a, b))) {
            let (cx, cy) = ((qx + a) * QUARTER[0], (qy + b) * QUARTER[1]);
            let middle = (cx as f64 + QUARTER[0] as f64 / 2.0 + 0.5, cy as f64 + QUARTER[1] as f64 / 2.0 + 0.5);
            let far = (middle.0 - x).hypot(middle.1 - y);
            let door = homes.iter().map(|(hx, hy)| (hx - middle.0).hypot(hy - middle.1)).fold(f64::INFINITY, f64::min);
            if far > BROUGHT_FROM || door < FROM_DOORS || best.as_ref().is_some_and(|b| b.0 <= far) {
                continue;
            }
            // Nobody gives up a field for it, or lays the dead right beside one.
            let around = (-1..=QUARTER[1]).flat_map(|dy| (-1..=QUARTER[0]).map(move |dx| (cx + dx, cy + dy)));
            if around.filter_map(|(u, v)| grid.tile(u, v)).any(|n| self.tended(n)) {
                continue;
            }
            // The first column and the first row of a quarter are lanes.
            let squares = (1..QUARTER[1]).flat_map(|dy| (1..QUARTER[0]).map(move |dx| (cx + dx, cy + dy)));
            let tiles: Vec<u32> = squares.filter_map(|(u, v)| grid.tile(u, v)).filter(|&n| self.takes_grave(n) && !self.tiles.rest[n]).map(|n| n as u32).collect();
            if tiles.len() < ROOM_FOR_DEAD {
                continue;
            }
            if self.way(i, t, tiles[tiles.len() / 2] as usize).is_some() {
                best = Some((far, tiles, middle));
            }
        }
        let (_, tiles, middle) = best?;
        tiles.iter().for_each(|&n| self.tiles.rest[n as usize] = true);
        self.takes_quarter(tiles[0] as usize, GRAVES);
        self.note(super::Kind::SetAside, self.agents.uid[i], -1, tiles[tiles.len() / 2] as usize);
        let new = Resting { tiles, middle, since: self.tick, laid: 0, open: true };
        // A piece that was given up leaves its place to the next.
        match self.resting.iter().position(|r| r.tiles.is_empty()) {
            Some(k) => self.resting[k] = new,
            None => self.resting.push(new),
        }
        Some(self.resting.iter().position(|r| r.middle == middle).unwrap())
    }

    /// Does somebody work the ground of tile t, or fence it in, or look after what grows on it?
    fn tended(&self, t: usize) -> bool {
        self.is_field(t) || self.pen_around(t).is_some() || usize::try_from(self.tiles.plant_at[t]).is_ok_and(|f| self.plants.care[f] >= CARE)
    }

    /// Is tile t within a piece of ground for the dead, its lanes and the squares between the graves too? Nobody digs,
    /// sows or tends anything there.
    pub fn among_graves(&self, t: usize) -> bool {
        if self.resting.is_empty() {
            return false;
        }
        let (x, y) = self.map.grid.centre(t);
        let [wide, deep] = QUARTER.map(|n| n as f64 / 2.0);
        self.resting.iter().any(|r| !r.tiles.is_empty() && (x - r.middle.0).abs() <= wide && (y - r.middle.1).abs() <= deep)
    }

    /// Ground that homes have come close to takes no more of the dead, and once nobody lies there it is like any other.
    pub(crate) fn see_to_resting(&mut self) {
        if self.resting.is_empty() || self.tick % (DAY / 4) != 0 {
            return;
        }
        for k in 0..self.resting.len() {
            if self.resting[k].tiles.is_empty() {
                continue;
            }
            let (x, y) = self.resting[k].middle;
            let homes = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0 && self.homes.owner[h] >= 0);
            let (mut door, mut around) = (f64::INFINITY, 0);
            for (hx, hy) in homes.map(|h| self.map.grid.centre(self.homes.tile[h] as usize)) {
                let far = (hx - x).hypot(hy - y);
                (door, around) = (door.min(far), around + (far <= BROUGHT_FROM) as usize);
            }
            let r = &self.resting[k];
            let graves = r.tiles.iter().filter(|&&n| self.tiles.grave[n as usize]).count();
            self.resting[k].open = door >= FROM_DOORS - 1.0 && around > 0;
            if !self.resting[k].open && graves == 0 {
                let r = std::mem::take(&mut self.resting[k]);
                r.tiles.iter().for_each(|&n| self.tiles.rest[n as usize] = false);
                if self.meant_for(r.tiles[0] as usize) == GRAVES {
                    self.give_up_quarter(r.tiles[0] as usize);
                }
            }
        }
    }

    /// Somebody was laid to rest on tile t.
    pub(super) fn laid_here(&mut self, t: usize) {
        if let Some(r) = self.resting.iter_mut().find(|r| r.tiles.contains(&(t as u32))) {
            r.laid += 1;
        }
    }
}
