//! Homes: building, wear, who may come in, and who owns them.

use super::{Event, Kind};
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The home on tile t.
    #[inline]
    pub fn home_on(&self, t: usize) -> Option<usize> {
        let h = self.tiles.home[t];
        (h >= 0).then_some(h as usize)
    }

    /// How strong a roof there is over tile t.
    #[inline]
    pub fn roof(&self, t: usize) -> f64 {
        self.home_on(t).map_or(0.0, |h| self.homes.strength[h])
    }

    /// Is t out of the weather, under a roof or in a cavern?
    pub fn sheltered(&self, t: usize) -> bool {
        self.map.cave[t] || self.roof(t) >= 1.0
    }

    /// Is there a wall between two tiles that nobody can reach through?
    pub fn walled(&self, t: usize, u: usize) -> bool {
        super::water::knob("WL", 1.0) > 0.0
            && t != u
            && (self.roof(t) >= HUT || self.roof(u) >= HUT)
    }

    pub fn note(&mut self, kind: Kind, who: i32, whom: i32, t: usize) {
        self.events.push(Event { kind, who, whom, tile: t as u32 });
    }

    /// Calls `f` with everyone alive in home h.
    pub fn each_inside(&self, h: usize, mut f: impl FnMut(usize)) {
        let t = self.homes.tile[h] as usize;
        let (x, y) = self.map.grid.centre(t);
        self.crowd.each(x, y, 1.0, |j| {
            if self.agents.energy[j] > 0.0 && self.tile(j) == t {
                f(j);
            }
        });
    }

    fn parent_of(&self, i: usize, j: usize) -> bool {
        self.agents.mother[j] == self.agents.uid[i] || self.agents.father[j] == self.agents.uid[i]
    }

    /// Is this i's home? It is for the owner's family, for the owner's parents and children, and
    /// for the partner.
    pub fn belongs(&self, i: usize, h: usize) -> bool {
        let owner = self.homes.owner[h];
        self.homes.family[h] == self.agents.line[i]
            || owner >= 0 && (owner == self.agents.father[i] || owner == self.agents.mother[i])
            || self.agents.home[i] == self.homes.tile[h] as i32
    }

    /// Nobody comes in when it is full. Strangers find a hut or a house shut, and a windbreak
    /// guarded while a grown member of the household who can stand is there.
    pub fn may_enter(&self, i: usize, t: usize) -> bool {
        let Some(h) = self.home_on(t) else { return true };
        let (mut inside, mut guarded) = (0.0, false);
        self.each_inside(h, |j| {
            let grown = self.agents.age[j] >= ADULT && self.agents.hurt[j] < DRIVEN_OUT;
            inside += (j != i && !self.agents.carried[j]) as u8 as f64;
            guarded |= j != i && grown && self.belongs(j, h);
        });
        let cave = if self.map.cave[t] { CAVE_ROOM } else { 0.0 };
        inside < cave + ROOM + ROOM_EACH * self.homes.strength[h]
            && (self.belongs(i, h) || !guarded && self.homes.strength[h] < HUT)
    }

    /// Whoever has a home can only work on that one. Others may begin one where there is a yard's
    /// room around it, or move into one that is not defended.
    pub fn can_build(&self, i: usize, t: usize) -> bool {
        let dry = self.map.kind[t] > FRESH && self.map.kind[t] != SNOW;
        if !self.set.has(HOMES) || !dry {
            return false;
        }
        let housed =
            usize::try_from(self.agents.home[i]).is_ok_and(|own| own != t && self.roof(own) > 0.0);
        match self.home_on(t) {
            Some(h) => !housed && self.homes.strength[h] < HOUSE && self.may_enter(i, t),
            None => !housed && !self.home_within(t, YARD),
        }
    }

    fn home_within(&self, t: usize, reach: i32) -> bool {
        let (x, y) = self.map.grid.place(t);
        let mut around = (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy)));
        around.any(|(dx, dy)| {
            self.map.grid.tile(x + dx, y + dy).is_some_and(|n| self.tiles.home[n] >= 0)
        })
    }

    /// Begins a home, or makes the one that stands here stronger. One without anybody at home
    /// changes hands.
    pub fn build(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_build(i, t) {
            return 0.0;
        }
        let h = self.home_on(t).unwrap_or_else(|| self.found_home(t));
        if !self.belongs(i, h) || self.homes.owner[h] < 0 {
            if self.homes.owner[h] >= 0 {
                self.note(Kind::Taken, self.agents.uid[i], self.homes.owner[h], t);
            }
            self.homes.owner[h] = self.agents.uid[i];
            self.homes.family[h] = self.agents.line[i];
        }
        let stones = super::water::knob("ST", 1.0) > 0.0
            && self.agents.tool[i] >= MASON
            && self.stones_at(t);
        let ease = match (stones, self.map.wood_at(t)) {
            (true, _) => 1.0 / STONE_WORK,
            (false, true) => 1.0,
            (false, false) => NO_WOOD,
        };
        let before = self.homes.strength[h];
        let after = (before + BUILDING * ease * (1.0 + self.agents.tool[i])).min(HOUSE);
        self.homes.strength[h] = after;
        let new = if stones { after - before } else { 0.0 };
        self.homes.stone[h] = (self.homes.stone[h] * before + new) / after;
        if after.floor() > before.floor() {
            self.note(Kind::Built, self.agents.uid[i], -1, t);
        }
        self.agents.home[i] = t as i32;
        self.mark(t);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Gives i a home where it stands, if one can stand there.
    pub fn shelter(&mut self, i: usize, strength: f64) {
        let t = self.tile(i);
        if self.home_on(t).is_none() && self.can_build(i, t) {
            let h = self.found_home(t);
            self.homes.strength[h] = strength;
            self.homes.owner[h] = self.agents.uid[i];
            self.homes.family[h] = self.agents.line[i];
            self.agents.home[i] = t as i32;
            self.mark(t);
        }
    }

    fn found_home(&mut self, t: usize) -> usize {
        if self.tiles.plant_at[t] >= 0 {
            self.uproot(self.tiles.plant_at[t] as usize);
        }
        let empty = (0..self.homes.len()).find(|&h| self.homes.strength[h] <= 0.0);
        let h = empty.unwrap_or_else(|| self.homes.push());
        self.homes.clear(h);
        self.homes.tile[h] = t as u32;
        self.homes.since[h] = self.tick;
        self.tiles.home[t] = h as i32;
        h
    }

    /// Weather wears homes down, and an owner who died is followed by the next of the household.
    pub fn age_homes(&mut self) {
        let storm = if self.weather[0] > 0 { STORM_WEAR } else { 1.0 };
        let flood = if self.wetness() > FLOODS_ABOVE { FLOOD_WEAR } else { 1.0 };
        for h in 0..self.homes.len() {
            if self.homes.strength[h] <= 0.0 {
                continue;
            }
            let t = self.homes.tile[h] as usize;
            let mut low = false;
            self.map.grid.sides(t, |n| low |= self.map.kind[n] == FRESH);
            let holds = 1.0 + (STONE_HOLDS - 1.0) * self.homes.stone[h];
            let mut burns = 0.0;
            if !self.fires.is_empty() {
                self.map.grid.sides(t, |n| burns += (self.tiles.fire[n] > 0) as u8 as f64);
            }
            self.homes.strength[h] -= WEAR * storm.max(if low { flood } else { 1.0 }) / holds;
            self.homes.strength[h] -= WALLS_BURN * burns.min(1.0) * (1.0 - self.homes.stone[h]);
            if self.homes.strength[h] <= 0.0 {
                self.homes.strength[h] = 0.0;
                self.tiles.home[t] = -1;
                self.note(Kind::Ruined, -1, self.homes.owner[h], t);
                self.mark(t);
            }
        }
    }

    /// The home of someone who died goes to the eldest child, else to the eldest of the family.
    pub fn bequeath(&mut self, i: usize) {
        let uid = self.agents.uid[i];
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0).collect::<Vec<_>>()
        {
            if self.homes.owner[h] != uid {
                continue;
            }
            let rank = |j: usize| (self.parent_of(i, j), self.agents.age[j]);
            let heirs = (0..self.agents.len()).filter(|&j| {
                let family = self.agents.line[j] == self.homes.family[h] || self.parent_of(i, j);
                j != i && self.agents.energy[j] > 0.0 && family
            });
            let heir = heirs.max_by_key(|&j| rank(j));
            self.homes.owner[h] = heir.map_or(-1, |j| self.agents.uid[j]);
            if let Some(j) = heir {
                self.homes.family[h] = self.agents.line[j];
                self.note(Kind::Inherited, self.agents.uid[j], uid, self.homes.tile[h] as usize);
            }
        }
    }

    /// A home of others, on a tile next to i.
    pub fn strange_home(&self, i: usize) -> Option<usize> {
        let mut found = None;
        self.map.grid.sides(self.tile(i), |n| found = found.or(self.home_on(n)));
        found.filter(|&h| self.homes.owner[h] >= 0 && !self.belongs(i, h))
    }

    /// Breaks into a home, blow by blow.
    pub fn batter(&mut self, i: usize, h: usize, power: f64) {
        let t = self.homes.tile[h] as usize;
        let holds = 1.0 + (STONE_HOLDS - 1.0) * self.homes.stone[h];
        self.homes.strength[h] = (self.homes.strength[h] - BREAKS * power / holds).max(0.01);
        self.note(Kind::Raided, self.agents.uid[i], self.homes.owner[h], t);
        self.mark(t);
    }

    /// Whoever is beaten at home finds itself outside.
    pub fn drive_out(&mut self, i: usize, j: usize) {
        let t = self.tile(j);
        if self.home_on(t).is_none() || self.agents.hurt[j] < DRIVEN_OUT {
            return;
        }
        let (x, y) = self.map.grid.place(t);
        let out = (1..AROUND).find(|&a| self.map.passable(x, y, x + STEP_X[a], y + STEP_Y[a]));
        let Some(a) = out else { return };
        self.agents.x[j] += STEP_X[a] as f64;
        self.agents.y[j] += STEP_Y[a] as f64;
        self.note(Kind::DrivenOut, self.agents.uid[i], self.agents.uid[j], t);
    }
}
