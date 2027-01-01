//! What people do to catch fish: make a rod, dig for bait, hold the rod out of a boat, cut large fish up and rub salt
//! into the cuts. What lies loose in a boat takes up room and goes bad. In a barrel it does not.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;

/// What the barrels of a boat hold: one for rods and bait, one for salt, and the rest is for food.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Casks {
    pub food: f64,
    pub gear: bool,
    pub salt: bool,
}

impl World {
    pub fn casks(&self, b: usize) -> Casks {
        let v = &self.boats;
        let mut left = (v.barrels[b] + 1e-9).floor();
        let mut one = |any: bool| {
            let has = any && left >= 1.0;
            left -= has as u8 as f64;
            has
        };
        let gear = one(v.lots[b][LOT_RODS] > 0.0 || v.lots[b][LOT_BAIT] > 0.0);
        let salt = one(v.lots[b][LOT_SALT] > 0.0);
        Casks { food: left, gear, salt }
    }

    /// Loads that fish, rods and salt take up in boat b.
    pub(crate) fn tackle(&self, b: usize) -> f64 {
        let (v, c) = (&self.boats, self.casks(b));
        let rods = if c.gear { 0.0 } else { ROD_LOAD * v.lots[b][LOT_RODS] };
        let salt = if c.salt { 0.0 } else { SALT_LOAD * v.lots[b][LOT_SALT] };
        BULKY * v.whole[b] / FOOD_LOAD + rods + salt
    }

    /// How much more bait and salt boat b takes.
    pub fn bait_room(&self, b: usize) -> f64 {
        BAIT_ROOM[(self.boats.barrels[b] >= 1.0) as usize]
    }

    pub fn salt_room(&self, b: usize) -> f64 {
        SALT_ABOARD[(self.boats.barrels[b] >= 2.0) as usize]
    }

    /// Is there a piece of fish or meat in boat b to put on a hook?
    pub fn has_piece(&self, b: usize) -> bool {
        self.boats.food[b] > PIECE && self.boats.look[b] >= MEAT as i8
    }

    /// The shoal that people in boat b have their hooks in.
    pub fn over_shoal(&self, b: usize, reach: f64) -> Option<usize> {
        let (v, x, y) = (&self.fishery.shoals, self.boats.x[b], self.boats.y[b]);
        let far = |s: usize| (v.x[s] - x).powi(2) + (v.y[s] - y).powi(2);
        let near = (0..v.len()).filter(|&s| v.full[s] > 0.0 && v.fish[s] >= 1.0 && far(s) <= reach * reach);
        let worth = |s: usize| self.yields(s, self.boats.crew[b], self.has_piece(b));
        near.max_by(|&p, &q| worth(p).total_cmp(&worth(q)))
    }

    pub(crate) fn use_tackle(&mut self, i: usize, b: usize, act: u8) -> f64 {
        match act {
            ANGLE => return self.angle(i, b),
            GUT_FISH => return self.cut_fish(i, b),
            DIG_BAIT if self.boats.lots[b][LOT_BAIT] < self.bait_room(b) => {
                self.boats.lots[b][LOT_BAIT] += DIGS_BAIT * self.agents.mass[i];
            }
            TWINE => {
                let pace = (0.4 + 0.6 * self.edge(i)) * self.pace_at(i, WOODWORK);
                self.boats.rod_done[b] += pace / ROD_WORK;
                if self.boats.rod_done[b] >= 1.0 {
                    (self.boats.lots[b][LOT_RODS], self.boats.rod_done[b]) = (self.boats.lots[b][LOT_RODS] + 1.0, 0.0);
                }
                self.practise(i, WOODWORK);
                self.blunt(i, CARVING / 4.0);
            }
            _ => return 0.0,
        }
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Holds a rod out of boat b. Now and then something takes the hook, and most of that comes aboard.
    fn angle(&mut self, i: usize, b: usize) -> f64 {
        if self.agents.boat[i] != b as i32 || self.boats.lines[b] as f64 >= self.boats.lots[b][LOT_RODS].ceil() {
            return 0.0;
        }
        self.boats.lines[b] += 1;
        self.agents.worked[i] = true;
        let Some(s) = self.over_shoal(b, CASTS) else { return ANGLING * WORK_COST };
        let v = &self.fishery.shoals;
        let kind = v.kind[s] as usize;
        let (fish, share) = (&FISH_KINDS[kind], (v.fish[s] / v.full[s]).sqrt());
        let piece = kind == LARGE && self.has_piece(b);
        let bait = self.boats.lots[b][LOT_BAIT] > 0.0;
        let lure = match (piece, bait) {
            (true, _) => 1.0,
            (_, true) if kind == LARGE => WORM_FOR_LARGE,
            (_, true) => 1.0,
            _ => BARE_HOOK,
        };
        if self.fishery.dice.unit() >= fish.bites * share * lure {
            return ANGLING * WORK_COST;
        }
        if piece {
            self.boats.food[b] -= PIECE;
            self.settle_cargo(b);
        } else {
            self.boats.lots[b][LOT_BAIT] = (self.boats.lots[b][LOT_BAIT] - fish.bait).max(0.0);
        }
        self.agents.got_on[i] = self.tick;
        // Others hold on to a large one too.
        let off = self.fishery.dice.unit() < fish.breaks / self.boats.crew[b].max(1) as f64;
        let wears = if off { 0.5 } else { fish.wears };
        self.boats.lots[b][LOT_RODS] = (self.boats.lots[b][LOT_RODS] - wears).max(0.0);
        if off {
            return WORK_COST;
        }
        self.fishery.shoals.fish[s] -= 1.0;
        (self.boats.landed[b], self.boats.landed_at[b]) = (kind as i32, self.tick);
        if kind == LARGE {
            self.boats.whole[b] += fish.food;
        } else {
            self.add_fish(b, fish.food);
        }
        WORK_COST
    }

    fn add_fish(&mut self, b: usize, amount: f64) {
        let cuts = Food { look: A_FISH, amount, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 };
        let all = self.food_aboard(b).map_or(cuts, |had| had.with(cuts));
        self.set_food(b, all);
    }

    /// Food in boat b that salt has not been rubbed into yet, though there is some.
    pub fn to_salt(&self, b: usize) -> f64 {
        let v = &self.boats;
        if v.lots[b][LOT_SALT] > 0.0 { (v.food[b] - v.cured[b]).max(0.0) } else { 0.0 }
    }

    /// Cuts up the whole fish in boat b, or else rubs salt into what is cut.
    fn cut_fish(&mut self, i: usize, b: usize) -> f64 {
        self.agents.worked[i] = true;
        let some = (CUTS * (0.3 + 0.7 * self.edge(i).min(1.0)) * self.agents.mass[i]).min(self.boats.whole[b]);
        if some > 0.0 {
            self.boats.whole[b] -= some;
            if self.boats.whole[b] < 1e-6 {
                self.boats.whole[b] = 0.0;
            }
            self.blunt(i, CARVING / 4.0);
            self.add_fish(b, some);
        } else {
            let some = (RUBS * self.agents.mass[i]).min(self.to_salt(b)).min(SALT_FOR * self.boats.lots[b][LOT_SALT]);
            self.boats.cured[b] += some;
            self.boats.lots[b][LOT_SALT] = (self.boats.lots[b][LOT_SALT] - some / SALT_FOR).max(0.0);
            if self.boats.lots[b][LOT_SALT] < 1e-6 {
                self.boats.lots[b][LOT_SALT] = 0.0;
            }
        }
        WORK_COST
    }

    /// What lies in a boat goes bad, food the least where it is salted, in a barrel or under a deck.
    pub(crate) fn goods_spoil(&mut self, b: usize, dry: f64) {
        let c = self.casks(b);
        let v = &mut self.boats;
        (v.lines_were[b], v.lines[b]) = (v.lines[b], 0);
        let deck = 1.0 - 0.5 * dry;
        if v.food[b] > 0.0 {
            let kept = BARREL_KEEPS * (BARREL * c.food / v.food[b]).min(1.0);
            let salted = v.cured[b] / v.food[b];
            let rots = ROT * (1.0 - kept) * deck;
            let lost = v.food[b] * rots * (1.0 - salted * (1.0 - SALTED));
            v.food[b] -= lost;
            v.cured[b] -= v.cured[b] * rots * SALTED;
        }
        v.whole[b] -= v.whole[b] * ROT * deck;
        v.lots[b][LOT_BAIT] -= v.lots[b][LOT_BAIT] * BAIT_SPOILS[c.gear as usize];
        if !c.salt {
            v.lots[b][LOT_SALT] -= v.lots[b][LOT_SALT] * SALT_MELTS;
        }
        for some in v.lots[b].iter_mut().chain([&mut v.whole[b]]) {
            if *some < 1e-3 {
                *some = 0.0;
            }
        }
        self.settle_cargo(b);
    }

    /// For trials and lessons: every so many grown people have a small boat at the shore near them.
    pub fn begin_with_boats(&mut self, each: usize) {
        let grown: Vec<usize> = (0..self.agents.len()).filter(|&i| self.agents.energy[i] > 0.0 && self.agents.age[i] >= ADULT).collect();
        for &i in grown.iter().step_by(each.max(1)) {
            let here = self.tile(i);
            let known = self.boat_for(i).is_some_and(|b| self.boat_right(i, b) != crate::world::owners::Right::Theirs);
            if let Some(l) = self.landing_by(here).filter(|_| !known && self.boating) {
                let b = self.lay_keel(i, l.land as usize);
                (self.boats.parts[b][HULL], self.boats.makes[b]) = (1.0, -1);
                self.launch(b);
            }
        }
    }

    /// How much of i a roof on its boat keeps dry, from 0 to 1.
    pub fn under_roof(&self, i: usize) -> f64 {
        self.aboard(i).map_or(0.0, |b| (UNDER_ROOF * self.boats.parts[b][ROOF] / self.boats.crew[b].max(1) as f64).min(1.0))
    }
}
