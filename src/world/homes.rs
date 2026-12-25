//! Homes: building, wear, and who owns them. For what happens at the door, see doors.rs.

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

    /// Is there a roof over tile t that keeps the weather out?
    pub fn sheltered(&self, t: usize) -> bool {
        self.roof(t) >= 1.0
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

    pub fn parent_of(&self, i: usize, j: usize) -> bool {
        self.agents.mother[j] == self.agents.uid[i] || self.agents.father[j] == self.agents.uid[i]
    }

    /// Is this i's home? It is for the owner's family, for the owner's parents and children, and
    /// for the partner.
    /// With GROUPS relatives who don't live there have to be let in.
    pub fn belongs(&self, i: usize, h: usize) -> bool {
        let owner = self.homes.owner[h];
        self.homes.family[h] == self.agents.line[i] && !self.set.has(GROUPS)
            || owner >= 0 && (owner == self.agents.father[i] || owner == self.agents.mother[i])
            || self.agents.home[i] == self.homes.tile[h] as i32
    }

    /// Whoever has a home can only work on that one, or move into a better one when no grown-up of
    /// the household is in.
    /// Others may begin one where there is a yard's room around it.
    pub fn can_build(&self, i: usize, t: usize) -> bool {
        let dry = self.map.kind[t] > FRESH && self.map.kind[t] != SNOW;
        if !self.set.has(HOMES) || !dry {
            return false;
        }
        let own = usize::try_from(self.agents.home[i]).ok().filter(|&own| own != t);
        let housed = own.map_or(0.0, |own| self.roof(own));
        match self.home_on(t) {
            Some(h) if self.belongs(i, h) && self.homes.owner[h] >= 0 => {
                housed <= 0.0 && self.needs_work(h)
            }
            Some(h) => {
                let free = self.may_enter(i, t) && self.guards(h) == 0;
                housed < self.homes.strength[h] && free
            }
            None => housed <= 0.0 && !self.home_within(t, YARD),
        }
    }

    fn home_within(&self, t: usize, reach: i32) -> bool {
        let (x, y) = self.map.grid.place(t);
        let mut around = (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy)));
        around.any(|(dx, dy)| {
            self.map.grid.tile(x + dx, y + dy).is_some_and(|n| self.tiles.home[n] >= 0)
        })
    }

    /// Begins a home, or makes the one that stands here stronger: the door comes first, then the
    /// walls, and then a bar across the door. One without anybody at home changes hands.
    pub fn build(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_build(i, t) {
            return 0.0;
        }
        let h = self.home_on(t).unwrap_or_else(|| self.found_home(t));
        if !self.belongs(i, h) || self.homes.owner[h] < 0 {
            self.move_into(i, h);
        }
        let work = BUILDING * (1.0 + self.agents.tool[i]);
        let wood = self.map.wood_at(t) || self.use_wood(i, 1.0 / LOAD_BUILDS);
        let ease = if wood { 1.0 } else { NO_WOOD };
        let before = self.homes.strength[h];
        if before >= HUT && self.homes.door[h] < self.sound_door(h) {
            self.homes.door[h] = (self.homes.door[h] + work * ease).min(self.sound_door(h));
        } else if before < HOUSE && !(self.raided(h) && self.homes.wood[h] > 0.0) {
            let after = (before + work * ease).min(HOUSE);
            self.homes.strength[h] = after;
            if after >= HUT && before < HUT {
                self.homes.door[h] = self.sound_door(h);
            }
            if after.floor() > before.floor() {
                self.note(Kind::Built, self.agents.uid[i], -1, t);
            }
        } else {
            self.bar(i, h, work);
        }
        if ease == 1.0 {
            self.fell(t, work);
        }
        self.agents.home[i] = t as i32;
        self.mark(t);
        self.agents.worked[i] = true;
        WORK_COST
    }

    pub(super) fn found_home(&mut self, t: usize) -> usize {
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
            let mut burns = 0.0;
            // Where fire can get away, it does that to a home instead of eating at it from outside.
            if !self.fires.is_empty() && !self.set.has(STOCKS) {
                self.map.grid.sides(t, |n| burns += (self.tiles.fire[n] > 0) as u8 as f64);
            }
            self.homes.strength[h] -= WEAR * storm.max(if low { flood } else { 1.0 });
            self.homes.strength[h] -= WALLS_BURN * burns.min(1.0);
            self.wear_door(h);
            if self.homes.strength[h] <= 0.0 {
                self.homes.strength[h] = 0.0;
                self.tiles.home[t] = -1;
                self.note(Kind::Ruined, -1, self.homes.owner[h], t);
                self.mark(t);
            }
        }
    }

    /// The home of someone who died or left stays with whoever else lives there, children first. If
    /// nobody does, it stands open.
    pub fn bequeath(&mut self, i: usize) {
        let uid = self.agents.uid[i];
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0).collect::<Vec<_>>()
        {
            if self.homes.owner[h] != uid {
                continue;
            }
            let rank = |j: usize| (self.parent_of(i, j), self.agents.age[j]);
            let heirs = (0..self.agents.len()).filter(|&j| {
                let lives_here = self.agents.home[j] == self.homes.tile[h] as i32;
                j != i && self.agents.energy[j] > 0.0 && lives_here
            });
            let heir = heirs.max_by_key(|&j| rank(j));
            self.homes.owner[h] = heir.map_or(-1, |j| self.agents.uid[j]);
            if let Some(j) = heir {
                self.homes.family[h] = self.agents.line[j];
                self.note(Kind::Inherited, self.agents.uid[j], uid, self.homes.tile[h] as usize);
            }
        }
    }
}
