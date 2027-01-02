//! Copper from below becomes kettles. What is boiled in one loses its poison, and one fire cooks for the whole house.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The home with a kettle or a pot out of which i eats here, its own or the store of its village, and how much of the poison that
    /// boils out. It takes some of the firewood there, twigs from nearby, or a fire that burns already.
    pub fn pot_for(&self, i: usize) -> Option<(usize, f64)> {
        if !self.kettles && !self.pots {
            return None;
        }
        let own = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        let (x, y) = self.map.grid.place(self.tile(i));
        let here = |h: &usize| {
            let (u, v) = self.map.grid.place(self.homes.tile[*h] as usize);
            (x - u).abs().max((y - v).abs()) <= KETTLE_REACH
        };
        let cooks = |h: usize| {
            let copper = self.kettles && self.homes.kettle[h] > 0.0;
            if copper { Some(KETTLE_SAFER) } else { (self.pots && self.homes.pot[h] > 0.0).then_some(POT_SAFER) }
        };
        let fits = |h: &usize| cooks(*h).is_some() && here(h);
        // Without a pile of wood, twigs do, as long as trees stand near the home.
        let twigs = |h: usize| {
            let t = self.homes.tile[h] as usize;
            usize::try_from(self.map.wood[t]).is_ok_and(|n| {
                let ((a, b), (u, v)) = (self.map.grid.place(t), self.map.grid.place(n));
                (a - u).abs().max((b - v).abs()) <= TWIGS_NEAR
            })
        };
        let warm = |h: &usize| self.homes.wood[*h] > 0.0 || twigs(*h) || self.fire_near(self.agents.x[i], self.agents.y[i]);
        let store = || self.village_of(i).and_then(|v| self.storehouse(v));
        own.filter(fits).or_else(|| store().filter(fits)).filter(warm).and_then(|h| cooks(h).map(|safer| (h, safer)))
    }

    /// Homes that would like a kettle from i: its own first, then the store and the others of the village, the nearest first.
    pub(crate) fn lack_kettles(&self, i: usize) -> Vec<usize> {
        let (t, village) = (self.tile(i), self.village_of(i));
        let (x, y) = self.map.grid.centre(t);
        let mut all: Vec<(i64, usize)> = (0..self.homes.len())
            .filter(|&h| self.homes.strength[h] >= WINDBREAK && self.homes.kettle[h] < 0.1)
            .filter_map(|h| {
                let n = self.homes.tile[h] as usize;
                let (u, v) = self.map.grid.centre(n);
                let away = (x - u).hypot(y - v);
                let own = self.agents.home[i] == n as i32;
                let ours = || village.is_some_and(|k| self.storehouse(k) == Some(h) || self.lives_in(h, k));
                (away <= BLADES_REACH && (own || ours())).then_some((if own { -1 } else { (away * 100.0) as i64 }, h))
            })
            .collect();
        all.sort_unstable();
        all.into_iter().map(|(_, h)| h).collect()
    }

    /// Does anybody of village k live in home h?
    pub(crate) fn lives_in(&self, h: usize, k: usize) -> bool {
        let (a, t) = (&self.agents, self.homes.tile[h] as i32);
        (0..a.len()).any(|j| a.home[j] == t && a.energy[j] > 0.0 && self.village_of(j) == Some(k))
    }

    /// Hands out the kettles of one load of copper, if anybody wants one.
    pub(crate) fn make_kettles(&mut self, i: usize) -> bool {
        let who = self.lack_kettles(i);
        for &h in who.iter().take(KETTLES) {
            self.homes.kettle[h] = 1.0;
        }
        !who.is_empty()
    }

    /// Does nobody live in home h any more? A store belongs to all.
    pub(crate) fn is_left(&self, h: usize) -> bool {
        let (a, t) = (&self.agents, self.homes.tile[h] as i32);
        self.store_of(h).is_none() && !(0..a.len()).any(|j| a.home[j] == t && a.energy[j] > 0.0)
    }

    /// Nobody leaves metal behind: the kettle of a home that is given up or falls down goes to a home that has none and
    /// where somebody lives, of the same family if there is one, or else the nearest.
    pub(crate) fn hand_on_kettle(&mut self, h: usize) {
        if self.homes.kettle[h] <= 0.0 {
            return;
        }
        let (x, y) = self.map.grid.centre(self.homes.tile[h] as usize);
        let to = (0..self.homes.len()).filter(|&k| k != h && self.homes.strength[k] >= WINDBREAK && self.homes.kettle[k] < 0.1);
        let to = to.filter_map(|k| {
            let (u, v) = self.map.grid.centre(self.homes.tile[k] as usize);
            let away = (x - u).hypot(y - v);
            let kin = self.homes.house[k] == self.homes.house[h];
            (away <= BLADES_REACH && !self.is_left(k)).then_some((!kin, (away * 100.0) as i64, k))
        });
        if let Some((_, _, k)) = to.min() {
            self.homes.kettle[k] = std::mem::take(&mut self.homes.kettle[h]);
        }
    }
}
