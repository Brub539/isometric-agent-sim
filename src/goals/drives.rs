//! What each does who takes part in moving a herd. The plan says where to stand: see world/drives.rs.

use super::*;
use crate::world::drives::{Stage, DONE_WITH, FAILED, NO_PLAN};

/// Tiles from its place at which somebody is there.
const IN_PLACE: f64 = 0.6;

impl World {
    /// Calls the others if it has not done so yet, and then goes where the plan wants it, until that is over.
    pub(super) fn drive(&mut self, i: usize) -> Do {
        let q = match self.agents.plan[i] {
            NO_PLAN => match self.begin_drive(i) {
                Ok(q) => q,
                Err(why) => {
                    self.drive_refused[why as usize] += 1;
                    self.agents.no_drive[i] = self.tick + NO_DRIVE_FOR;
                    return Do::Stuck;
                }
            },
            FAILED => return Do::Stuck,
            DONE_WITH => return Do::Done,
            q => q as usize,
        };
        let uid = self.agents.uid[i];
        let plan = self.plans[q].as_ref();
        let Some((hand, stage)) =
            plan.and_then(|p| Some((*p.hands.iter().find(|h| h.uid == uid)?, p.stage)))
        else {
            return Do::Stuck;
        };
        self.agents.got_on[i] = self.tick;
        if self.agents.load[i] > 0.0 {
            return Do::Act(PUT_DOWN);
        }
        if stage == Stage::Closes {
            if let Some(next) = self.grabs_one(i, q) {
                return next;
            }
        }
        let what = match stage {
            Stage::Scouts => SCOUTS,
            _ if hand.waits => HOLDS_IT,
            _ => DRIVES_ON,
        };
        self.now_does(i, what);
        let (x, y) = hand.post;
        let grid = self.map.grid;
        let t = grid
            .tile((x as i32).clamp(0, grid.w as i32 - 1), (y as i32).clamp(0, grid.h as i32 - 1))
            .unwrap();
        self.agents.goal_at[i] = t as i32;
        if (self.agents.x[i] - x).hypot(self.agents.y[i] - y) < IN_PLACE || self.tile(i) == t {
            return Do::Act(REST);
        }
        let open = |w: &World, n: usize| !w.swims(n) && w.tiles.work[n] < 0 && w.tiles.home[n] < 0;
        let t = if open(self, t) {
            t
        } else {
            self.nearest_around(t, 3, |n| open(self, n)).unwrap_or(t)
        };
        match self.go(i, t) {
            Some(Do::Act(act)) => Do::Act(act),
            _ => Do::Act(REST),
        }
    }

    /// Whoever was called away from a pen, an animal or a lesson by hunger, thirst or the night goes on with it once that is
    /// seen to. Nobody has to make up their mind about it again.
    pub fn goes_on_with(&mut self, i: usize) -> bool {
        let a = &self.agents;
        let goal = a.unfinished[i];
        if !self.drives
            || goal == 0
            || self.light() < 0.3
            || a.ordered[i]
            || a.age[i] < offers::WORKS_FROM
        {
            return false;
        }
        if self.tick - a.left_it[i] > COMES_BACK_TO
            || a.failed[i] == goal && self.tick < a.failed_until[i]
        {
            self.agents.unfinished[i] = 0;
            return false;
        }
        let well = (a.energy[i] + a.broth[i]) / a.cap[i] >= 0.45
            && a.water[i] >= 0.45 * WATER_FULL
            && a.tired[i] < 0.7;
        if !well || a.goal[i] == goal {
            return false;
        }
        self.turns_back_to_herd(i);
        let place = self.place_for(i, goal).filter(|p| match goal {
            MAKE_PEN => self.pen_of(i).is_some_and(|q| self.pen_stands(q) < 1.0),
            BRING_ANIMAL => p.1.is_some_and(|k| self.is_our_animal(i, k)),
            _ => self.could_break_in(i),
        });
        self.agents.unfinished[i] = 0;
        let Some((at, who)) = place else { return false };
        self.begin_goal(i, goal, at, who);
        true
    }

    /// Whoever gets to one of the herd throws a rope around its neck, and from then on leads it home like any other.
    fn grabs_one(&mut self, i: usize, q: usize) -> Option<Do> {
        let herd = self.plans[q].as_ref()?.herd.clone();
        let free = herd
            .iter()
            .map(|h| h.0)
            .filter(|&a| self.animals.led[a] < 0 && self.gap2(i, a) <= REACH * REACH);
        let a =
            free.min_by(|&a, &b| self.gap2(i, a).total_cmp(&self.gap2(i, b)).then(a.cmp(&b)))?;
        if !self.may_be_herded(i, a) {
            return None;
        }
        if self.rng.unit() < self.can_hold(a) {
            let t = self.animal_tile(a);
            self.begin_goal(i, BRING_ANIMAL, t, Some(a));
            self.agents.aims[i] = -1;
            self.settle_mind(i, DONE);
            self.take_by_rope(i, a);
        }
        self.agents.got_on[i] = self.tick;
        Some(Do::Act(REST))
    }

    /// Each family that has a home sees to its animals in the time that one of it has to spare: it fetches one that it tied up
    /// somewhere, goes for cattle with others, teaches them, makes their gear, fences them in, and lays hay by. Which of it,
    /// and when, is laid down here, and nobody is called away from anything that matters.
    pub fn see_to_farms(&mut self) {
        if !self.farms || !self.may_drive() || self.light() < 0.3 || self.tick % SEES_TO_FARM != 0 {
            return;
        }
        self.give_calves();
        let mut seen: Vec<i32> = vec![];
        for i in 0..self.agents.len() {
            let a = &self.agents;
            let house = a.house[i];
            if a.energy[i] <= 0.0
                || a.age[i] < HIRED_FROM
                || a.home[i] < 0
                || house < 0
                || seen.contains(&house)
                || !self.has_time_to_drive(i)
                || self.leaves_its_herd(i)
            {
                continue;
            }
            let busy = (0..a.len()).any(|j| {
                a.energy[j] > 0.0
                    && self.farm_house(j) == house
                    && a.goal_at[j] >= 0
                    && matches!(
                        a.goal[j],
                        DRIVE | BRING_ANIMAL | BREAK_IN | MAKE_PEN | KEEP_ANIMALS
                    )
            });
            if busy {
                seen.push(house);
                continue;
            }
            let Some((goal, at, who)) = self.next_on_farm(i) else { continue };
            seen.push(house);
            self.may_become_herder(i, goal);
            self.begin_goal(i, goal, at, who);
            self.settle_mind(i, DONE);
        }
    }

    /// The grown with a finished home of their own.
    fn heads_of_homes(&self) -> Vec<usize> {
        let a = &self.agents;
        let housed = |i: usize| {
            let h = usize::try_from(a.home[i]).ok().and_then(|t| self.home_on(t));
            h.is_some_and(|h| self.homes.strength[h] >= HUT && self.belongs(i, h))
        };
        (0..a.len())
            .filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.house[i] >= 0 && housed(i))
            .collect()
    }

    /// When a family has died out the nearest neighbours take on its animals, its pen, its plow and its sledge.
    pub(crate) fn hand_down_herds(&mut self) {
        if !self.farms || !self.may_drive() || self.tick % SEES_TO_FARM != 0 {
            return;
        }
        let (a, b) = (&self.agents, &self.animals);
        let lives: std::collections::BTreeSet<i32> =
            (0..a.len()).filter(|&i| a.energy[i] > 0.0).map(|i| a.house[i]).collect();
        let mut left = std::collections::BTreeMap::<i32, usize>::new();
        for k in (0..b.len()).filter(|&k| b.food[k] > 0.0 && b.owner[k] >= 0) {
            if !lives.contains(&b.owner[k]) {
                left.entry(b.owner[k]).or_insert(k);
            }
        }
        if left.is_empty() {
            return;
        }
        let heads = self.heads_of_homes();
        for (house, k) in left {
            let (x, y) = (self.animals.x[k], self.animals.y[k]);
            let far = |&i: &usize| {
                let (u, v) = self.map.grid.centre(self.agents.home[i] as usize);
                (u - x).hypot(v - y)
            };
            let near = heads.iter().copied().filter(|i| far(i) <= GIVEN_WITHIN);
            let Some(i) = near.min_by(|p, q| far(p).total_cmp(&far(q)).then(p.cmp(q))) else { continue };
            let heir = self.agents.house[i];
            self.animals.owner.iter_mut().filter(|h| **h == house).for_each(|h| *h = heir);
            if self.pens.iter().all(|p| p.house != heir) {
                self.pens.iter_mut().filter(|p| p.house == house).for_each(|p| p.house = heir);
            }
            if self.team_of(heir).is_none() {
                self.teams.house.iter_mut().filter(|h| **h == house).for_each(|h| *h = heir);
            }
            self.handed_down += 1;
        }
    }

    /// A family with more cattle than it needs gives one that is tame already to people it knows nearby who have none. They fetch
    /// it, and need no drive for their first.
    fn give_calves(&mut self) {
        let mut herds = std::collections::BTreeMap::<i32, Vec<usize>>::new();
        let b = &self.animals;
        for k in (0..b.len()).filter(|&k| b.owner[k] >= 0 && b.food[k] > 0.0 && b.kind[k] == GRAZER)
        {
            herds.entry(b.owner[k]).or_default().push(k);
        }
        let a = &self.agents;
        let heads = self.heads_of_homes();
        let mut gifts = vec![];
        let mut has: Vec<i32> = herds.keys().copied().collect();
        for (&house, herd) in herds.iter().filter(|(_, herd)| herd.len() > WANTS_CATTLE) {
            let b = &self.animals;
            let fit = |&&k: &&usize| {
                let free = b.led[k] < 0 && b.pressed[k] < 0 && b.errand[k] == 0;
                free && b.taught[k] < BROKEN_IN && b.calm[k] >= TAME && b.age[k] >= GIVEN_FROM
            };
            let Some(&k) = herd.iter().filter(fit).max_by_key(|&&k| (b.age[k], k)) else {
                continue;
            };
            let pairs = heads
                .iter()
                .filter(|&&i| a.house[i] == house)
                .flat_map(|&i| heads.iter().map(move |&j| (i, j)));
            let near = |(i, j): &(usize, usize)| {
                let (x, y) = self.map.grid.centre(a.home[*i] as usize);
                let (u, v) = self.map.grid.centre(a.home[*j] as usize);
                (x - u).hypot(y - v)
            };
            let knows = |&(i, j): &(usize, usize)| {
                let same = a.village[i] >= 0 && a.village[i] == a.village[j];
                !has.contains(&a.house[j])
                    && near(&(i, j)) <= GIVEN_WITHIN
                    && (same || self.on_good_terms(i, j) >= COMES_FOR)
            };
            if let Some((i, j)) =
                pairs.filter(knows).min_by(|p, q| near(p).total_cmp(&near(q)).then(p.cmp(q)))
            {
                has.push(a.house[j]);
                gifts.push((i, j, k));
            }
        }
        for (i, j, k) in gifts {
            self.animals.owner[k] = self.agents.house[j];
            self.given += 1;
            self.good_turn(i, j, LIKES_FOOD);
        }
    }

    /// What the animals of i's family need next, and i could do.
    pub fn next_on_farm(&self, i: usize) -> Option<(u8, usize, Option<usize>)> {
        let failed =
            |goal: u8| self.agents.failed[i] == goal && self.tick < self.agents.failed_until[i];
        let herd = self.herd_at_home(i);
        let cattle = herd.iter().filter(|&&a| self.animals.kind[a] == GRAZER).count();
        let home = usize::try_from(self.farm_home(i)).ok()?;
        let housed = self
            .home_on(home)
            .is_some_and(|h| self.homes.strength[h] >= HUT && (self.agents.herds[i] >= 0 || self.belongs(i, h)));
        let closed = self.pen_of(i).is_some_and(|p| self.pen_stands(p) >= 1.0);
        let could = |goal: u8| !failed(goal) && self.could_husband(i, goal, home);
        let tied = (0..self.animals.len()).filter(|&k| {
            self.is_our_animal(i, k)
                && self.gap2(i, k) < HERD_WITHIN * HERD_WITHIN
                && self.may_be_herded(i, k)
        });
        let tied =
            tied.min_by(|&a, &b| self.gap2(i, a).total_cmp(&self.gap2(i, b)).then(a.cmp(&b)));
        let a = &self.agents;
        let hungry = a.energy[i] + a.broth[i] < 0.85 * a.cap[i];
        if hungry && herd.iter().any(|&k| self.gives_milk(k)) && could(KEEP_ANIMALS) {
            return Some((KEEP_ANIMALS, home, None));
        }
        // Those that are more than it needs feed it.
        if hungry && herd.len() > BREEDERS && self.agents.herds[i] < 0 && could(SLAUGHTER) {
            return Some((SLAUGHTER, home, None));
        }
        // Teaching comes before fetching the next one: of a large herd some are always out somewhere, and come home by themselves.
        if !failed(BREAK_IN) && self.could_break_in(i) {
            return Some((BREAK_IN, home, None));
        }
        if let Some(k) = tied.filter(|_| cattle < WANTS_CATTLE && !failed(BRING_ANIMAL)) {
            return Some((BRING_ANIMAL, self.animal_tile(k), Some(k)));
        }
        let hungry = herd.iter().any(|&a| self.animals.food[a] < USUAL_STORES);
        let stack = self.hay_place(i).map_or(0.0, |t| self.tiles.hay[t]);
        let wild = herd.iter().any(|&a| self.animals.calm[a] < TAME);
        if cattle > 0
            && (wild || hungry || stack < 0.5 * HAY_EACH * cattle as f64)
            && could(KEEP_ANIMALS)
        {
            return Some((KEEP_ANIMALS, home, None));
        }
        if cattle < WANTS_CATTLE && self.agents.herds[i] < 0 && !failed(DRIVE) && self.could_drive(i) {
            return Some((DRIVE, home, None));
        }
        if cattle >= 2 && housed && !closed && could(MAKE_PEN) {
            return Some((MAKE_PEN, home, None));
        }
        None
    }
}
