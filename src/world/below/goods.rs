//! What comes out of the ground becomes goods like any other (see world/goods.rs): which one each kind of ore is, and
//! where some lies in the open for whoever comes by.

use super::*;
use crate::world::goods::Spot;
use crate::world::owners::{Right, Whose};

/// Each kind of ore as a good, from FIRST_LODE on, and how much of that a load is.
const ORES: [(Good, f64); LODES.len()] = [
    (Good::Clay, 1.0),
    (Good::Flint, 1.0),
    (Good::Coal, 1.0),
    (Good::Copper, 1.0),
    (Good::Iron, 1.0),
    (Good::Salt, POUCHES),
    (Good::Gold, POUCHES),
    (Good::Gems, POUCHES),
];

fn ore(lode: u8) -> (Good, f64) {
    ORES[(lode - FIRST_LODE) as usize]
}

impl World {
    /// Loads of this ore that lie on tile t, in the open or in the home there.
    pub fn ore_at(&self, lode: u8, t: usize) -> f64 {
        let (good, each) = ore(lode);
        self.amount(good, self.spot_on(t)) / each
    }

    /// i lays so many loads of it down there, as far as there is room. In the open it is still its own, or its village's if
    /// that sent it.
    pub fn lay_ore(&mut self, lode: u8, t: usize, some: f64, whose: Whose) {
        let (good, each) = ore(lode);
        self.put_goods(good, self.spot_on(t), some * each, whose);
        self.count_heaps();
    }

    pub fn take_ore(&mut self, lode: u8, t: usize, some: f64) -> f64 {
        let (good, each) = ore(lode);
        let took = self.take_goods(good, self.spot_on(t), some * each);
        self.count_heaps();
        took / each
    }

    pub(crate) fn whose_ore(&self, i: usize) -> Whose {
        let sent = self.agents.sent[i] || self.agents.job[i] >= 0;
        match self.village_of(i).filter(|_| sent) {
            Some(v) => Whose::Village(self.villages.number[v]),
            None => Whose::Person(self.agents.uid[i]),
        }
    }

    /// The ore that lies in the open, half a load of each at least: the tile, the kind and whose it is.
    pub fn ore_lying(&self) -> impl Iterator<Item = (u32, u8, Whose)> + '_ {
        self.lots.iter().filter_map(|l| {
            let Spot::Ground(t) = l.spot else { return None };
            let k = ORES.iter().position(|&(good, each)| good == l.good && l.amount >= 0.5 * each)?;
            Some((t as u32, FIRST_LODE + k as u8, Whose::from(l.whose)))
        })
    }

    /// Those of it that i may go on with.
    pub fn ore_for(&self, i: usize) -> impl Iterator<Item = (u32, u8)> + '_ {
        let all = self.ore_lying().filter(move |&(_, _, whose)| self.right(i, whose) != Right::Theirs);
        all.map(|(t, lode, _)| (t, lode))
    }

    /// All that came out of the ground and lies somewhere, as numbers for whoever draws it: the tile, then the loads of
    /// each kind.
    pub(crate) fn count_heaps(&mut self) {
        let mut heaps: Vec<f32> = vec![];
        for l in &self.lots {
            let (Spot::Ground(t) | Spot::Home(t)) = l.spot else { continue };
            let Some(k) = ORES.iter().position(|o| o.0 == l.good) else { continue };
            let row = heaps.chunks(LODES.len() + 1).position(|row| row[0] == t as f32).unwrap_or_else(|| {
                heaps.push(t as f32);
                heaps.extend([0.0; LODES.len()]);
                heaps.len() / (LODES.len() + 1) - 1
            });
            heaps[row * (LODES.len() + 1) + 1 + k] = (l.amount / ORES[k].1) as f32;
        }
        if heaps != self.below.heaps {
            self.below.heaps = heaps;
            self.below.news += 1;
        }
    }
}
