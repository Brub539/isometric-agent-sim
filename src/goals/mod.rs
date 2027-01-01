//! What people set out to do, and how it is done. A mind says what, where and with whom (see
//! `constants::goals` for the list); here the body finds out what comes next, tick by tick, from how things
//! stand: what it carries, what is there already, who has gone. So a job goes on from wherever it is, whoever
//! began it, and it is only ever done with acts that the world knows: every step is walked and every load
//! carried. Nothing here picks a goal.

pub mod breaks;
pub mod doing;
pub mod errands;
pub mod terrain;
pub mod hired;
pub mod nature;
pub mod offers;

use crate::constants::*;
use crate::simulation::World;

/// What comes next for whoever is at something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Act(u8),
    Done,
    /// It cannot be gone on with.
    Stuck,
}

/// What somebody is busy with on the way to a goal, for whoever watches: `agents.goal_step`.
pub const SETS_OUT: u8 = 0;
pub const WALKS: u8 = 1;
pub const FETCHES_WOOD: u8 = 2;
pub const FETCHES_STONE: u8 = 3;
pub const FETCHES_ORE: u8 = 4;
pub const FETCHES_FOOD: u8 = 5;
pub const WORKS: u8 = 6;
pub const LIGHTS_FIRE: u8 = 7;
pub const SHARPENS: u8 = 8;
pub const WAITS: u8 = 9;
pub const CARRIES: u8 = 10;
pub const STEPS: [&str; 11] = [
    "sets out",
    "walks there",
    "fetches wood",
    "fetches stone",
    "fetches ore",
    "fetches food",
    "is at work",
    "lights a fire",
    "sharpens a tool",
    "waits",
    "carries it there",
];

/// The end of a job that somebody had posted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JobEnd {
    pub job: i32,
    /// The row of whoever did it, or didn't, and of nobody else: rows are given to others in time.
    pub who: usize,
    pub uid: i32,
    /// Is what was asked for there? Otherwise it was given up, and what was done of it stays in the world.
    pub done: bool,
}

impl World {
    /// Says how the job of i ended, if it was at one. Whoever posts jobs reads `job_ends` and clears it.
    pub fn job_ends(&mut self, i: usize, done: bool) {
        let job = std::mem::replace(&mut self.agents.job[i], -1);
        if job >= 0 {
            self.job_ends.push(JobEnd { job, who: i, uid: self.agents.uid[i], done });
        }
    }

    /// Begins a goal for a job that somebody posted, by its number there.
    pub fn begin_job(&mut self, i: usize, job: i32, goal: u8, at: usize, who: Option<usize>) {
        self.begin_goal(i, goal, at, who);
        self.agents.job[i] = job;
    }

    /// From now on i is at this. `at` is the tile that it is about, and `who` the row of a person or, for a
    /// hunt, of an animal.
    pub fn begin_goal(&mut self, i: usize, goal: u8, at: usize, who: Option<usize>) {
        self.job_ends(i, false);
        self.leave_place(i);
        // What and about where is chosen by now. How it fits in there is worked out.
        let at = match goal {
            SETTLE => self.home_place(i, self.heart(at)),
            WALL => self.wall_place(i, at),
            TEND => self.field_place(at),
            _ => self.heart(at),
        };
        let had = self.stands_at(i, goal, at);
        let uid = who.map_or(-1, |j| if goal == CHASE { self.animals.uid[j] } else { self.agents.uid[j] });
        let tick = self.tick;
        let mine = match goal {
            SMITH => self.map.vein[at].max(self.map.vein[self.tile(i)]),
            MASON => self.map.quarry[self.tile(i)],
            _ => -1,
        };
        let a = &mut self.agents;
        (a.mine[i], a.makes[i]) = (mine, 0);
        (a.goal[i], a.goal_at[i], a.goal_who[i]) = (goal, at as i32, uid);
        a.goal_row[i] = who.map_or(-1, |j| j as i32);
        (a.goal_since[i], a.goal_asked[i], a.got_on[i]) = (tick, tick, tick);
        (a.goal_had[i], a.goal_to[i], a.goal_step[i], a.goal_did[i]) = (had, -1, SETS_OUT, 0);
        (a.ordered[i], a.seeks[i], a.bumps[i], a.detour[i], a.job[i]) = (false, 0, 0, -1, -1);
        a.rungs_at[i] = -1;
        a.helps[i] = -1;
        if who.is_some() {
            if goal == CHASE {
                a.stalks[i] = uid;
            } else {
                a.meets[i] = uid;
            }
        }
    }

    /// i does what j is at, for j and at the same place, or stays with it where that is no more.
    pub fn join_in(&mut self, i: usize, j: usize) {
        if !self.may_join(i, j) {
            return self.begin_goal(i, VISIT, self.tile(j), Some(j));
        }
        let a = &self.agents;
        let (goal, at, uid) = (a.goal[j], a.goal_at[j] as usize, a.uid[j]);
        let who = if goal == CHASE { usize::try_from(a.goal_row[j]).ok() } else { self.goal_person(j) };
        self.begin_goal(i, goal, at, who);
        self.agents.helps[i] = uid;
    }

    /// Is j at something that i could lend a hand with?
    pub fn may_join(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        let same = a.goal[i] == a.goal[j] && a.goal_at[i] == a.goal_at[j];
        let prey = a.goal[j] != CHASE || usize::try_from(a.goal_row[j]).is_ok_and(|k| k < self.animals.len() && self.animals.food[k] > 0.0);
        a.goal_at[j] >= 0 && a.asleep[j] <= 0 && !same && prey && SHARED.contains(&a.goal[j]) && self.has_room_beside(i, j)
    }

    /// Is there still a place for i at what j is at?
    fn has_room_beside(&self, i: usize, j: usize) -> bool {
        let (goal, t) = (self.agents.goal[j], self.agents.goal_at[j] as usize);
        let what = match goal {
            TEND => self.use_of(i, FARM, t),
            GATHER => return self.food_use(t).is_none_or(|what| self.has_room(i, what, t) || self.another_like(i, GATHER, t).is_some()),
            SETTLE | MASON => self.use_of(i, BUILD, t),
            _ => None,
        };
        what.is_none_or(|what| self.has_room(i, what, t) || goal == TEND && self.another_like(i, TEND, t).is_some())
    }

    /// Somebody from outside tells i to do this. It goes at it like anybody else, and gives up only when it
    /// cannot be done or its life is at stake.
    pub fn order(&mut self, i: usize, goal: u8, at: usize, who: Option<usize>) {
        match who.filter(|_| goal == JOIN) {
            Some(j) => self.join_in(i, j),
            None => self.begin_goal(i, goal, at, who),
        }
        self.agents.ordered[i] = true;
        self.agents.failed[i] = u8::MAX;
    }

    /// The nearest place that is right for this goal, and whoever it is about: for whoever tells i to do it.
    pub fn place_for(&self, i: usize, goal: u8) -> Option<(usize, Option<usize>)> {
        let (a, t) = (&self.agents, self.tile(i));
        let far = |n: usize| {
            let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(n));
            (x - u).pow(2) + (y - v).pow(2)
        };
        let at = |v: i32| usize::try_from(v).ok().map(|t| (t, None));
        let nearest = |fit: &dyn Fn(usize) -> bool| {
            (0..self.map.kind.len()).filter(|&n| fit(n)).min_by_key(|&n| far(n)).map(|n| (n, None))
        };
        let person = |fit: &dyn Fn(usize) -> bool| {
            let near = (0..a.len()).filter(|&j| j != i && a.energy[j] > 0.0 && fit(j) && self.apart2(i, j) < 36.0);
            let near = near.min_by(|&p, &q| self.apart2(i, p).total_cmp(&self.apart2(i, q)));
            near.map(|j| (self.tile(j), Some(j)))
        };
        let leaves = |n: usize| usize::try_from(self.tiles.plant_at[n]).is_ok_and(|f| self.food_on(f) > 0.3);
        let stood = |n: usize| self.home_on(n).is_none_or(|h| self.belongs(i, h));
        match goal {
            WATER => nearest(&|n| self.tiles.wet[n]),
            MEAL | GATHER | TEND => nearest(&|n| leaves(n) && stood(n)),
            FEED => person(&|j| a.gut[j] < 0.5 * a.mass[j]),
            JOIN => person(&|j| self.may_join(i, j)),
            PLANT_TREES => nearest(&|n| self.wants_trees(n) && stood(n)),
            ATTACK | VISIT => person(&|_| true),
            CHASE => {
                let game = (0..self.animals.len()).filter(|&k| self.animals.food[k] > 0.0 && self.animals.kind[k] == GRAZER);
                let game = game.map(|k| (self.gap2(i, k), k)).filter(|k| k.0 < 100.0);
                game.min_by(|p, q| p.0.total_cmp(&q.0)).map(|(_, k)| (self.animal_tile(k), Some(k)))
            }
            FIREWOOD | MASON | COOPER | PUT_BY => at(a.home[i]),
            SETTLE => at(a.home[i]).or(Some((t, None))),
            TOOL => at(self.map.stones[t]),
            SMITH => at(self.map.vein[t]),
            BOW_MAKING => at(self.map.wood[t]),
            SPEAR_MAKING => nearest(&|n| self.map.trees_at(n)),
            LIGHT_FIRE => at(self.map.wood[t]),
            MARK_LAND => nearest(&|n| self.may_post(i, n)),
            WALL => {
                let (x, y) = self.map.grid.place(t);
                (1..AROUND).filter_map(|k| self.map.grid.tile(x + STEP_X[k], y + STEP_Y[k])).find(|&n| self.may_raise(i, n)).map(|n| (n, None))
            }
            _ => Some((t, None)),
        }
    }

    /// The row of the person that the goal of i is about, if that one is still alive.
    pub fn goal_person(&self, i: usize) -> Option<usize> {
        let a = &self.agents;
        let j = usize::try_from(a.goal_row[i]).ok().filter(|_| a.goal[i] != CHASE)?;
        (a.uid[j] == a.goal_who[i] && a.energy[j] > 0.0).then_some(j)
    }

    /// i gives this up for a while: it will not try the same in the same place.
    pub fn fails(&mut self, i: usize) {
        let until = self.tick + GIVES_UP;
        let a = &mut self.agents;
        (a.failed[i], a.failed_at[i], a.failed_until[i]) = (a.goal[i], a.goal_at[i], until);
    }

    /// The one number that tells how far things are that a goal is about, taken when it begins.
    fn stands_at(&self, i: usize, goal: u8, at: usize) -> f64 {
        let home = self.home_on(at);
        match goal {
            SETTLE | MASON => home.map_or(0.0, |h| self.homes.strength[h]),
            COOPER => home.map_or(0.0, |h| self.homes.barrels[h].floor()),
            FIREWOOD => home.map_or(0.0, |h| self.homes.wood[h]),
            PLANT_TREES => self.tiles.trees[at],
            WALL => self.work_on(at).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]),
            ATTACK | RAID => self.agents.held[i],
            SMITH => self.agents.iron[i] * self.agents.tool[i],
            _ => 0.0,
        }
    }

    /// How far i has come with what it is at, from 0 to 1, as far as that can be told.
    pub fn progress(&self, i: usize) -> f64 {
        let a = &self.agents;
        let home = usize::try_from(a.goal_at[i]).ok().and_then(|t| self.home_on(t));
        let load = |ware| if self.ware_of(i) == Some(ware) { a.load[i] } else { 0.0 };
        use crate::world::mines::Ware::{Ore, Stone, Wood};
        match a.goal[i] {
            GATHER | FEED => a.held[i] / self.arms_full(i).max(1e-6),
            SETTLE => home.map_or(0.0, |h| self.homes.strength[h] / HOUSE),
            SMITH => 0.4 * load(Ore) + 0.6 * a.cut[i] * load(Ore),
            MASON => 0.4 * load(Stone) + 0.4 * a.cut[i] * load(Stone),
            COOPER | WALL | FIREWOOD | LIGHT_FIRE => 0.5 * load(Wood),
            TOOL => a.tool[i],
            SPEAR_MAKING => a.spear[i],
            BOW_MAKING => a.bow[i],
            _ => 0.0,
        }
        .min(1.0)
    }
}
