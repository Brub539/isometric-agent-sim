//! The store of a village. Whoever has a hut can give it to everybody they trust: it is the village's from
//! then on, with its door, its barrels and whatever is in it. A village is the families that live close by
//! and know each other well enough, one from the next. They bring what they can spare, and whoever is
//! hungry may take a ration a day. What is kept back for the winter only the starving may touch. All of
//! this is what people hold to be right: whoever takes more has it, and those who see it know.

use super::owners::Whose;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The village whose store home h is.
    pub fn store_of(&self, h: usize) -> Option<usize> {
        let v = usize::try_from(self.homes.village[h]).ok()?;
        (self.villages.tile[v] == self.homes.tile[h]).then_some(v)
    }

    /// The village that i belongs to.
    pub fn village_of(&self, i: usize) -> Option<usize> {
        usize::try_from(self.agents.village[i]).ok()
    }

    /// The village on whose store i stands.
    pub fn at_store(&self, i: usize) -> Option<usize> {
        self.home_on(self.hands_at(i)).and_then(|h| self.store_of(h))
    }

    /// Where the hands of i reach to: the tile that it stands on, or the store or home at whose door it waits because that is full.
    pub(crate) fn hands_at(&self, i: usize) -> usize {
        usize::try_from(self.agents.door[i]).unwrap_or_else(|_| self.tile(i))
    }

    /// i stands before home or store t, that is its too, and there is no room inside. Nobody starves at the door of a full store:
    /// those inside hand food out, and take in what is brought.
    pub(crate) fn waits_at_door(&mut self, i: usize, t: usize) -> bool {
        let Some(h) = self.home_on(t).filter(|&h| self.hands_out && self.belongs(i, h)) else { return false };
        let t = self.homes.tile[h] as usize;
        let near = 1.0 + 0.5 * self.homes.wide[h].max(self.homes.deep[h]) as f64;
        let waits = self.tile(i) != t && self.gap_to(i, t) <= near && !self.may_enter(i, t);
        self.agents.door[i] = if waits { t as i32 } else { -1 };
        waits
    }

    /// The home that is the store of village v.
    pub fn storehouse(&self, v: usize) -> Option<usize> {
        self.home_on(self.villages.tile[v] as usize).filter(|&h| self.homes.village[h] == v as i32)
    }

    /// Food in the store of village v.
    pub fn stored(&self, v: usize) -> f64 {
        self.storehouse(v).map_or(0.0, |_| self.tiles.pile[self.villages.tile[v] as usize])
    }

    /// Could i give home h to a village? It has to be its family's and no windbreak, and i in no village yet that
    /// has a store.
    fn may_give(&self, i: usize, h: usize) -> bool {
        self.homes.house[h] == self.agents.house[i]
            && self.homes.owner[h] >= 0
            && self.homes.village[h] < 0
            && self.homes.strength[h] >= HUT
            && self.village_of(i).is_none()
    }

    pub fn can_dedicate(&self, i: usize) -> bool {
        self.home_on(self.tile(i)).is_some_and(|h| self.may_give(i, h))
    }

    /// Gives the hut that i stands in, and all that is in it, to the village. Those who lived there move out.
    pub fn dedicate(&mut self, i: usize) -> Option<usize> {
        self.home_on(self.tile(i)).and_then(|h| self.give_home(i, h))
    }

    /// Whoever watches has the owner of the hut on tile t give it to the village. False if that can't be.
    pub fn dedicate_by_hand(&mut self, t: usize) -> bool {
        let Some(h) = self.home_on(t) else { return false };
        let owner = self.row_of(self.homes.owner[h]);
        owner.and_then(|i| self.give_home(i, h)).is_some()
    }

    fn give_home(&mut self, i: usize, h: usize) -> Option<usize> {
        self.may_give(i, h).then(|| self.found_village(i, h))
    }

    /// Home h is the store of a village from now on, for which i speaks. Those who lived there move out.
    pub(super) fn found_village(&mut self, i: usize, h: usize) -> usize {
        let t = self.homes.tile[h] as usize;
        let empty = (0..self.villages.len()).find(|&v| self.villages.number[v] < 0);
        let v = empty.unwrap_or_else(|| self.villages.push());
        self.villages.clear(v);
        self.next_village += 1;
        self.villages.number[v] = self.next_village - 1;
        self.villages.tile[v] = t as u32;
        (self.villages.by[v], self.villages.since[v]) = (self.agents.uid[i], self.tick);
        self.villages.keep[v] = KEEP_EACH;
        self.homes.village[h] = v as i32;
        self.homes.owner[h] = self.agents.uid[i];
        for home in self.agents.home.iter_mut().filter(|home| **home == t as i32) {
            *home = -1;
        }
        self.agents.village[i] = v as i32;
        self.count_village(v);
        self.brings_ways(v);
        self.tiles.pile_whose[t] = self.whose_store(v).code();
        self.note(Kind::Dedicated, self.agents.uid[i], -1, t);
        v
    }

    pub fn whose_store(&self, v: usize) -> Whose {
        Whose::Village(self.villages.number[v])
    }

    /// Who belongs to each village: once in a while, since trust changes slowly. A store that has nobody any
    /// more stands open like any other empty home.
    pub(crate) fn count_villages(&mut self) {
        if self.villages.tile.is_empty() || self.tick % self.every(VILLAGE_EVERY) != 0 {
            return;
        }
        let fades = 1.0 - self.every(VILLAGE_EVERY) as f64 / DAY as f64;
        self.villages.feeds.iter_mut().for_each(|f| *f *= fades);
        for v in 0..self.villages.len() {
            if self.villages.number[v] < 0 {
                continue;
            }
            if self.storehouse(v).is_some() {
                self.count_village(v);
            }
            if self.villages.people[v] == 0 || self.storehouse(v).is_none() {
                self.dissolve(v);
            }
        }
    }

    fn dissolve(&mut self, v: usize) {
        if self.storehouse(v).is_some() {
            self.tiles.pile_whose[self.villages.tile[v] as usize] = 0;
        }
        for h in (0..self.homes.len()).filter(|&h| self.homes.village[h] == v as i32 && self.homes.strength[h] > 0.0).collect::<Vec<_>>() {
            (self.homes.village[h], self.homes.owner[h]) = (-1, -1);
        }
        for of in self.agents.village.iter_mut().filter(|of| **of == v as i32) {
            *of = -1;
        }
        self.close_board(v);
        self.villages.clear(v);
    }

    /// Where the family of i lives: its home, or where it stands if it has none.
    fn lives_at(&self, i: usize) -> (f64, f64) {
        match usize::try_from(self.agents.home[i]) {
            Ok(t) if self.roof(t) > 0.0 => self.map.grid.centre(t),
            _ => (self.agents.x[i], self.agents.y[i]),
        }
    }

    /// Grown people who live near enough to a store on tile t, among those that `may`.
    fn living_near(&self, t: usize, may: impl Fn(usize) -> bool) -> Vec<usize> {
        let ((x, y), a) = (self.map.grid.centre(t), &self.agents);
        (0..a.len())
            .filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && may(i))
            .filter(|&i| {
                let (hx, hy) = self.lives_at(i);
                (hx - x).hypot(hy - y) <= VILLAGE_REACH
            })
            .collect()
    }

    /// The families among `grown` that hang together by trust, beginning with the first. Members of village v
    /// stay in with less of it.
    fn who_trust(&self, first: i32, grown: &[usize], v: i32) -> Vec<i32> {
        let a = &self.agents;
        let mut houses = vec![first];
        let mut at = 0;
        while at < houses.len() {
            let from: Vec<usize> = grown.iter().copied().filter(|&i| a.house[i] == houses[at]).collect();
            for &j in grown {
                let trust = if v >= 0 && a.village[j] == v { KNOWN * STILL_TRUSTS } else { KNOWN };
                if !houses.contains(&a.house[j]) && from.iter().any(|&i| self.on_good_terms(i, j) >= trust) {
                    houses.push(a.house[j]);
                }
            }
            at += 1;
        }
        houses
    }

    /// How many grown people would belong to a village whose store were the hut on tile t; nobody if its family
    /// can't give it.
    pub fn would_join(&self, t: usize) -> usize {
        let Some(h) = self.home_on(t) else { return 0 };
        let Some(i) = self.row_of(self.homes.owner[h]).filter(|&i| self.may_give(i, h)) else { return 0 };
        let grown = self.living_near(t, |j| self.agents.village[j] < 0);
        let houses = self.who_trust(self.agents.house[i], &grown, -1);
        grown.iter().filter(|&&j| houses.contains(&self.agents.house[j])).count()
    }

    /// Begins with those who belonged to it before, or whoever founded it, and goes on from each family to
    /// those that live near the store and trust somebody in it. Who knows nobody there any more is out.
    fn count_village(&mut self, v: usize) {
        let a = &self.agents;
        let grown = self.living_near(self.villages.tile[v] as usize, |i| a.village[i] < 0 || a.village[i] == v as i32);
        // The family with the most members of late stands for the village, so that it goes on when others go.
        let mut votes: Vec<(usize, i32)> = vec![];
        for &i in &grown {
            let founder = a.uid[i] == self.villages.by[v];
            let weight = (a.village[i] == v as i32) as usize + 100 * founder as usize;
            match votes.iter_mut().find(|(_, house)| *house == a.house[i]) {
                Some(vote) => vote.0 += weight,
                None => votes.push((weight, a.house[i])),
            }
        }
        let first = votes.iter().filter(|vote| vote.0 > 0).max_by_key(|vote| (vote.0, -vote.1));
        let houses = first.map_or(vec![], |vote| self.who_trust(vote.1, &grown, v as i32));
        let (mut people, mut adults) = (0, 0);
        for i in 0..self.agents.len() {
            let member = self.agents.energy[i] > 0.0 && houses.contains(&self.agents.house[i]);
            if member {
                self.agents.village[i] = v as i32;
                people += 1;
                adults += (self.agents.age[i] >= ADULT) as i32;
            } else if self.agents.village[i] == v as i32 {
                self.agents.village[i] = -1;
            }
        }
        (self.villages.people[v], self.villages.grown[v]) = (people, adults);
        self.count_trust(v);
    }

    /// Food that is kept back for the winter, in the measure of `keep` for each of its people: more with every day
    /// that it comes nearer, all of it when the frost comes, and then less with every day that is over. But never
    /// more than half of what there is, so that a young store can feed and pay somebody from the first day on.
    pub fn kept_back(&self, v: usize) -> f64 {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        // The year begins in the middle of spring; winter is its third quarter, centred on three quarters.
        let share = if year < WINTER_BEGINS {
            year / WINTER_BEGINS
        } else {
            ((WINTER_ENDS - year) / (WINTER_ENDS - WINTER_BEGINS)).max(0.0)
        };
        (self.villages.keep[v] * self.villages.people[v] as f64 * share).min(0.5 * self.stored(v))
    }

    /// From when the grain is ripe until the frost comes what lies in a store is for those who need it at once, and
    /// whoever can wait for what is theirs waits.
    pub fn is_saving(&self) -> bool {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        self.saves && (RIPE_FROM..WINTER_BEGINS).contains(&year)
    }

    /// How much i may take from the store of its village right now, by what everybody there holds to be right:
    /// what it has earned, or for the hungry the rest of a day's ration.
    pub fn allowance(&self, i: usize, v: usize) -> f64 {
        if self.is_cook(i) && self.agents.village[i] == v as i32 {
            return self.left_for_cooks(v);
        }
        if self.agents.village[i] != v as i32 {
            return self.agents.owed[i].min(self.stored(v)) * (self.agents.owed_by[i] == v as i32) as u8 as f64;
        }
        let a = &self.agents;
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        let owed = if a.owed_by[i] == v as i32 && !(self.is_saving() && full >= CAN_WAIT) { a.owed[i] } else { 0.0 };
        let there = self.stored(v);
        let young = self.care.table && a.age[i] < ADULT;
        let free = if full < STARVING { there } else { there - self.kept_back(v) - (self.villages.debts[v] - owed).max(0.0) };
        // Whoever it sends into danger eats before the need is great.
        let serves = self.miners && matches!(self.trade(i), Some(MINING | GUARDING)) || self.healers && self.trade(i) == Some(HEALCRAFT);
        let below = if serves { FED_TO_SERVE } else if self.is_kept(i) { STORE_FEEDS_BELOW } else if young { CHILD_RATION } else { NEEDY };
        let ration = if full < below || full < READY && self.is_at_village_work(i) { (RATION - a.drew[i]).min(free).max(0.0) } else { 0.0 };
        // Whom the village has called for something it keeps fed.
        let board = if full < KEPT_FED && self.has_board(i) { (KEEP_A_DAY - a.drew[i]).min(there - 0.5 * self.kept_back(v)).max(0.0) } else { 0.0 };
        // Who came for its hungry children takes along what they need.
        let children = if a.goal[i] == COLLECT { self.due_to_children(i, v) } else { 0.0 };
        (owed + ration.max(board) + children).min(there)
    }

    /// What a cook may take out of the store of village v for the others: nothing while it is filled for the winter, and never what
    /// its people will need until spring.
    fn left_for_cooks(&self, v: usize) -> f64 {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        let left = ((WINTER_ENDS - year) / (WINTER_ENDS - WINTER_BEGINS)).clamp(0.0, 1.0);
        let winter = if year < WINTER_BEGINS { 1.0 } else { left };
        if self.is_saving() { 0.0 } else { (self.stored(v) - self.villages.keep[v] * self.villages.people[v] as f64 * winter - LEAVES_THERE).max(0.0) }
    }

    /// i has taken so much from the store of village v: first what is owed to it, then its ration.
    pub(crate) fn draw_from_store(&mut self, i: usize, v: usize, some: f64) {
        if self.is_cook(i) && self.agents.village[i] == v as i32 {
            self.villages.shared[v] += some;
            self.villages.feeds[v] += some;
            return;
        }
        let owed = if self.agents.owed_by[i] == v as i32 { self.agents.owed[i] } else { 0.0 };
        let pay = some.min(owed);
        self.agents.owed[i] -= pay;
        self.villages.paid[v] += pay;
        self.villages.debts[v] = (self.villages.debts[v] - pay).max(0.0);
        let rest = some - pay;
        let fair = rest.min((self.allowance(i, v) - (owed - pay)).max(0.0));
        self.agents.drew[i] += fair;
        self.villages.shared[v] += fair;
        self.villages.robbed[v] += rest - fair;
        self.villages.feeds[v] += pay + fair;
    }

    /// Rations are forgotten by the day.
    pub(crate) fn begin_rations(&mut self) {
        if self.tick % DAY == 0 && !self.villages.tile.is_empty() {
            self.agents.drew.fill(0.0);
        }
    }
}
