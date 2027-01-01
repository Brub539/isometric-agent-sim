//! Level ground for what takes several squares. A building stands on one height, so its squares are chosen that
//! way. Where that can't be, whoever builds digs the high ones down and fills the low ones up, load by load.

use super::squares::{Plot, Why};
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// How many loads of earth tile t is above this height, in half levels (below 0: how many it lacks), or None
    /// if people cannot bring it there.
    pub(crate) fn off_level(&self, t: usize, target: i32) -> Option<i32> {
        let over = self.map.lies(t) - target;
        if over == 0 {
            return Some(0);
        }
        let map = &self.map;
        let soft = !matches!(map.kind[t], SEA | FRESH | FOREST | ROCK | SNOW) && map.mines[t] == super::mines::NONE;
        let dug = map.dug[t] as i32 - over;
        let bare = map.props[t] == 0 && self.tiles.fire[t] <= 0 && self.tiles.work[t] < 0 && self.tiles.site[t] < 0;
        let most = MOST_EARTH as i32;
        let floor = target >= 2;
        (self.set.has(EARTHWORKS) && soft && bare && floor && (-most..=most).contains(&dug)).then_some(over)
    }

    /// The squares that hut h would take as a house, and how many loads of earth have to be moved for that: 0 where the
    /// ground is level. None if there is no room.
    pub fn house_plan(&self, h: usize) -> Option<(Plot, i32)> {
        let old = self.plot_of(h);
        if let Some(plot) = self.grown_plot(A_HOUSE, old, Some(h), 0) {
            return Some((plot, 0));
        }
        if !self.levels {
            return None;
        }
        let plot = self.grown_plot(A_HOUSE, old, Some(h), LEVELS_HOUSE)?;
        self.loads_for(A_HOUSE, plot, Some(h), LEVELS_HOUSE).ok().map(|loads| (plot, loads))
    }

    /// Has the ground to be levelled before anything more can be done for home h?
    pub fn must_level(&self, h: usize) -> bool {
        let hut = self.homes.strength[h] >= SOUND_HUT - SLIGHT && self.homes.strength[h] < HOUSE;
        self.levels && self.on_grid && hut && self.house_plan(h).is_some_and(|(_, loads)| loads > 0)
    }

    /// The squares of the field on tile t that lie a little higher or lower than it, and by how much, those first that
    /// are higher. What grows there wild is dug up with the rest.
    pub fn uneven_field(&self, t: usize) -> Vec<(usize, i32)> {
        if !self.on_grid || !self.levels || !self.is_field(t) {
            return vec![];
        }
        let free = |n: usize| {
            n != t
                && self.map.kind[n] > FRESH
                && !self.is_field(n)
                && self.carries_plant(n)
                && self.why_not(A_FIELD, n, None) == Why::Free
                && !self.litters(n)
        };
        let off = |n: usize| self.off_level(n, self.map.lies(t)).filter(|o| (1..=LEVELS_FIELD).contains(&o.abs()));
        let mut all: Vec<(usize, i32)> =
            self.block_of_field(t).filter(|&n| free(n)).filter_map(|n| off(n).map(|o| (n, o))).collect();
        all.sort_by_key(|&(n, o)| (-o, n));
        all
    }
}
