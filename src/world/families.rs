//! What families do for their children. Parents bring food to a hungry child before they work for the village, keep enough at home for
//! every mouth there, and work longer the more children they have. A hungry child goes home first, then to the store of its village, and
//! only one that starves sits down at the table of strangers. A child that has lost both parents is taken in by relatives, or else by
//! somebody of its village. All of this is a habit between two pieces of work: whoever is in need, in danger or at paid work sees to that
//! first. FAMILIES=0 is a world without, and FEEDS_OWN, LARDER, LONGER, TABLE and TAKES_IN with 0 leave out a part.

use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// Which of these habits people have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Care {
    pub feeds: bool,
    pub stores: bool,
    pub longer: bool,
    pub table: bool,
    pub takes_in: bool,
}

impl Care {
    pub const ALL: Care = Care { feeds: true, stores: true, longer: true, table: true, takes_in: true };
    pub const NONE: Care = Care { feeds: false, stores: false, longer: false, table: false, takes_in: false };
}

impl World {
    /// How full i is, from 0 to 1, with what it has just eaten.
    pub fn fullness(&self, i: usize) -> f64 {
        (self.agents.energy[i] + self.agents.broth[i]) / self.agents.cap[i]
    }

    /// Does i look after j: as its parent, or because it has taken it in?
    pub fn minds(&self, i: usize, j: usize) -> bool {
        self.parent_of(i, j) || self.agents.guardian[j] == self.agents.uid[i]
    }

    /// The home that i lives in, if it stands and is its family's.
    fn table_of(&self, i: usize) -> Option<usize> {
        let t = usize::try_from(self.agents.home[i]).ok()?;
        self.home_on(t).is_some_and(|h| self.homes.owner[h] >= 0 && self.homes.village[h] < 0).then_some(t)
    }

    /// Now and then: how the children of everybody are, and who has nobody.
    pub(crate) fn see_to_families(&mut self) {
        self.note_meals();
        if self.care == Care::NONE || self.tick % self.every(FAMILIES_EVERY) != 0 {
            return;
        }
        if self.tick % DAY == 0 {
            self.agents.ways_home.fill(0);
        }
        let rows: std::collections::HashMap<i32, usize> = (0..self.agents.len()).filter(|&i| self.agents.energy[i] > 0.0).map(|i| (self.agents.uid[i], i)).collect();
        self.agents.brood.fill(0);
        self.agents.hungry_brood.fill(0);
        for j in 0..self.agents.len() {
            if self.agents.energy[j] <= 0.0 || self.agents.age[j] >= ADULT {
                continue;
            }
            let a = &self.agents;
            let of = |uid: i32| rows.get(&uid).copied().filter(|_| uid >= 0);
            let (mother, father) = (of(a.mother[j]), of(a.father[j]));
            let mut minders = [mother, father, None];
            if mother.or(father).is_none() && self.care.takes_in {
                minders[2] = of(a.guardian[j]).or_else(|| self.takes_in(j));
            }
            let hungry = self.agents.age[j] >= CARRIED && self.fullness(j) < CHILD_IN_NEED;
            for i in minders.into_iter().flatten() {
                self.agents.brood[i] += 1;
                self.agents.hungry_brood[i] += hungry as i32;
            }
            // A child lives where those live who look after it.
            if self.care.takes_in && self.table_of(j).is_none() {
                if let Some(t) = minders.into_iter().flatten().find_map(|i| self.table_of(i)) {
                    self.agents.home[j] = t as i32;
                }
            }
        }
    }

    /// Who took food from the home of others, and who gave some to whom: only for whoever watches.
    fn note_meals(&mut self) {
        for k in 0..self.events.len() {
            let (kind, who, whom, t) = (self.events[k].kind, self.events[k].who, self.events[k].whom, self.events[k].tile as i32);
            if kind == Kind::Stole {
                if let Some(i) = self.row_of(who) {
                    (self.agents.stole_from[i], self.agents.stole_at[i]) = (t, self.tick);
                }
            } else if kind == Kind::Gave {
                if let Some(j) = self.row_of(whom) {
                    (self.agents.fed_by[j], self.agents.fed_at[j]) = (who, self.tick);
                }
            }
        }
    }

    /// Who looks after child j first: its mother, its father, or whoever has taken it in.
    pub fn minder_of(&self, j: usize) -> Option<usize> {
        let a = &self.agents;
        [a.mother[j], a.father[j], a.guardian[j]].into_iter().filter(|&uid| uid >= 0).find_map(|uid| self.row_of(uid))
    }

    /// Finds somebody for child j, whose parents are dead: first who lives with it, then a relative, then somebody of its village, and
    /// of those whoever has most to eat and fewest children.
    fn takes_in(&mut self, j: usize) -> Option<usize> {
        let a = &self.agents;
        let rank = |i: usize| {
            let near = if a.house[i] == a.house[j] && a.home[i] == a.home[j] {
                3.0
            } else if a.line[i] == a.line[j] {
                2.0
            } else if a.village[i] >= 0 && a.village[i] == a.village[j] {
                1.0
            } else {
                return None;
            };
            let far = self.apart2(i, j).sqrt();
            (far <= TAKEN_IN_FROM).then(|| 4.0 * near + self.fullness(i) + self.table_of(i).is_some() as u8 as f64 - 0.2 * a.children[i].min(5) as f64 - far / TAKEN_IN_FROM)
        };
        let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT);
        let best = grown.filter_map(|i| rank(i).map(|r| (r, i))).max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)))?.1;
        let a = &mut self.agents;
        (a.guardian[j], a.house[j], a.home[j], a.village[j]) = (a.uid[best], a.house[best], a.home[best], a.village[best]);
        self.taken_in += 1;
        Some(best)
    }

    /// For how many days a family wants food at home: for one while things grow, and from the harvest on for the rest of the winter.
    pub fn days_wanted(&self) -> f64 {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        let saves = self.harvests && (RIPE_FROM..WINTER_ENDS).contains(&year);
        if saves { ((WINTER_ENDS - year) * (YEAR / DAY) as f64).max(LARDER_DAYS) } else { LARDER_DAYS }
    }

    /// Food that the home on tile t lacks for all who live there.
    pub fn larder_lacks(&self, t: usize) -> f64 {
        let mouths = (0..self.agents.len()).filter(|&j| self.agents.energy[j] > 0.0 && self.agents.home[j] == t as i32);
        let eats: f64 = mouths.map(|j| if self.agents.age[j] < ADULT { 0.4 + 0.6 * self.agents.age[j] as f64 / ADULT as f64 } else { 1.0 }).sum();
        (self.burns * A_MOUTH_A_DAY * self.days_wanted() * eats - self.tiles.pile[t]).min(self.room_left(t))
    }

    /// Days for which the food at home lasts all who live in the home on tile t, for whoever watches.
    pub fn days_of_food(&self, t: usize) -> f64 {
        let mouths = (0..self.agents.len()).filter(|&j| self.agents.energy[j] > 0.0 && self.agents.home[j] == t as i32).count();
        self.tiles.pile[t] / (self.burns * A_MOUTH_A_DAY * mouths.max(1) as f64)
    }

    /// Ticks that i works in a day: longer for every child that it has to feed.
    pub fn a_days_work(&self, i: usize) -> i32 {
        let children = if self.care.longer { self.agents.brood[i].min(CHILDREN_COUNT) } else { 0 };
        A_DAYS_WORK + (A_DAYS_WORK as f64 * WORKS_LONGER * children as f64) as i32
    }

    /// Between two things, or when a child cries: i sees to its children first, if it has any and there is something to do for them.
    pub fn sees_to_children(&mut self, i: usize, why: u8) -> bool {
        let a = &self.agents;
        if a.brood[i] == 0 || a.ordered[i] || a.age[i] < ADULT || self.is_below(i) || a.bears[i] >= 0 {
            return false;
        }
        // What it tried for them came to nothing: it does something else for a while.
        if why == STUCK && std::mem::replace(&mut self.agents.for_child[i], false) {
            self.agents.lets_be[i] = self.tick + TRIES_AGAIN;
        }
        let a = &self.agents;
        let calm = a.water[i] > 0.45 * WATER_FULL && a.hurt[i] < 0.35 && a.core[i] >= 35.5 && a.sick[i] <= 0 && self.weary(i) < 0.8;
        if !calm || self.tick < a.lets_be[i] || !matches!(why, DONE | STUCK | RESTLESS | NEW_HOUR | CALLED) {
            return false;
        }
        let paid = a.job[i] >= 0;
        let next = self.brings_to_child(i, paid).or_else(|| if paid || !matches!(why, DONE | STUCK | RESTLESS) { None } else { self.fills_larder(i) });
        let Some((goal, t, who)) = next else {
            self.agents.for_child[i] = false;
            return false;
        };
        self.agents.ways_home[i] += (goal == GATHER && self.agents.hungry_brood[i] == 0) as i32;
        self.begin_goal(i, goal, t, who);
        self.agents.for_child[i] = true;
        true
    }

    /// Food for the hungriest child of i, out of its hands, from home or close by, from the store, or from further off. Whoever is at paid
    /// work leaves it only for a child that starves.
    fn brings_to_child(&self, i: usize, paid: bool) -> Option<(u8, usize, Option<usize>)> {
        let a = &self.agents;
        if !self.care.feeds || a.hungry_brood[i] == 0 || self.fullness(i) < STARVING {
            return None;
        }
        let least = if paid { EATS_ANYWHERE } else { CHILD_IN_NEED };
        let reach = KNOWS_CHILD.min(2.0 * self.sight() - 1.0);
        let needs = |j: usize| {
            let fed = self.fullness(j);
            let free = a.energy[j] > 0.0 && (CARRIED..ADULT).contains(&a.age[j]) && !a.carried[j] && self.minds(i, j);
            free && fed < least && fed < self.fullness(i) && a.gut[j] < 0.6 * GUT * a.mass[j] && self.apart2(i, j) <= reach * reach
        };
        // Who is old enough walks home if there is food, and one parent is enough.
        let sees_to_itself = |j: usize| a.age[j] >= crate::goals::offers::WORKS_FROM && self.table_of(j).is_some_and(|t| self.tiles.pile[t] > 0.3);
        let seen_to = |j: usize| (0..a.len()).any(|k| k != i && a.energy[k] > 0.0 && a.goal[k] == FEED && a.goal_who[k] == a.uid[j]);
        let j = (0..a.len()).filter(|&j| needs(j) && !sees_to_itself(j) && !seen_to(j)).min_by(|&p, &q| self.fullness(p).total_cmp(&self.fullness(q)))?;
        let bad = a.held[i] > 0.0 && a.held_bitter[i] > NOT_FOR_CHILDREN;
        if bad {
            return None;
        }
        if a.held[i] > 0.15 || self.food_near(i, 8.0).is_some() {
            return Some((FEED, self.tile(j), Some(j)));
        }
        let (home, store) = (self.table_of(i), self.village_of(i).filter(|&v| self.storehouse(v).is_some()));
        if let Some(t) = home.filter(|&t| self.tiles.pile[t] > 0.3 && self.gap_to(i, t) <= KNOWS_CHILD) {
            return Some((GATHER, t, None));
        }
        if let Some(t) = store.filter(|&v| self.allowance(i, v).max(self.due_to_children(i, v)).min(self.stored(v)) > 0.3).map(|v| self.villages.tile[v] as usize).filter(|&t| self.gap_to(i, t) <= KNOWS_CHILD) {
            return Some((COLLECT, t, None));
        }
        self.food_from(i, self.tile(i)).map(|t| (GATHER, t, None))
    }

    /// What i may take from the store of village v for its hungry children, beside its own share: a ration for each.
    pub(super) fn due_to_children(&self, i: usize, v: usize) -> f64 {
        let hungry = if self.care.feeds { self.agents.hungry_brood[i].min(CHILDREN_COUNT) } else { 0 };
        if hungry == 0 {
            return 0.0;
        }
        (RATION * hungry as f64 - self.agents.drew[i]).clamp(0.0, self.stored(v))
    }

    /// The nearest plant around t from which i may bring food home.
    fn food_from(&self, i: usize, t: usize) -> Option<usize> {
        if self.light() < 0.3 {
            return None;
        }
        let holds = self.agents.held_look[i];
        let fits = |n: usize| {
            let Ok(f) = usize::try_from(self.tiles.plant_at[n]) else { return false };
            // What a field bears is for the harvest: its leaves make the grain.
            (self.is_ripe() || !self.is_field(n))
                && self.food_on(f) >= WORTH_BRINGING
                && self.plants.bitter[f] <= NOT_FOR_CHILDREN
                && (holds < 0 || holds == self.plants.look[f] as i8)
                && self.home_on(n).is_none()
                && self.grows_for_others(i, n) <= 0.0
                && self.food_use(n).is_none_or(|what| self.has_room(i, what, n))
        };
        self.nearest_around(t, PROVIDES_FROM, fits)
    }

    /// What i does next to have enough at home: it brings what it holds, goes on with its own field, which feeds the family for
    /// longest, or fetches what grows wild.
    fn fills_larder(&self, i: usize) -> Option<(u8, usize, Option<usize>)> {
        let a = &self.agents;
        let home = self.table_of(i).filter(|_| self.care.stores && self.fullness(i) >= FIT_TO_PROVIDE)?;
        let lacks = self.larder_lacks(home);
        if lacks <= WORTH_BRINGING {
            return None;
        }
        if a.held[i] >= WORTH_BRINGING {
            return Some((PUT_BY, home, None));
        }
        if self.fills_arms(i) {
            return None;
        }
        if let Some((goal, t)) = self.own_field(i) {
            return Some((goal, t, None));
        }
        if self.light() < 0.3 || a.ways_home[i] >= WAYS_A_DAY + a.brood[i].min(CHILDREN_COUNT) {
            return None;
        }
        self.food_from(i, home).filter(|&t| self.gap_to(i, t) <= KNOWS_CHILD).map(|t| (GATHER, t, None))
    }
}
