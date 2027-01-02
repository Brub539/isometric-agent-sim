//! What people set out to do, and how it is done. A mind says what, where and with whom (see
//! `constants::goals` for the list); here the body finds out what comes next, tick by tick, from how things
//! stand: what it carries, what is there already, who has gone. So a job goes on from wherever it is, whoever
//! began it, and it is only ever done with acts that the world knows: every step is walked and every load
//! carried. Nothing here picks a goal.

pub mod breaks;
pub mod carting;
pub mod cores;
pub mod burying;
pub mod caring;
pub mod doing;
pub mod errands;
pub mod fishing;
pub mod icefish;
pub mod herding;
pub mod terrain;
pub mod hired;
pub mod hours;
pub mod mining;
pub mod muck;
pub mod nature;
pub mod offers;
pub mod packing;
pub mod sailing;
pub mod services;
pub mod steady;
pub mod drives;
pub mod teams;
pub mod water;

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
pub const FETCHES_SALT: u8 = 11;
pub const ROWS: u8 = 12;
pub const SAILS: u8 = 13;
pub const HOLDS_ROD: u8 = 14;
pub const MAKES_ROD: u8 = 15;
pub const DIGS_FOR_BAIT: u8 = 16;
pub const CUTS_FISH: u8 = 17;
pub const CUTS_HOLE: u8 = 18;
pub const DIGS: u8 = 19;
pub const DEEP: u8 = 20;
pub const SETS_PROPS: u8 = 21;
pub const LAYS_RAILS: u8 = 22;
pub const LEADS: u8 = 23;
/// Goes to fetch a team, walks behind a plow, and loads a sledge.
pub const FETCHES_TEAM: u8 = 24;
pub const PLOWS: u8 = 25;
pub const LOADS: u8 = 26;
/// Looks whether a herd is still there, pushes it on, and waits where it is to come to.
pub const SCOUTS: u8 = 27;
pub const DRIVES_ON: u8 = 28;
pub const HOLDS_IT: u8 = 29;
/// In an attack: see attack/moves.rs.
pub const TAKES_PLACE: u8 = 30;
pub const WAITS_FOR_OTHERS: u8 = 31;
pub const STRIKES: u8 = 32;
pub const HOLDS_SHIELD: u8 = 33;
pub const GETS_ASIDE: u8 = 34;
pub const HELPS_OUT: u8 = 35;
pub const GOES_AFTER: u8 = 36;
pub const BREAKS_OFF: u8 = 37;
/// Puts food and water into its pack before it goes.
pub const PACKS: u8 = 38;
pub const STEPS: [&str; 39] = [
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
    "fetches salt",
    "rows",
    "lets the wind do it",
    "holds a rod",
    "makes a rod",
    "digs for bait",
    "cuts up the catch",
    "cuts a hole in the ice",
    "breaks rock",
    "is below ground",
    "sets props",
    "lays rails",
    "leads an animal",
    "fetches the animals",
    "plows",
    "loads the sledge",
    "looks for the herd",
    "drives the herd",
    "holds the gate",
    "takes its place",
    "waits for the others",
    "strikes",
    "holds its shield up",
    "gets out of the way",
    "helps another",
    "goes after it",
    "breaks off",
    "packs for the way",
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
        if let Some(k) = usize::try_from(job).ok().filter(|&k| k < self.jobs.len()) {
            (self.agents.errand[i], self.agents.errand_from[i]) = (self.jobs.good[k], self.jobs.from[k]);
        }
    }

    /// From now on i is at this. `at` is the tile that it is about, and `who` the row of a person or, for a
    /// hunt, of an animal.
    pub fn begin_goal(&mut self, i: usize, goal: u8, at: usize, who: Option<usize>) {
        self.job_ends(i, false);
        self.leaves_herd(i, goal);
        self.leave_place(i);
        if goal != CARRY {
            self.free_shoulder(i);
        }
        // What and about where is chosen by now. How it fits in there is worked out.
        let at = match goal {
            SETTLE => self.home_place(i, self.heart(at)),
            WALL => self.wall_place(i, at),
            TEND => self.field_place(at),
            LIGHT_FIRE => self.fire_place(self.heart(at)),
            _ => self.heart(at),
        };
        if matches!(goal, BURY | BURY_IN_BEAST | CARRY_OFF) {
            self.turn_to_body(i, at);
        } else {
            self.set_down(i);
        }
        self.agents.dung_at[i] = -1;
        let had = self.stands_at(i, goal, at);
        let uid = who.map_or(-1, |j| if about_animal(goal) { self.animals.uid[j] } else { self.agents.uid[j] });
        let tick = self.tick;
        let mine = match goal {
            SMITH => self.map.vein[at].max(self.map.vein[self.tile(i)]),
            MASON => self.map.quarry[self.tile(i)],
            _ => -1,
        };
        let a = &mut self.agents;
        (a.mine[i], a.makes[i]) = (mine, 0);
        if self.drives && a.goal_at[i] >= 0 && matches!(a.goal[i], MAKE_PEN | BRING_ANIMAL | BREAK_IN) && matches!(goal, WATER | MEAL | FEED | NAP | GATHER | TOOL | COLLECT | IDLE) {
            (a.unfinished[i], a.left_it[i]) = (a.goal[i], tick);
        }
        (a.goal[i], a.goal_at[i], a.goal_who[i]) = (goal, at as i32, uid);
        a.goal_row[i] = who.map_or(-1, |j| j as i32);
        (a.goal_since[i], a.goal_asked[i], a.got_on[i]) = (tick, tick, tick);
        (a.goal_had[i], a.goal_to[i], a.goal_step[i], a.goal_did[i]) = (had, -1, SETS_OUT, 0);
        (a.ordered[i], a.seeks[i], a.bumps[i], a.detour[i], a.job[i]) = (false, 0, 0, -1, -1);
        a.rungs_at[i] = -1;
        a.came[i] = false;
        (a.plan[i], a.attack[i]) = (-1, crate::attack::NO_ATTACK);
        a.helps[i] = -1;
        (a.errand[i], a.errand_from[i]) = (Good::Wood as u8, -1);
        (a.vessel[i], a.ashore[i]) = (-1, -1);
        if needs_boat(goal) {
            let own = |w: &World, b: usize| w.boat_right(i, b) != crate::world::owners::Right::Theirs;
            if let Some(b) = self.boat_for(i).filter(|&b| goal != BUILD_BOAT || own(self, b)) {
                self.agents.vessel[i] = self.boats.number[b];
                if goal == BUILD_BOAT {
                    self.agents.goal_had[i] = self.boat_stands(b);
                }
            }
        }
        (self.agents.pail_to[i], self.agents.fills_at[i]) = (AS_IT_IS, -1);
        if goal != ANSWER_FIRE {
            self.return_borrowed(i);
        }
        let a = &mut self.agents;
        (a.seam[i], a.sent[i], a.serves[i]) = (-1, false, false);
        if who.is_some() {
            if about_animal(goal) {
                a.stalks[i] = uid;
            } else {
                a.meets[i] = uid;
            }
        }
    }

    /// i does what j is at, for j and at the same place, or stays with it where that is no more.
    pub fn join_in(&mut self, i: usize, j: usize) {
        if !self.may_join(i, j) {
            let hands = self.may_hand(i, j);
            self.begin_goal(i, VISIT, self.tile(j), Some(j));
            if hands {
                self.agents.helps[i] = self.agents.uid[j];
            }
            return;
        }
        let a = &self.agents;
        let (goal, at, uid) = (a.goal[j], a.goal_at[j] as usize, a.uid[j]);
        let who = if goal == CHASE { usize::try_from(a.goal_row[j]).ok() } else { self.goal_person(j) };
        self.begin_goal(i, goal, at, who);
        self.agents.helps[i] = uid;
        self.agents.seam[i] = self.agents.seam[j]; // in a mine, for the same ore
        self.agents.vessel[i] = self.vessel(j).map_or(-1, |b| self.boats.number[b]);
    }

    /// Is j at something that i could lend a hand with?
    pub fn may_join(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        let same = a.goal[i] == a.goal[j] && a.goal_at[i] == a.goal_at[j];
        let prey = a.goal[j] != CHASE || usize::try_from(a.goal_row[j]).is_ok_and(|k| k < self.animals.len() && self.animals.food[k] > 0.0);
        // A pen is made by the family whose it is.
        let theirs = a.goal[j] != MAKE_PEN || a.house[i] == a.house[j] && a.house[i] >= 0;
        // Two can dig at a seam. What lies at the entrance one fetches alone.
        let digs = a.goal[j] != MINE || a.seam[j] >= -1 && self.could_dig(i);
        a.goal_at[j] >= 0 && a.asleep[j] <= 0 && !same && prey && theirs && digs && SHARED.contains(&a.goal[j]) && self.has_room_beside(i, j)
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
            CHASE | BRING_ANIMAL => {
                let wanted = |k: usize| if goal == BRING_ANIMAL { self.may_be_herded(i, k) } else { self.is_livestock(k) };
                let game = (0..self.animals.len()).filter(|&k| self.animals.food[k] > 0.0 && wanted(k));
                let game = game.map(|k| (self.gap2(i, k), k)).filter(|k| k.0 < if goal == BRING_ANIMAL { 400.0 } else { 100.0 });
                game.min_by(|p, q| p.0.total_cmp(&q.0)).map(|(_, k)| (self.animal_tile(k), Some(k)))
            }
            MAKE_PEN | KEEP_ANIMALS | BREAK_IN => at(self.farm_home(i)),
            FIREWOOD | MASON | COOPER | PUT_BY | SLAUGHTER | DRIVE => at(a.home[i]),
            SETTLE => at(a.home[i]).or(Some((t, None))),
            RAISE | BURN_COAL | SOUND_ALARM | MAKE_DRUM => self.core_place(i, goal).map(|t| (t, None)),
            TOOL => at(self.map.stones[t]),
            SMITH => {
                let forge = self.core_place(i, SMITH).filter(|&at| self.could_smith(i, at, true));
                forge.map(|t| (t, None)).or_else(|| at(self.map.vein[t]))
            }
            BOW_MAKING => at(self.map.wood[t]),
            SPEAR_MAKING => nearest(&|n| self.map.trees_at(n)),
            LIGHT_FIRE => at(self.map.wood[t]),
            MARK_LAND => nearest(&|n| self.may_post(i, n)),
            FISHING if self.ice_first(i).is_some() => self.ice_first(i).map(|t| (t, None)),
            FISHING => self.boat_for(i).filter(|&b| self.could_fish_from(i, b)).map(|b| (self.beside_boat(i, b), None)),
            BUILD_BOAT..=SAIL if !self.boating => None,
            BUILD_BOAT | UNLOAD_BOAT if self.boat_for(i).is_some() => {
                Some((self.boat_tile(self.boat_for(i)?), None))
            }
            BUILD_BOAT => nearest(&|n| self.landing_on(n).is_some() && self.tiles.home[n] < 0),
            LOAD_BOAT => {
                self.food_near(i, SIGHT as f64).map(|n| (n, None)).or(at(self.map.wood[t]))
            }
            SAIL => {
                // Some way off, where the wind blows.
                let b = self.boat_for(i)?;
                let from = self.boat_tile(b);
                let all =
                    self.shores.landings.get(usize::try_from(self.shores.basin[from]).ok()?)?;
                let fits = all.iter().filter(|l| (200..1600).contains(&far(l.land as usize)));
                let ticks = |l: &&crate::world::shores::Landing| {
                    self.voyage_cost(b, from, l.water as usize)
                        .map_or(i32::MAX, |c| (c.1 / c.0 * 1000.0) as i32)
                };
                fits.min_by_key(ticks).map(|l| (l.land as usize, None))
            }
            ANSWER_FIRE => nearest(&|n| self.tiles.blaze[n] > 0.0),
            BRING_WATER if self.has_buckets => at(a.home[i]).or(Some((t, None))),
            MINE | SHORE_UP | LAY_TRACK => {
                let class = crate::world::below::ways::head_class(a.iron[i]);
                let has = |d: &&crate::world::below::ways::Door| match goal {
                    MINE => d.finds[class].iter().any(|f| f.cell >= 0),
                    SHORE_UP => d.bare > 0,
                    _ => d.trail > 0,
                };
                // One that can be walked to, before any beyond the water.
                let no_way = |t: usize| self.way(i, self.ground(i), t).is_none() && self.tile(i) != t;
                let doors = self.below.doors.iter().filter(has);
                let door = doors.min_by_key(|d| (no_way(d.tile as usize), far(d.tile as usize), d.cell));
                door.map(|d| (d.tile as usize, None))
            }
            BURY | BURY_IN_BEAST | CARRY_OFF => {
                if a.bears[i] >= 0 {
                    return Some((t, None));
                }
                let fits = |b: &usize| self.bodies.what[*b] == A_PERSON && self.bodies.by[*b] < 0 && (goal != BURY_IN_BEAST || self.beast_for(*b).is_some());
                self.unburied().filter(fits).map(|b| self.lies_at(b)).min_by_key(|&n| far(n)).map(|n| (n, None))
            }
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
        let j = usize::try_from(a.goal_row[i]).ok().filter(|_| !about_animal(a.goal[i]))?;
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
            SETTLE | MASON | ANSWER_FIRE => home.map_or(0.0, |h| self.homes.strength[h]),
            RAISE => home.map_or(0.0, |h| if self.homes.what[h] > 0 { self.share_up(h) } else { 0.0 }),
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
            RAISE => home.map_or(0.0, |h| self.share_up(h)),
            BURN_COAL => home.map_or(0.0, |h| self.kept_in(h, Good::Wood) / self.facts[PIT_TAKES]),
            MAKE_DRUM => home.map_or(0.0, |h| self.homes.drum[h].abs()),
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
