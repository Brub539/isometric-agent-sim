//! Whose a thing is. Homes belong to families, and so does whatever lies in them; weapons that somebody
//! puts down stay that person's; and what grows wild or fell to nobody is anybody's. This is what
//! people know and go by, and not a force: nothing here holds a hand back. Whoever takes what is
//! another's has it, and those who saw it know who has it.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// Whom something belongs to. Tables keep it as one number, see `code`: 0 is nobody.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Whose {
    Nobody,
    /// One person, by uid.
    Person(i32),
    /// A family that lives together, by the number of `Agents::house`.
    House(i32),
    /// Everybody in a village, by the number of `Villages::number`.
    Village(i32),
    /// Kept for the work of one craftsperson, by uid, and for whoever works for that one.
    Craft(i32),
}

use Whose::*;

/// What i is to the owner of something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Right {
    /// It is nobody's.
    Free,
    Mine,
    OurFamilys,
    OurVillages,
    /// It is kept for the work that i does.
    OurCrafts,
    Theirs,
}

impl Whose {
    pub fn code(self) -> i32 {
        match self {
            Nobody => 0,
            Person(n) => n << 3 | 1,
            House(n) => n << 3 | 2,
            Village(n) => n << 3 | 3,
            Craft(n) => n << 3 | 4,
        }
    }

    pub fn from(code: i32) -> Self {
        let n = code >> 3;
        match code & 7 {
            1 => Person(n),
            2 => House(n),
            3 => Village(n),
            4 => Craft(n),
            _ => Nobody,
        }
    }
}

impl World {
    /// The row of somebody alive.
    pub fn row_of(&self, uid: i32) -> Option<usize> {
        let a = &self.agents;
        (0..a.len()).find(|&i| a.uid[i] == uid && a.energy[i] > 0.0)
    }

    pub fn right(&self, i: usize, whose: Whose) -> Right {
        let a = &self.agents;
        match whose {
            Nobody => Right::Free,
            Person(uid) if uid == a.uid[i] => Right::Mine,
            Person(uid) => match self.row_of(uid) {
                Some(j) if a.house[j] == a.house[i] => Right::OurFamilys,
                Some(_) => Right::Theirs,
                None => Right::Free,
            },
            House(house) if house == a.house[i] => Right::OurFamilys,
            Craft(uid) if uid == a.uid[i] => Right::OurCrafts,
            Village(n) if self.village_of(i).is_some_and(|v| self.villages.number[v] == n) => {
                Right::OurVillages
            }
            House(_) | Village(_) | Craft(_) => Right::Theirs,
        }
    }

    /// Does the food on tile t lie in the home of others, where i has no business? Nobody takes that by the way, as one picks what
    /// grows: whoever is old enough to work has to set out to rob them. Small children eat wherever they are.
    pub fn others_larder(&self, i: usize, t: usize) -> bool {
        self.larders
            && (self.agents.age[i] >= crate::goals::offers::WORKS_FROM || self.care.table && self.fullness(i) >= EATS_ANYWHERE)
            && self.tiles.pile[t] > 0.0
            && self.home_on(t).is_some_and(|h| self.homes.owner[h] >= 0 && self.store_of(h).is_none() && !self.belongs(i, h))
    }

    /// The same for a meal on the spot: a helper eats at its master's.
    pub fn others_table(&self, i: usize, t: usize) -> bool {
        self.others_larder(i, t) && !self.home_on(t).is_some_and(|h| self.boards_at(i, h))
    }

    /// Whose the food is that lies on tile t.
    pub fn whose_heap(&self, t: usize) -> Whose {
        Whose::from(self.tiles.pile_whose[t])
    }

    /// Whose everything is that lies in home h.
    pub fn whose_home(&self, h: usize) -> Whose {
        match usize::try_from(self.homes.village[h]) {
            Ok(v) => self.whose_store(v),
            _ if self.homes.owner[h] < 0 => Nobody,
            _ => House(self.homes.house[h]),
        }
    }

    /// Whose food is that i puts down: its family's, unless it took that from others.
    pub fn whose_laid(&self, i: usize) -> Whose {
        match Whose::from(self.agents.held_whose[i]) {
            Nobody => House(self.agents.house[i]),
            other => other,
        }
    }

    /// Whose the food in the hands of i is: its own, unless it took that from others.
    pub fn whose_held(&self, i: usize) -> Whose {
        match Whose::from(self.agents.held_whose[i]) {
            Nobody => Person(self.agents.uid[i]),
            other => other,
        }
    }

    /// Those who live in a home with nobody else are a family of their own from now on, and take along
    /// whoever of their children is not grown up. `with` is the family whose home it is, if it has one.
    pub(super) fn join_house(&mut self, i: usize, with: Option<i32>) {
        let was = self.agents.house[i];
        let house = with.unwrap_or_else(|| {
            self.next_house += 1;
            self.next_house - 1
        });
        for j in 0..self.agents.len() {
            let child = self.parent_of(i, j) && self.agents.age[j] < ADULT;
            if j == i || child && self.agents.house[j] == was && self.agents.home[j] == self.agents.home[i] {
                self.agents.house[j] = house;
            }
        }
    }

    /// Home h is the family's of i from now on. A windbreak is a camp and changes nothing in a family, but
    /// whoever has a hut or house of its own while others keep the old one is a family of its own.
    pub(super) fn make_home(&mut self, i: usize, h: usize) {
        if self.homes.village[h] >= 0 {
            return;
        }
        let (t, was) = (self.homes.tile[h] as i32, self.agents.house[i]);
        if self.homes.strength[h] >= HUT && self.leaves_family(i, t as usize) {
            self.join_house(i, None);
            for j in 0..self.agents.len() {
                if self.agents.house[j] == was && self.agents.home[j] == t {
                    self.agents.house[j] = self.agents.house[i];
                }
            }
        }
        (self.homes.house[h], self.homes.kept[h]) = (self.agents.house[i], self.tick);
    }

    /// Whoever of the family is at home keeps it theirs.
    pub(super) fn keep_home(&mut self, h: usize) {
        let mut kept = false;
        self.each_inside(h, |j| kept |= self.agents.house[j] == self.homes.house[h]);
        if kept {
            self.homes.kept[h] = self.tick;
        }
    }

    /// A home is another's until its family has died out, or has not come back for a day. So whoever breaks
    /// into one has it only by keeping them out for so long.
    pub fn given_up(&self, h: usize) -> bool {
        let away = self.tick - self.homes.kept[h] > GIVEN_UP;
        self.homes.owner[h] < 0 || away && self.homes.village[h] < 0
    }

    /// Does anybody grown of the family of i live under another roof than the one on tile t?
    fn leaves_family(&self, i: usize, t: usize) -> bool {
        let a = &self.agents;
        (0..a.len()).any(|j| {
            let same = j != i && a.energy[j] > 0.0 && a.house[j] == a.house[i];
            let elsewhere = a.home[j] >= 0 && a.home[j] != t as i32;
            same && a.age[j] >= ADULT && elsewhere && self.roof(a.home[j].max(0) as usize) >= HUT
        })
    }

    /// The weapons that i put down where it stands are its family's from now on.
    pub(crate) fn leave_arms(&mut self, i: usize) {
        let mine = Person(self.agents.uid[i]).code();
        if let Some(k) = self.arms_on(self.tile(i)).filter(|&k| self.arms.whose[k] == mine) {
            self.arms.whose[k] = House(self.agents.house[i]).code();
        }
    }

    /// What the dead had goes to their family, what a family had that has died out is nobody's, and a claim on
    /// what lies about in the open lapses in time.
    pub(crate) fn settle_estates(&mut self) {
        if self.tick % self.every(ESTATES_EVERY) != 0 {
            return;
        }
        let a = &self.agents;
        let mut houses = vec![false; self.next_house.max(0) as usize];
        let mut people = std::collections::HashMap::new();
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            houses[a.house[i] as usize] = true;
            people.insert(a.uid[i], a.house[i]);
        }
        let stands = |code: i32| match Whose::from(code) {
            Person(uid) | Craft(uid) => people.contains_key(&uid),
            House(house) => houses[house as usize],
            Village(n) => self.villages.number.contains(&n),
            Nobody => true,
        };
        for (whose, look) in self.tiles.pile_whose.iter_mut().zip(&self.tiles.pile_look) {
            if *whose != 0 && (*look < 0 || !stands(*whose)) {
                *whose = 0;
            }
        }
        for k in 0..self.buckets.len() {
            let forgotten = self.home_on(self.buckets.tile[k] as usize).is_none() && self.tick - self.buckets.since[k] > CLAIM_LASTS;
            if self.buckets.sound[k] > 0.0 && (!stands(self.buckets.whose[k]) || forgotten) {
                self.buckets.whose[k] = 0;
            }
        }
        for k in 0..self.arms.len() {
            let t = self.arms.tile[k] as usize;
            let forgotten =
                self.home_on(t).is_none() && self.tick - self.arms.since[k] > CLAIM_LASTS;
            if !stands(self.arms.whose[k]) || forgotten {
                self.arms.whose[k] = 0;
            }
        }
    }

    /// Notes it when i helps itself to what is not its own, on tile t.
    pub(crate) fn watch_goods(&mut self, i: usize, t: usize, whose: Whose) {
        if self.right(i, whose) == Right::Theirs {
            self.catch_thief(i, t, whose);
        }
    }

    pub(crate) fn catch_thief(&mut self, i: usize, t: usize, whose: Whose) {
        let whom = match whose {
            Person(uid) | Craft(uid) => uid,
            _ => -1,
        };
        self.note(Kind::Pilfered, self.agents.uid[i], whom, t);
        self.see_thief(i, whose);
    }

    /// Whoever of the owners sees it happen thinks less of the thief from then on.
    fn see_thief(&mut self, i: usize, whose: Whose) {
        let here = self.tile(i);
        let mut saw = vec![];
        self.each_near(i, self.sight(), |j| {
            let owns = !matches!(self.right(j, whose), Right::Theirs | Right::Free);
            if owns && self.agents.asleep[j] <= 0 && self.clear_view(self.tile(j), here) {
                saw.push(j);
            }
        });
        for j in saw {
            self.resent(j, i, AFTER_THEFT, HATES_THEFT);
        }
    }
}
