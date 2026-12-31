//! One world: its state, and one tick of it.
//!
//! Only `+ - * /`, square roots and comparisons touch the state, and all chance comes from the
//! world's own integer generator. So a seed gives the same history, to the last bit, on every
//! machine.

use crate::agent::crowd::Crowd;
use crate::agent::hands::Source;
use crate::agent::known::Known;
use crate::agent::views::{Marks, Thing, Views, NOTHING};
use crate::agent::Agents;
use crate::columns::{find, AsColumn, Column};
use crate::rng::Rng;
use crate::settings::*;
use crate::world::climate::climate_of;
use crate::world::paths::Paths;
use crate::world::holds::Holds;
use crate::world::ladders::Ladder;
use crate::world::passage::Step;
use crate::world::limits::usual_limits;
use crate::world::posts::{Post, NO_POST};
use crate::world::signs::Signs;
use crate::world::squares::usual_size;
use crate::world::terrain::{Grid, Land};
use crate::world::{Animals, Arms, Event, Homes, Jobs, Plants, Sites, Tiles, Villages, Works};

/// A copy goes on just as the world itself would.
#[derive(Clone)]
pub struct World {
    pub set: Settings,
    pub map: Land,
    pub tiles: Tiles,
    pub plants: Plants,
    pub animals: Animals,
    pub homes: Homes,
    pub arms: Arms,
    pub works: Works,
    pub sites: Sites,
    /// Squares across and deep that each building takes, by its number in SIZES, and whether the grid is in
    /// force: without it people build as they did before there was one.
    pub sizes: [[u8; 2]; BUILDINGS],
    pub on_grid: bool,
    /// What grows belongs to those who hold the land.
    pub keeps_growth: bool,
    /// Do fields ripen all at once at the end of summer? Else what is tended can be eaten all year. Off unless HARVEST=1:
    /// people don't learn yet to work for a harvest (31 Dec 2026).
    pub harvests: bool,
    /// Food in the home of others is theirs: to take it is a raid, and no meal that one happens on.
    pub larders: bool,
    /// Whoever watches has told everybody to work in the fields.
    pub told_to_farm: bool,
    /// How many people at once can be in or at each thing, in the order of LIMITS, and whether there is any limit but
    /// the room in homes.
    pub limits: [u8; USES],
    pub has_limits: bool,
    pub villages: Villages,
    pub jobs: Jobs,
    /// Who has worked how long at each job since its last piece was done, and for what wage.
    pub job_work: Vec<crate::world::jobs::Stint>,
    /// How many tiles the closed ground has that each tile belongs to, or 0. Empty without walls.
    pub yards: Vec<u16>,
    pub agents: Agents,
    /// What happened between people in the last tick.
    pub events: Vec<Event>,
    pub tick: i32,
    pub next_uid: i32,
    pub next_house: i32,
    pub next_village: i32,
    pub next_job: i32,
    /// What the planners of villages offer of the usual pay; at 0 they offer nothing of their own accord.
    pub pays: f64,
    /// Ticks left of a storm, and of a drought.
    pub weather: [i32; 2],
    /// How much warmer it is than its long mean, C, and how much wetter, as a share.
    pub climate: [f64; 2],
    /// The mean that this drifts around, which differs from island to island.
    pub lies: [f64; 2],
    /// How hard this winter is: 1, or HARD now and then.
    pub winter: f64,
    /// How far summer and winter lie apart, 1 as far as on most islands.
    pub swing: f64,
    /// How many times as often as usual the slow things are looked after: 1, or more in a test.
    pub often: i32,
    /// What each pool of fresh water holds, 1 for each of its tiles when full.
    pub waters: Vec<f64>,
    /// How wet it has been of late, which is what springs go by.
    pub springs: f64,
    /// The ground has changed beside water, and how many times rivers have found their way anew.
    pub(crate) stirred: bool,
    pub turns: u32,
    /// How many plants there are of each look.
    pub looks: [i32; LOOKS],
    pub rng: Rng,

    // Helpers that hold no facts of their own.
    pub fires: Vec<u32>,
    /// The tiles where something burns that nobody tends.
    pub blazes: Vec<u32>,
    /// The tiles where loads of wood, stone or ore lie.
    pub heaps: Vec<u32>,
    /// How many people are at something on each tile, and the tiles where anybody is.
    pub aimed: Vec<u16>,
    aimed_at: Vec<u32>,
    /// Which places are taken at the thing on each tile, a bit for each, and after all tiles those around its fire; and
    /// where any are.
    pub spots: Vec<u16>,
    pub(crate) spots_at: Vec<u32>,
    /// The posted jobs that ended, until whoever posts them has read it.
    pub job_ends: Vec<crate::goals::JobEnd>,
    pub(crate) free_plants: Vec<u32>,
    pub(crate) arms_free: Vec<u32>,
    /// What there is to see on each tile, kept up to date by `mark`.
    pub(crate) things: Vec<Thing>,
    pub(crate) marks: Marks,
    pub(crate) views: Views,
    /// The rows of hunters, while the animals move.
    pub(crate) hunters: Vec<u32>,
    pub crowd: Crowd,
    /// Who heard whom in this tick, and how loud. Kept only so that it need not be made anew.
    pub(crate) heard_now: Vec<(u32, u32, f64)>,
    /// Where the animals are.
    pub game_near: Crowd,
    pub paths: Paths,
    pub known: Known,
    pub signs: Signs,
    pub holds: Holds,
    /// The post in each block of land.
    pub posts: Vec<Post>,
    /// Ladders that lean somewhere, see world/ladders.rs.
    pub ladders: Vec<Ladder>,
    /// People level the ground for what they build. For trials LEVEL=0 is a world where they don't.
    pub levels: bool,
}

impl World {
    pub fn new(set: Settings, seed: u64) -> Self {
        // For trials: GRID=0 is a world without the grid, BEFORE=1 one where everything takes a single square.
        let told = |name: &str, what: &str| std::env::var(name).is_ok_and(|v| v == what);
        let mut rng = Rng::from_seed(seed);
        let grid = Grid { w: set.w, h: set.h };
        let map = Land::generate(grid, !told("STEEP", "0"), &mut rng);
        let lies = if set.has(CLIMATE) { climate_of(seed) } else { [0.0; 2] };
        let mut world = World {
            tiles: Tiles::new(set.w * set.h),
            plants: Plants::new(0),
            animals: Animals::new(0),
            homes: Homes::new(0),
            arms: Arms::new(0),
            works: Works::new(0),
            sites: Sites::new(0),
            sizes: std::array::from_fn(|k| usual_size(k, told("BEFORE", "1"))),
            on_grid: !told("GRID", "0"),
            keeps_growth: !told("GROWTH", "0"),
            harvests: told("HARVEST", "1"),
            larders: !told("LARDERS", "0"),
            told_to_farm: false,
            limits: usual_limits(),
            has_limits: !told("PLACES", "0"),
            villages: Villages::new(0),
            jobs: Jobs::new(0),
            job_work: vec![],
            yards: vec![],
            agents: Agents::new(0),
            events: vec![],
            tick: MORNING,
            next_uid: 0,
            next_house: 0,
            next_village: 0,
            next_job: 0,
            pays: 1.0,
            weather: [0, 0],
            climate: lies,
            lies,
            winter: 1.0,
            swing: 1.0,
            often: 1,
            waters: vec![],
            springs: 1.0,
            stirred: false,
            turns: 0,
            looks: [0; LOOKS],
            fires: vec![],
            blazes: vec![],
            heaps: vec![],
            aimed: vec![0; set.w * set.h],
            aimed_at: vec![],
            spots: vec![0; 2 * set.w * set.h],
            spots_at: vec![],
            job_ends: vec![],
            free_plants: vec![],
            arms_free: vec![],
            things: vec![Thing::default(); set.w * set.h],
            marks: Marks::new(set.w, set.h),
            views: Views::new(grid, &map.level),
            hunters: vec![],
            crowd: Crowd::new(set.w, set.h),
            heard_now: vec![],
            game_near: Crowd::new(set.w, set.h),
            paths: Paths::new(&map),
            known: Known::default(),
            signs: Signs::new(set.w, set.h),
            ladders: vec![],
            levels: !told("LEVEL", "0"),
            posts: vec![NO_POST; set.w.div_ceil(BLOCK) * set.h.div_ceil(BLOCK)],
            holds: Holds::new(set.w, set.h),
            set,
            map,
            rng,
        };
        world.begin_trees();
        world.cover_ground();
        world.begin_water();
        world.begin_soil();
        world.begin_plants();
        world.begin_animals();
        world.land_families(set.founders);
        world.introduce_from(0);
        world.look_around();
        world
    }

    /// One list of the world by name, such as `agents.energy` or `map.level`.
    pub fn column(&self, name: &str) -> Option<Column<'_>> {
        let Some((table, name)) = name.split_once('.') else {
            return Some(match name {
                "tick" => std::slice::from_ref(&self.tick).column(),
                "next_uid" => std::slice::from_ref(&self.next_uid).column(),
                "weather" => self.weather[..].column(),
                "climate" => self.climate[..].column(),
                "turns" => std::slice::from_ref(&self.turns).column(),
                "waters" => self.waters[..].column(),
                "looks" => self.looks[..].column(),
                "fires" => self.fires[..].column(),
                "blazes" => self.blazes[..].column(),
                "heaps" => self.heaps[..].column(),
                _ => return None,
            });
        };
        match table {
            "agents" => self.agents.column(name),
            "animals" => self.animals.column(name),
            "homes" => self.homes.column(name),
            "arms" => self.arms.column(name),
            "works" => self.works.column(name),
            "sites" => self.sites.column(name),
            "villages" => self.villages.column(name),
            "jobs" => self.jobs.column(name),
            "plants" => self.plants.column(name),
            "tiles" => self.tiles.column(name),
            "map" => {
                find!(name; self.map => mines level dug rungs props kind flowx flowy land isle rain warmth horizon pool)
            }
            _ => None,
        }
    }

    /// The tile that i is on, as far as what it can do there goes: in a building of several squares that is its
    /// heart, wherever i stands in it.
    #[inline(always)]
    pub fn tile(&self, i: usize) -> usize {
        self.heart(self.ground(i))
    }

    /// The square under the feet of i.
    #[inline(always)]
    pub fn ground(&self, i: usize) -> usize {
        self.agents.y[i] as usize * self.set.w + self.agents.x[i] as usize
    }

    /// Where the things of a building lie that stands on tile t, or t itself.
    #[inline(always)]
    pub fn heart(&self, t: usize) -> usize {
        usize::try_from(self.tiles.heart[t]).unwrap_or(t)
    }

    pub fn alive(&self) -> usize {
        self.agents.energy.iter().filter(|&&e| e > 0.0).count()
    }

    /// How much water a tile shows: from a half, for ice or the last of a pool, to 1.
    fn water_shown(&self, t: usize) -> f32 {
        if !self.tiles.wet[t] {
            return if self.tiles.ice[t] { 0.5 } else { 0.0 };
        }
        let k = self.map.pool[t] as usize;
        (0.5 + 0.5 * self.waters[k] / self.map.pools[k].tiles.len() as f64) as f32
    }

    /// Notes what there is to see on tile t. Call it after every change to one.
    #[inline]
    pub fn mark(&mut self, t: usize) {
        let plant = self.tiles.plant_at[t];
        let leaves = if plant >= 0 { self.food_on(plant as usize) } else { 0.0 };
        let pile = self.tiles.pile_look[t];
        let thing = Thing {
            leaves: leaves as f32,
            heap: if pile >= 0 { self.tiles.pile[t] as f32 } else { 0.0 },
            plant: if plant >= 0 { self.plants.look[plant as usize] } else { NOTHING },
            pile: if pile >= 0 { pile as u8 } else { NOTHING },
            water: self.water_shown(t),
            fire: self.tiles.fire[t] > 0 || self.tiles.blaze[t] > 0.0,
            home: (self.roof(t) / HOUSE) as f32,
        };
        self.marks.set(t % self.set.w, t / self.set.w, thing.any());
        self.things[t] = thing;
    }

    fn sort_crowd(&mut self) {
        self.crowd.sort(&self.agents.x, &self.agents.y, &self.agents.energy);
    }

    /// Everything about one another that minds are told: who is near, who could be a partner.
    pub fn look_around(&mut self) {
        self.sort_crowd();
        self.game_near.sort(&self.animals.x, &self.animals.y, &self.animals.food);
        self.feel_company();
        self.court();
        self.count_aims();
        self.count_places();
    }

    /// Notes how many are at something on each tile.
    fn count_aims(&mut self) {
        self.aimed_at.drain(..).for_each(|t| self.aimed[t as usize] = 0);
        for i in 0..self.agents.len() {
            let Ok(t) = usize::try_from(self.agents.goal_at[i]) else { continue };
            if self.agents.energy[i] > 0.0 && self.agents.asleep[i] <= 0 {
                self.aimed[t] += 1;
                self.aimed_at.push(t as u32);
            }
        }
    }

    /// Notes again who and what is where, after somebody moved things by hand.
    pub fn look_again(&mut self) {
        self.views = Views::new(self.map.grid, &self.map.level);
        self.paths = Paths::new(&self.map);
        self.look_around();
    }

    /// Slow things are not looked after in every tick but once in `ticks`, for so many at once.
    /// Rates are always given for one tick, so how often this is makes hardly any difference.
    #[inline(always)]
    pub(crate) fn every(&self, ticks: i32) -> i32 {
        ticks / self.often
    }

    /// One tick, in which forager i does actions[i].
    pub fn step(&mut self, actions: &[u8]) {
        self.forget_tick();
        let lit = self.light();
        let n = self.agents.len();
        let start = self.tick as usize % n.max(1);
        for i in (start..n).chain(0..start) {
            if self.agents.energy[i] > 0.0 && self.agents.born[i] == 0 {
                self.act(i, actions[i], lit);
            }
        }
        self.sort_crowd();
        self.make_way();
        self.listen();
        self.get_acquainted();
        self.leave_signs();
        self.settle_land();
        self.settle_estates();
        self.found_villages();
        self.count_villages();
        self.run_jobs();
        self.begin_rations();
        self.move_animals();
        self.spread_illness();
        self.conceive();
        self.deliver();
        self.change_weather();
        self.renew_soil();
        self.burn_down();
        self.burn_on();
        self.rot_piles();
        self.rot_pits();
        self.age_homes();
        self.wear_arms();
        self.age_works();
        self.rot_heaps();
        self.age_ladders();
        self.forget_trades();
        self.tend_plants();
        self.tick += 1;
        self.look_around();
    }

    fn forget_tick(&mut self) {
        self.events.clear();
        let a = &mut self.agents;
        for column in [&mut a.moved, &mut a.bitter, &mut a.sweet, &mut a.fell] {
            column.fill(0.0);
        }
        for column in [&mut a.born, &mut a.conceived] {
            column.fill(0);
        }
        for column in [&mut a.helped, &mut a.harmed, &mut a.robbed_by] {
            column.fill(-1);
        }
        a.died.fill(LIVING);
        a.ate.fill(-1);
        a.worked.fill(false);
        a.blocked.fill(false);
        a.drawn.fill(false);
        a.pierced.fill(false);
        a.felt.copy_from_slice(&a.hurt);
    }

    fn act(&mut self, i: usize, a: u8, lit: f64) {
        let (t, stands) = (self.tile(i), self.ground(i));
        // A sleeper does nothing, not even in the tick in which it surfaces.
        let a = if self.agents.asleep[i] > 0 { REST } else { a };
        // A climb counts only while one keeps at it.
        if a != self.agents.last_action[i] {
            self.agents.climbed[i] = 0.0;
        }
        self.agents.last_action[i] = if self.agents.asleep[i] > 0 { SLEEP } else { a };
        let why = self.live(i, t, lit);
        if why != LIVING {
            self.die(i, why);
            return;
        }
        self.agents.wants[i] = (self.agents.wants[i] - 1).max(0);
        self.feel_ground(i, t);
        self.agents.held[i] = (self.agents.held[i] - HELD_ROT).max(0.0);
        self.use_held(i, 0.0);
        let mother = self.mother_near(i).filter(|_| self.agents.age[i] < CARRIED);
        self.agents.carried[i] = mother.is_some();
        let mut cost = 0.0;
        if let Some(m) = mother {
            (self.agents.x[i], self.agents.y[i]) = (self.agents.x[m], self.agents.y[m]);
        } else if (1..=8).contains(&a) {
            cost = self.walk(i, stands, a as usize);
        } else if !self.set.has(SLEEPING) {
            self.agents.tired[i] = (self.agents.tired[i] - RESTING).max(0.0);
        }
        if mother.is_none() {
            self.float(i, stands);
        }
        self.nock(i, a);
        cost += self.use_hands(i, a);
        if self.agents.died[i] != LIVING {
            return;
        }
        self.agents.energy[i] -= cost;
        if self.agents.hurt[i] >= 1.0 {
            self.die(i, if self.agents.fell[i] > 0.0 { FELL } else { FOUGHT });
        } else if self.agents.energy[i] <= 0.0 {
            self.die(i, STARVED);
        }
    }

    /// What mouth and hands do where i stands now. Returns the energy it took.
    fn use_hands(&mut self, i: usize, a: u8) -> f64 {
        let t = self.tile(i);
        if !self.may_work_here(i, a, t) {
            return 0.0;
        }
        if let TAKE | HIT | HUNT = a {
            self.put_down(i); // they take both hands
            if a != TAKE {
                self.agents.pail[i] = 0.0;
            }
        }
        match a {
            EAT => self.eat(i, t),
            EAT_HELD => self.eat_held(i),
            DRINK_UP => return self.drink(i, t),
            TAKE => return self.take_up(i, t),
            GIVE => self.give(i),
            HIT => return self.hit(i),
            BREAK => {
                self.agents.pail[i] = 0.0;
                return match self.strange_home(i) {
                    Some(_) => self.break_door(i),
                    None => self.piece_at_hand(i).map_or(0.0, |k| self.break_wall(i, k)),
                };
            }
            HUNT => return self.slay(i),
            POUR => return self.pour(i, t),
            MAKE if self.set.has(TOOLS) => return self.make(i, t),
            KINDLE if self.set.has(FIRE) => return self.kindle(i, t),
            BUILD if self.set.has(HOMES) => return self.build(i, t),
            FARM if self.set.has(FARMING) => return self.farm(i, t),
            WOO => self.woo(i),
            LAY_BY => self.store(i, t),
            SLEEP => self.agents.asleep[i] = SLEEP_CYCLE,
            HEW => return self.win(i, t),
            PUT_DOWN => self.put_down(i),
            LAY => return self.work_near(i),
            DIG => return self.dig(i, t),
            PROP => return self.prop_near(i),
            SET_TREE => return self.set_tree(i, t),
            _ => {}
        }
        0.0
    }

    /// What i could do right now. A body knows that it cannot walk through a cliff, drink without
    /// water or give with empty hands; whether any of it is wise is not said here.
    pub fn possible(&self, i: usize) -> [bool; N_ACTIONS] {
        std::array::from_fn(|act| self.can(i, act as u8))
    }

    /// The same for one act.
    pub fn can(&self, i: usize, act: u8) -> bool {
        let t = self.tile(i);
        let holds = self.agents.held_look[i];
        match act {
            1..=8 => {
                let ((x, y), a) = (self.map.grid.place(self.ground(i)), act as usize);
                let there = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
                there.is_some_and(|n| self.map.step(self.ground(i), n) != Step::Shut)
            }
            EAT => {
                let here = self.within_reach(i, t).filter(|(from, _)| *from != Source::Hands);
                self.agents.gut[i] < GUT * self.agents.mass[i] && here.is_some()
            }
            EAT_HELD => self.agents.gut[i] < GUT * self.agents.mass[i] && holds >= 0,
            DRINK_UP => {
                let thirsty = self.agents.water[i] < 0.95 * WATER_FULL;
                thirsty && (self.agents.pail[i] > 0.0 || self.drinks_from(i, t).is_some())
                    || self.milch(i).is_some()
            }
            TAKE => self.takes_food(i, self.within_reach(i, t)) || self.takes_else(i, t),
            GIVE => holds >= 0 && self.takes_from(i).is_some(),
            LAY_BY => {
                holds >= 0 && self.may_store(i, t)
                    || self.may_stack(i, t)
                    || self.may_lay_arms(i, t)
            }
            HIT => self.set.has(FIGHTING) && self.enemy(i).is_some(),
            BREAK => {
                let there = self.strange_home(i).is_some() || self.piece_at_hand(i).is_some();
                self.set.has(RAIDS) && there
            }
            SLEEP => self.can_sleep(i, t),
            HUNT => self.game(i).is_some(),
            POUR => self.can_pour(i),
            MAKE => self.set.has(TOOLS) && self.craft(i, t).is_some(),
            KINDLE => self.set.has(FIRE) && self.hearth(i, t).is_some(),
            BUILD => self.can_build(i, t),
            WOO => self.could_conceive(i),
            FARM => {
                let seeds = holds >= 0 && holds != MEAT as i8 && self.agents.held[i] >= SEEDLING;
                let sows = seeds && self.vacant(t) && self.carries_plant(t);
                let garden = self.tiles.plant_at[t] >= 0 || sows;
                self.set.has(FARMING) && (garden || self.joins_field(t) || self.raises_trees(i, t))
            }
            HEW => self.can_win(i, t),
            PUT_DOWN => self.agents.load[i] > 0.0,
            DIG => self.can_dig(i, t),
            _ => true,
        }
    }

    pub fn die(&mut self, i: usize, why: u8) {
        self.drop_held(i);
        self.lay_down(i);
        self.leave_arms(i);
        self.bequeath(i);
        self.leave_wages(i);
        self.feed_soil(self.tile(i), 0.3);
        self.agents.energy[i] = 0.0;
        self.agents.died[i] = why;
    }
}
