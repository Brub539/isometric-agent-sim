//! Where goods are and whose, whatever they are and wherever that is: in hands, on the ground, at a home, a store or a
//! workshop. What has a column of its own is read and written there; everything else lies in `World::lots`.
//! Nothing is made or lost here but by `put_goods` and `take_goods`, and `move_goods` moves things from one place to the next.

use super::mines::Ware;
use super::owners::Whose;
use crate::constants::*;
use crate::simulation::World;

/// A place where goods can be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    /// With somebody, by uid.
    Hands(i32),
    /// In the open, by tile.
    Ground(usize),
    /// At a home, a store or a workshop, by the tile that this stands on.
    Home(usize),
}

impl Spot {
    /// As one number, for tables: -1 is nowhere.
    pub fn code(self) -> i32 {
        match self {
            Spot::Hands(uid) => uid << 2,
            Spot::Ground(t) => (t as i32) << 2 | 1,
            Spot::Home(t) => (t as i32) << 2 | 2,
        }
    }

    pub fn from(code: i32) -> Option<Spot> {
        let n = code >> 2;
        (code >= 0).then_some(match code & 3 {
            0 => Spot::Hands(n),
            1 => Spot::Ground(n as usize),
            _ => Spot::Home(n as usize),
        })
    }
}

/// Goods without a column of their own.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lot {
    pub spot: Spot,
    pub good: Good,
    pub amount: f64,
    /// Whose it is, see `Whose::code`. What lies at a home is the household's, whatever stands here.
    pub whose: i32,
}

/// How a load of it is called on a shoulder, where it goes there as one: `agents.load`.
fn shouldered(good: Good) -> Option<Ware> {
    if good == Good::Coal { Some(Ware::Coal) } else { ware(good) }
}

/// The same for what lies in heaps with a column of its own.
fn ware(good: Good) -> Option<Ware> {
    match good {
        Good::Wood => Some(Ware::Wood),
        Good::Stone => Some(Ware::Stone),
        Good::Ore => Some(Ware::Ore),
        Good::Earth => Some(Ware::Earth),
        _ => None,
    }
}

impl World {
    /// The place on tile t: the home that stands there, or else the ground.
    pub fn spot_on(&self, t: usize) -> Spot {
        self.home_on(t).map_or(Spot::Ground(t), |h| Spot::Home(self.homes.tile[h] as usize))
    }

    /// The tile of a place, if it is anywhere.
    pub fn tile_of(&self, spot: Spot) -> Option<usize> {
        match spot {
            Spot::Hands(uid) => self.row_of(uid).map(|i| self.tile(i)),
            Spot::Ground(t) | Spot::Home(t) => Some(t),
        }
    }

    fn lot(&self, good: Good, spot: Spot) -> Option<usize> {
        self.lots.iter().position(|l| l.good == good && l.spot == spot)
    }

    /// How much of a good is there.
    pub fn amount(&self, good: Good, spot: Spot) -> f64 {
        let lies = || self.lot(good, spot).map_or(0.0, |k| self.lots[k].amount);
        match (spot, good) {
            (Spot::Hands(uid), Good::Gear) => self.row_of(uid).map_or(0.0, |i| (self.agents.bundle[i] != [0.0; 4]) as u8 as f64),
            (Spot::Ground(t) | Spot::Home(t), Good::Gear) => {
                let any = |k: usize| self.arms.spear[k] + self.arms.bow[k] + self.arms.shield[k] > 0.0;
                self.arms_on(t).is_some_and(any) as u8 as f64
            }
            (Spot::Hands(uid), _) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                match (good, shouldered(good)) {
                    (Good::Food, _) => self.agents.held[i],
                    (Good::Salt, _) => self.agents.salt[i],
                    (_, Some(w)) => if self.ware_of(i) == Some(w) { self.agents.load[i] } else { 0.0 },
                    _ => lies(),
                }
            }
            (Spot::Ground(t) | Spot::Home(t), Good::Food) => self.tiles.pile[t],
            (Spot::Home(t), Good::Wood) => self.home_on(t).map_or(0.0, |h| self.homes.wood[h]) + self.tiles.heap_wood[t],
            (Spot::Home(t), Good::Barrel) => self.home_on(t).map_or(0.0, |h| self.homes.barrels[h].floor()),
            (Spot::Home(t), Good::Salt) => self.home_on(t).map_or(0.0, |h| self.homes.salt[h]) + lies(),
            (Spot::Ground(t) | Spot::Home(t), _) => ware(good).map_or_else(lies, |w| self.heap_of(w, t)),
        }
    }

    /// How much more of a good finds room there.
    pub fn room_for(&self, good: Good, spot: Spot) -> f64 {
        let kind = good.info();
        let has = self.amount(good, spot);
        match spot {
            Spot::Hands(uid) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                match kind.carried {
                    Carried::Arms => (self.arms_full(i) - has).max(0.0),
                    Carried::Pouch => (1.0 - has).max(0.0),
                    Carried::Shoulder if has <= 0.0 && !self.has_free_shoulder(i) => 0.0,
                    Carried::Shoulder => (1.0 - has).max(0.0),
                }
            }
            Spot::Ground(t) if self.map.kind[t] <= FRESH && !self.map.floored(t) => 0.0,
            Spot::Home(_) if good == Good::Gear => 1.0,
            Spot::Home(t) if good == Good::Barrel => BARRELS - self.home_on(t).map_or(BARRELS, |h| self.homes.barrels[h].ceil()),
            Spot::Home(_) if good == Good::Wood => (WOODPILE + HEAP - has).max(0.0),
            _ => (kind.heap - has).max(0.0),
        }
    }

    /// Does i carry nothing on its shoulder?
    pub fn has_free_shoulder(&self, i: usize) -> bool {
        let mine = Spot::Hands(self.agents.uid[i]);
        self.agents.load[i] <= 0.0 && self.agents.bundle[i] == [0.0; 4] && !self.lots.iter().any(|l| l.spot == mine && l.good.info().carried == Carried::Shoulder)
    }

    /// Whose a good is that is there.
    pub fn whose(&self, good: Good, spot: Spot) -> Whose {
        let lies = || self.lot(good, spot).map_or(Whose::Nobody, |k| Whose::from(self.lots[k].whose));
        match spot {
            Spot::Hands(uid) => match self.row_of(uid) {
                Some(i) if good == Good::Food => self.whose_held(i),
                Some(i) if shouldered(good).is_some() => match Whose::from(self.agents.load_whose[i]) {
                    Whose::Nobody => Whose::Person(uid),
                    other => other,
                },
                _ => lies(),
            },
            Spot::Home(t) => self.home_on(t).map_or(Whose::Nobody, |h| self.whose_home(h)),
            Spot::Ground(t) if good == Good::Food => self.whose_heap(t),
            Spot::Ground(t) if ware(good).is_some() => Whose::from(self.tiles.heap_whose[t]),
            Spot::Ground(_) => lies(),
        }
    }

    /// Puts so much of a good there, as far as there is room, and returns how much that was. Food has more to it than an
    /// amount: that goes by `lay_for`.
    pub fn put_goods(&mut self, good: Good, spot: Spot, some: f64, whose: Whose) -> f64 {
        let some = some.min(self.room_for(good, spot));
        if some <= 0.0 || good == Good::Food {
            return 0.0;
        }
        match (spot, if matches!(spot, Spot::Hands(_)) { shouldered(good) } else { ware(good) }) {
            (Spot::Hands(uid), Some(w)) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                let a = &mut self.agents;
                a.load[i] += some;
                (a.rock[i], a.ore[i], a.earth[i]) = (!matches!(w, Ware::Wood | Ware::Coal), w == Ware::Ore, w == Ware::Earth);
                a.coal[i] = w == Ware::Coal;
                a.load_whose[i] = whose.code();
            }
            (Spot::Hands(uid), _) if good == Good::Salt => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                self.agents.salt[i] += some;
            }
            (Spot::Home(t), _) if good == Good::Barrel => {
                let Some(h) = self.home_on(t) else { return 0.0 };
                self.homes.barrels[h] += some;
            }
            (Spot::Home(t), _) if good == Good::Wood => {
                let Some(h) = self.home_on(t) else { return 0.0 };
                // A home that is being built has no firewood yet: that is for its walls.
                let begun = self.maintains && self.homes.strength[h] < HUT;
                let by_the_wall = if begun { 0.0 } else { some.min((WOODPILE - self.homes.wood[h]).max(0.0)) };
                self.homes.wood[h] += by_the_wall;
                self.add_to_heap(Ware::Wood, t, some - by_the_wall, 0.0);
            }
            (Spot::Ground(t) | Spot::Home(t), Some(w)) => {
                self.add_to_heap(w, t, some, 0.0);
                self.tiles.heap_whose[t] = whose.code();
            }
            _ => match self.lot(good, spot) {
                Some(k) => self.lots[k].amount += some,
                None => self.lots.push(Lot { spot, good, amount: some, whose: whose.code() }),
            },
        }
        some
    }

    /// Takes up to so much of a good away from there, and returns how much that was. Not for food, see `move_goods`.
    pub fn take_goods(&mut self, good: Good, spot: Spot, most: f64) -> f64 {
        let some = most.min(self.amount(good, spot));
        if some <= 0.0 || good == Good::Food {
            return 0.0;
        }
        match (spot, if matches!(spot, Spot::Hands(_)) { shouldered(good) } else { ware(good) }) {
            (Spot::Hands(uid), Some(_)) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                let a = &mut self.agents;
                a.load[i] -= some;
                if a.load[i] < 1e-6 {
                    (a.load[i], a.cut[i], a.rock[i], a.ore[i], a.earth[i], a.load_whose[i]) = (0.0, 0.0, false, false, false, 0);
                    a.coal[i] = false;
                }
            }
            (Spot::Hands(uid), _) if good == Good::Salt => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                self.agents.salt[i] -= some;
            }
            (Spot::Home(t), _) if good == Good::Barrel => {
                let Some(h) = self.home_on(t) else { return 0.0 };
                self.homes.barrels[h] = (self.homes.barrels[h] - some).max(0.0);
            }
            (Spot::Home(t), _) if good == Good::Wood => {
                let Some(h) = self.home_on(t) else { return 0.0 };
                let loose = self.off_the_heap(Ware::Wood, t, some).0;
                self.homes.wood[h] = (self.homes.wood[h] - (some - loose)).max(0.0);
            }
            (Spot::Ground(t) | Spot::Home(t), Some(w)) => return self.off_the_heap(w, t, some).0,
            _ => {
                // What is rubbed into the food already goes last.
                let Some(k) = self.lot(good, spot) else {
                    let Some(h) = self.home_on(self.tile_of(spot).unwrap_or(0)).filter(|_| good == Good::Salt && matches!(spot, Spot::Home(_))) else { return 0.0 };
                    let some = some.min(self.homes.salt[h]);
                    self.homes.salt[h] -= some;
                    return some;
                };
                let some = some.min(self.lots[k].amount);
                self.lots[k].amount -= some;
                if self.lots[k].amount < 1e-6 {
                    self.lots.swap_remove(k);
                }
            }
        }
        some
    }

    /// Moves up to so much of a good from one place to another, as far as it is there and finds room. It stays whose it was
    /// until it lies where somebody owns what lies there. How far a stone was cut goes along.
    pub fn move_goods(&mut self, good: Good, from: Spot, to: Spot, most: f64) -> f64 {
        let some = most.min(self.amount(good, from)).min(self.room_for(good, to));
        if some <= 0.0 || from == to {
            return 0.0;
        }
        let whose = self.whose(good, from);
        if good == Good::Food {
            return self.shift_food(from, to, some, whose);
        }
        if good == Good::Gear {
            return self.shift_gear(from, to);
        }
        let cut = match (from, ware(good)) {
            (Spot::Hands(uid), Some(_)) => self.row_of(uid).map_or(0.0, |i| self.agents.cut[i]),
            (Spot::Ground(t) | Spot::Home(t), Some(w)) if w != Ware::Wood => self.tiles.heap_cut[t],
            _ => 0.0,
        };
        let moved = self.take_goods(good, from, some);
        let moved = self.put_goods(good, to, moved, whose);
        if ware(good).is_some_and(|w| w != Ware::Wood) {
            match to {
                Spot::Hands(uid) => if let Some(i) = self.row_of(uid) { self.agents.cut[i] = cut },
                Spot::Ground(t) | Spot::Home(t) => self.tiles.heap_cut[t] = self.tiles.heap_cut[t].max(cut),
            }
        }
        moved
    }

    fn shift_food(&mut self, from: Spot, to: Spot, some: f64, whose: Whose) -> f64 {
        let food = match from {
            Spot::Hands(uid) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                match self.in_hands(i) {
                    Some(food) => food.portion(some),
                    None => return 0.0,
                }
            }
            Spot::Ground(t) | Spot::Home(t) => self.pile_on(t).portion(some),
        };
        match to {
            Spot::Hands(uid) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                let has = self.in_hands(i).filter(|has| has.amount > 0.0);
                if has.is_some() && !self.goes_with(i, food) {
                    return 0.0;
                }
                self.hold(i, has.map_or(food, |has| has.with(food)));
                let a = &mut self.agents;
                a.held_whose[i] = if whose == Whose::Person(uid) { 0 } else { whose.code() };
            }
            Spot::Ground(t) | Spot::Home(t) => self.lay_for(t, food, whose),
        }
        match from {
            Spot::Hands(uid) => {
                let Some(i) = self.row_of(uid) else { return 0.0 };
                self.agents.held[i] -= some;
                if self.agents.held[i] < WITHERED {
                    let a = &mut self.agents;
                    (a.held[i], a.held_look[i], a.held_toxin[i], a.held_bitter[i], a.held_dry[i], a.held_whose[i]) = (0.0, -1, 0.0, 0.0, 0.0, 0);
                }
            }
            Spot::Ground(t) | Spot::Home(t) => self.shrink_pile(t, some),
        }
        some
    }

    /// What i has on its shoulder that is no load of its own trade goes to the ground: it sets out for something else.
    pub(crate) fn free_shoulder(&mut self, i: usize) {
        let mine = Spot::Hands(self.agents.uid[i]);
        let there = self.spot_on(self.tile(i));
        if self.agents.bundle[i] != [0.0; 4] {
            self.shift_gear(mine, there);
        }
        for k in (0..self.lots.len()).rev() {
            let lot = self.lots[k];
            if lot.spot == mine && lot.good.info().carried == Carried::Shoulder {
                self.move_goods(lot.good, mine, there, lot.amount);
            }
        }
    }

    /// Everything that somebody carries beside food, wood, stone and ore falls to the ground where it is.
    pub(crate) fn drop_lots(&mut self, i: usize) {
        let (pouch, here) = (std::mem::take(&mut self.agents.salt[i]), self.spot_on(self.tile(i)));
        if pouch > 0.0 {
            self.put_goods(Good::Salt, here, pouch, Whose::Nobody);
        }
        let mine = Spot::Hands(self.agents.uid[i]);
        if self.agents.bundle[i] != [0.0; 4] {
            self.shift_gear(mine, here);
        }
        while let Some(k) = self.lots.iter().position(|l| l.spot == mine) {
            let lot = self.lots.swap_remove(k);
            let there = self.spot_on(self.tile(i));
            self.put_goods(lot.good, there, lot.amount, Whose::from(lot.whose));
        }
    }

    /// What lies in the open rots, and what lay at a home that is no more lies in the open.
    pub(crate) fn rot_lots(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.lots.is_empty() || self.tick % every != 0 {
            return;
        }
        for k in (0..self.lots.len()).rev() {
            let lot = self.lots[k];
            if let Spot::Home(t) = lot.spot {
                if self.home_on(t).is_some() {
                    continue;
                }
                self.lots.swap_remove(k);
                self.put_goods(lot.good, Spot::Ground(t), lot.amount, Whose::from(lot.whose));
            } else if let Spot::Ground(_) = lot.spot {
                self.lots[k].amount -= lot.good.info().rots * lot.good.info().heap * every as f64;
                if self.lots[k].amount < 0.01 {
                    self.lots.swap_remove(k);
                }
            }
        }
    }

    /// What the barrels at a place hold: how many of them each good fills, in the order in which they are filled. It is
    /// worked out and not kept: the small things that rain would spoil come first, and food gets the rest.
    pub fn in_which_barrels(&self, spot: Spot) -> Vec<(Good, f64)> {
        let mut left = self.amount(Good::Barrel, spot);
        let mut all = vec![];
        for good in [Good::Rod, Good::Bait, Good::Salt, Good::Food] {
            let has = self.amount(good, spot);
            let takes = (has / good.info().a_barrel).ceil().min(left);
            if has > 0.0 && takes > 0.0 {
                all.push((good, takes));
                left -= takes;
            }
        }
        all
    }

    /// How much more of a good that place has a use for: 0 if it has enough. What a village lacks is the sum of this over
    /// its homes and stores.
    pub fn wants(&self, good: Good, spot: Spot) -> f64 {
        let Spot::Home(t) = spot else { return 0.0 };
        let Some(h) = self.home_on(t) else { return 0.0 };
        let (roof, store) = (self.homes.strength[h] >= HUT, self.homes.village[h]);
        let enough = match good {
            _ if self.homes.what[h] > 0 && !self.is_granary(t) => self.core_uses(good, h),
            // It keeps food as well as barrels would.
            Good::Barrel if self.is_granary(t) => 0.0,
            _ if !roof || store < 0 && self.homes.owner[h] < 0 => 0.0,
            Good::Wood => if store < 0 { WOOD_AT_HOME } else { 0.0 },
            Good::Salt => SALT_FOR_FOOD * self.tiles.pile[t],
            Good::Barrel => (self.tiles.pile[t] / BARREL).ceil().min(BARRELS),
            Good::Food => match usize::try_from(store) {
                Ok(v) => (self.villages.keep[v].max(A_WINTER) * self.villages.people[v] as f64).min(if self.has_cores { self.room_for_food(t) } else { f64::MAX }),
                Err(_) => 0.0,
            },
            _ => 0.0,
        };
        let lacks = enough - self.amount(good, spot);
        if lacks < WORTH_CARRYING { 0.0 } else { lacks }
    }
}
