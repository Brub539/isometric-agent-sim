//! One world: its state, and one tick of it.
//!
//! Only `+ - * /`, square roots and comparisons touch the state, and all chance comes from the
//! world's own integer generator. So a seed gives the same history, to the last bit, on every
//! machine.

use crate::agent::crowd::Crowd;
use crate::agent::known::Known;
use crate::agent::views::{Marks, Thing, Views, NOTHING};
use crate::agent::Agents;
use crate::columns::{find, AsColumn, Column};
use crate::rng::Rng;
use crate::settings::*;
use crate::world::paths::Paths;
use crate::world::signs::Signs;
use crate::world::terrain::{Grid, Land};
use crate::world::{Animals, Arms, Event, Homes, Plants, Tiles, Works};

pub struct World {
    pub set: Settings,
    pub map: Land,
    pub tiles: Tiles,
    pub plants: Plants,
    pub animals: Animals,
    pub homes: Homes,
    pub arms: Arms,
    pub works: Works,
    /// How many tiles the closed ground has that each tile belongs to, or 0. Empty without walls.
    pub yards: Vec<u16>,
    pub agents: Agents,
    /// What happened between people in the last tick.
    pub events: Vec<Event>,
    pub tick: i32,
    pub next_uid: i32,
    /// Ticks left of a storm, and of a drought.
    pub weather: [i32; 2],
    /// How much warmer it is than its long mean, C, and how much wetter, as a share.
    pub climate: [f64; 2],
    /// How hard this winter is: 1, or HARD now and then.
    pub winter: f64,
    /// How far summer and winter lie apart, 1 as far as on most islands.
    pub swing: f64,
    /// What each pool of fresh water holds, 1 for each of its tiles when full.
    pub waters: Vec<f64>,
    /// How many plants there are of each look.
    pub looks: [i32; LOOKS],
    pub rng: Rng,

    // Helpers that hold no facts of their own.
    pub fires: Vec<u32>,
    /// The tiles where something burns that nobody tends.
    pub blazes: Vec<u32>,
    pub(crate) free_plants: Vec<u32>,
    pub(crate) arms_free: Vec<u32>,
    /// What there is to see on each tile, kept up to date by `mark`.
    pub(crate) things: Vec<Thing>,
    pub(crate) marks: Marks,
    pub(crate) views: Views,
    pub crowd: Crowd,
    /// Where the animals are.
    pub game_near: Crowd,
    pub paths: Paths,
    pub known: Known,
    pub signs: Signs,
}

impl World {
    pub fn new(set: Settings, seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed);
        let grid = Grid { w: set.w, h: set.h };
        let map = Land::generate(grid, &mut rng);
        let mut world = World {
            tiles: Tiles::new(set.w * set.h),
            plants: Plants::new(0),
            animals: Animals::new(0),
            homes: Homes::new(0),
            arms: Arms::new(0),
            works: Works::new(0),
            yards: vec![],
            agents: Agents::new(0),
            events: vec![],
            tick: MORNING,
            next_uid: 0,
            weather: [0, 0],
            climate: [0.0; 2],
            winter: 1.0,
            swing: 1.0,
            waters: vec![],
            looks: [0; LOOKS],
            fires: vec![],
            blazes: vec![],
            free_plants: vec![],
            arms_free: vec![],
            things: vec![Thing::default(); set.w * set.h],
            marks: Marks::new(set.w, set.h),
            views: Views::new(grid, &map.level),
            crowd: Crowd::new(set.w, set.h),
            game_near: Crowd::new(set.w, set.h),
            paths: Paths::new(&map),
            known: Known::default(),
            signs: Signs::new(set.w, set.h),
            set,
            map,
            rng,
        };
        world.begin_water();
        world.begin_soil();
        world.begin_plants();
        world.begin_animals();
        world.land_families(set.founders);
        world.introduce_bands();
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
                "waters" => self.waters[..].column(),
                "looks" => self.looks[..].column(),
                "fires" => self.fires[..].column(),
                "blazes" => self.blazes[..].column(),
                _ => return None,
            });
        };
        match table {
            "agents" => self.agents.column(name),
            "animals" => self.animals.column(name),
            "homes" => self.homes.column(name),
            "arms" => self.arms.column(name),
            "works" => self.works.column(name),
            "plants" => self.plants.column(name),
            "tiles" => self.tiles.column(name),
            "map" => {
                find!(name; self.map => level kind flowx flowy land isle rain warmth horizon pool)
            }
            _ => None,
        }
    }

    #[inline(always)]
    pub fn tile(&self, i: usize) -> usize {
        self.agents.y[i] as usize * self.set.w + self.agents.x[i] as usize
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
        let leaves = if plant >= 0 { self.leaves(plant as usize) } else { 0.0 };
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
    fn look_around(&mut self) {
        self.sort_crowd();
        self.game_near.sort(&self.animals.x, &self.animals.y, &self.animals.food);
        self.feel_company();
        self.court();
    }

    /// Notes again who and what is where, after somebody moved things by hand.
    pub fn look_again(&mut self) {
        self.views = Views::new(self.map.grid, &self.map.level);
        self.paths = Paths::new(&self.map);
        self.look_around();
    }

    /// The same, where only people were moved.
    pub fn look_again_quick(&mut self) {
        self.look_around();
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
        self.get_acquainted();
        self.leave_signs();
        self.move_animals();
        self.spread_illness();
        self.conceive();
        self.deliver();
        self.change_weather();
        self.renew_soil();
        self.burn_down();
        self.burn_on();
        self.rot_piles();
        self.age_homes();
        self.wear_arms();
        self.age_works();
        self.tend_plants();
        self.tick += 1;
        self.look_around();
    }

    fn forget_tick(&mut self) {
        self.events.clear();
        let a = &mut self.agents;
        for column in [&mut a.moved, &mut a.bitter, &mut a.sweet, &mut a.windfall] {
            column.fill(0.0);
        }
        for column in [&mut a.born, &mut a.conceived] {
            column.fill(0);
        }
        for column in [&mut a.helped, &mut a.harmed] {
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
        let t = self.tile(i);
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
        self.agents.held[i] = (self.agents.held[i] - HELD_ROT).max(0.0);
        self.use_held(i, 0.0);
        let mother = self.mother_near(i).filter(|_| self.agents.age[i] < CARRIED);
        self.agents.carried[i] = mother.is_some();
        let mut cost = 0.0;
        if let Some(m) = mother {
            (self.agents.x[i], self.agents.y[i]) = (self.agents.x[m], self.agents.y[m]);
        } else if (1..=8).contains(&a) {
            cost = self.walk(i, t, a as usize);
        } else if !self.set.has(SLEEPING) {
            self.agents.tired[i] = (self.agents.tired[i] - RESTING).max(0.0);
        }
        if mother.is_none() {
            self.float(i, t);
        }
        self.nock(i, a);
        cost += self.use_hands(i, a);
        if self.agents.died[i] != LIVING {
            return;
        }
        self.agents.energy[i] -= cost;
        if self.agents.hurt[i] >= 1.0 {
            self.die(i, FOUGHT);
        } else if self.agents.energy[i] <= 0.0 {
            self.die(i, STARVED);
        }
    }

    /// What mouth and hands do where i stands now. Returns the energy it took.
    fn use_hands(&mut self, i: usize, a: u8) -> f64 {
        let t = self.tile(i);
        if let TAKE | HIT | HUNT | BREAK = a {
            self.agents.load[i] = 0.0; // they take both hands
            if a != TAKE {
                self.agents.pail[i] = 0.0;
            }
        }
        match a {
            EAT => self.eat(i, t),
            DRINK_UP => self.drink(i, t),
            TAKE => self.take(i, t),
            GIVE => self.give(i),
            HIT => return self.hit(i),
            BREAK => return self.break_door(i),
            HUNT => return self.slay(i),
            DRAW_MILK => return self.milk(i),
            GATHER => return self.gather_dung(i, t),
            HOLLOW => return self.hollow(i, t),
            DIP => return self.dip(i, t),
            POUR => return self.pour(i, t),
            MAKE if self.set.has(TOOLS) => return self.make_tool(i, t),
            KINDLE if self.set.has(FIRE) => return self.kindle(i, t),
            BUILD if self.set.has(HOMES) => return self.build(i, t),
            FARM if self.set.has(FARMING) => return self.farm(i, t),
            WOO => self.woo(i),
            LAY_BY => self.store(i, t),
            SLEEP => self.agents.asleep[i] = SLEEP_CYCLE,
            SPEAR | BOW | SHIELD => return self.arm(i, t, a),
            SHOOT => return self.shoot(i),
            LAY_DOWN => self.lay_down(i),
            MARK => return self.put_up_mark(i, t),
            OPEN => self.open_door(i),
            HEW | QUARRY => return self.win(i, t, a == QUARRY),
            LAY | HANG | RAZE => return self.work_near(i, a),
            _ => {}
        }
        0.0
    }

    /// What i could do right now. A body knows that it cannot walk through a cliff, drink without
    /// water or give with empty hands; whether any of it is wise is not said here.
    pub fn possible(&self, i: usize) -> [bool; N_ACTIONS] {
        let t = self.tile(i);
        let (x, y) = self.map.grid.place(t);
        let food = self.within_reach(i, t);
        let holds = self.agents.held_look[i];
        let mass = self.agents.mass[i];
        let mut can = [true; N_ACTIONS];
        for a in 1..9 {
            can[a] = self.map.passable(x, y, x + STEP_X[a], y + STEP_Y[a]);
        }
        can[EAT as usize] = food.is_some() && self.agents.gut[i] < GUT * mass;
        can[DRINK_UP as usize] = self.agents.water[i] < 0.95 * WATER_FULL
            && (self.agents.pail[i] > 0.0 || self.drinks_from(i, t).is_some());
        can[TAKE as usize] = food.is_some_and(|(from, food)| {
            let fits = holds < 0 || holds == food.look as i8;
            from != crate::agent::hands::Source::Hands
                && fits
                && self.agents.held[i] < self.arms_full(i)
        });
        let someone = self.foe(i).is_some();
        can[GIVE as usize] = holds >= 0 && self.takes_from(i).is_some();
        can[LAY_BY as usize] = holds >= 0 && self.may_store(i, t) || self.may_stack(i, t);
        can[HIT as usize] = self.set.has(FIGHTING) && someone;
        can[BREAK as usize] = self.set.has(RAIDS) && self.strange_home(i).is_some();
        can[SLEEP as usize] = self.can_sleep(i, t);
        can[HUNT as usize] = self.game(i).is_some();
        can[DRAW_MILK as usize] = self.milch(i).is_some();
        can[GATHER as usize] = self.finds_dung(i, t);
        can[HOLLOW as usize] = self.can_hollow(i, t);
        can[DIP as usize] = self.can_dip(i, t);
        can[POUR as usize] = self.can_pour(i);
        can[GROVE as usize] = false;
        can[MAKE as usize] = self.set.has(TOOLS) && self.agents.tool[i] < 1.0 && self.stones_at(t);
        can[KINDLE as usize] = self.set.has(FIRE) && self.hearth(t).is_some();
        can[BUILD as usize] = self.can_build(i, t);
        can[WOO as usize] = self.could_conceive(i);
        let seeds = holds >= 0 && holds != MEAT as i8 && self.agents.held[i] >= SEEDLING;
        let garden = self.tiles.plant_at[t] >= 0 || (seeds && self.vacant(t));
        can[FARM as usize] = self.set.has(FARMING) && garden;
        for act in [SPEAR, BOW, SHIELD] {
            can[act as usize] = self.can_arm(i, t, act);
        }
        can[SHOOT as usize] = self.target(i).is_some();
        can[LAY_DOWN as usize] = self.is_armed(i);
        can[MARK as usize] = self.can_mark(i, t);
        can[OPEN as usize] = self.set.has(GROUPS) && self.at_the_door(i).is_some();
        can[HEW as usize] = self.can_win(i, t, false);
        can[QUARRY as usize] = self.can_win(i, t, true);
        can
    }

    pub fn die(&mut self, i: usize, why: u8) {
        self.drop_held(i);
        self.lay_down(i);
        self.bequeath(i);
        self.feed_soil(self.tile(i), 0.3);
        self.agents.energy[i] = 0.0;
        self.agents.died[i] = why;
    }
}
