//! One world: its state, and one tick of it.
//!
//! Only `+ - * /`, square roots and comparisons touch the state, and all chance comes from the world's own
//! integer generator. So a seed gives the same history, to the last bit, on every machine.

use crate::agent::crowd::Crowd;
use crate::agent::hands::Where;
use crate::agent::senses::{Grounds, Marks, Senses, Thing, Views, NOTHING};
use crate::agent::Agents;
use crate::columns::{find, AsColumn, Column};
use crate::controllers::Notes;
use crate::rng::Rng;
use crate::settings::*;
use crate::world::nature::Facts;
use crate::world::terrain::{generate, Land};
use crate::world::{Animals, Plants, Sown, Tiles};

pub struct World {
    pub set: Settings,
    pub map: Land,
    pub facts: Facts,
    pub tiles: Tiles,
    pub plants: Plants,
    pub sown: Sown,
    pub animals: Animals,
    pub agents: Agents,
    pub tick: i32,
    pub next_uid: i32,
    pub fires: i32,
    pub hearths: i32,
    pub planted: i32,
    /// Ticks left of a storm, and of a drought.
    pub weather: [i32; 2],
    pub rng: Rng,
    /// Randomness for hand-written controllers, kept apart so that it never shifts the world's.
    pub mind: Rng,

    // Helpers that hold no facts of their own.
    /// What there is to see on each tile, kept up to date by `mark`.
    pub(crate) things: Vec<Thing>,
    pub(crate) views: Views,
    pub(crate) grounds: Grounds,
    pub(crate) marks: Marks,
    pub(crate) crowd: Crowd,
    pub suitors: Vec<usize>,
    /// Whoever called out this tick.
    pub speakers: Vec<usize>,
    pub notes: Vec<Notes>,
    /// Bites of this tick: slot, look, biomass. For the recorder.
    pub meals: Vec<(u32, u8, f32)>,
}

impl World {
    /// A new island with founders on it: the team of each, in slot order.
    pub fn new(set: Settings, seed: u64, founders: &[u8]) -> Self {
        let mut rng = Rng::from_seed(seed);
        let map = generate(set.w, set.h, set.shape as usize, &mut rng);
        let mut world = World {
            things: vec![Thing::default(); set.w * set.h],
            views: Views::new(set.w, set.h, &map.level),
            grounds: Grounds::new(set.w, set.h, &map),
            marks: Marks::new(set.w, set.h),
            crowd: Crowd::new(set.w, set.h),
            facts: Facts::default(),
            tiles: Tiles::new(set.w * set.h),
            plants: Plants::new(set.food),
            sown: Sown::new(set.food),
            animals: Animals::new(set.animals),
            agents: Agents::new(set.slots),
            tick: 0,
            next_uid: 0,
            fires: 0,
            hearths: 0,
            planted: 0,
            weather: [0, 0],
            mind: Rng::from_seed(seed ^ 0x5E_ED0F_A117),
            suitors: vec![],
            speakers: vec![],
            notes: vec![Notes::default(); set.slots],
            meals: vec![],
            set,
            map,
            rng,
        };
        world.draw_facts();
        world.begin_water();
        world.begin_soil();
        world.sow(set.food as f64 * 0.7, true);
        world.populate();
        for (i, &team) in founders.iter().enumerate() {
            world.settle(i, team);
        }
        world.look_around();
        world
    }

    /// One list of the world by name, such as `agents.energy` or `map.level`.
    pub fn column(&self, name: &str) -> Option<Column<'_>> {
        let Some((table, name)) = name.split_once('.') else {
            return Some(match name {
                "tick" => std::slice::from_ref(&self.tick).column(),
                "next_uid" => std::slice::from_ref(&self.next_uid).column(),
                "fires" => std::slice::from_ref(&self.fires).column(),
                "hearths" => std::slice::from_ref(&self.hearths).column(),
                "planted" => std::slice::from_ref(&self.planted).column(),
                "weather" => self.weather[..].column(),
                _ => return None,
            });
        };
        match table {
            "agents" => self.agents.column(name),
            "animals" => self.animals.column(name),
            "plants" => self.plants.column(name),
            "tiles" => self.tiles.column(name),
            "sown" => find!(name; self.sown => count),
            "facts" => find!(name; self.facts => nature rhythm treat animal_look animal_cry lasting dry oasis),
            "map" => {
                find!(name; self.map => level kind flowx flowy land fertile rain warmth horizon body)
            }
            _ => None,
        }
    }

    #[inline(always)]
    pub fn tile(&self, i: usize) -> usize {
        self.agents.y[i] as usize * self.set.w + self.agents.x[i] as usize
    }

    /// Notes whether there is anything to see on tile t. Call it after every change to one.
    #[inline]
    pub fn mark(&mut self, t: usize) {
        let plant = self.tiles.plant_at[t];
        let leaves = if plant >= 0 { self.leaves(plant as usize) } else { 0.0 };
        self.things[t] = Thing {
            leaves: 0.5 + 0.5 * leaves,
            shelter: self.tiles.shelter[t],
            plant: if leaves > 0.0 { self.plants.look[plant as usize] } else { NOTHING },
            pile: if self.tiles.pile_look[t] >= 0 { self.tiles.pile_look[t] as u8 } else { NOTHING },
            wet: self.tiles.wet[t],
            burning: self.tiles.burning[t] > 0,
            hearth: self.tiles.hearth[t] > 0,
        };
        let on = plant >= 0 || self.things[t].any();
        self.marks.set(t % self.set.w, t / self.set.w, on);
    }

    fn sort_crowd(&mut self) {
        self.crowd.sort(&self.agents.x, &self.agents.y, &self.agents.energy);
    }

    /// Everything about one another that minds are told: who is near, who could be a partner.
    fn look_around(&mut self) {
        self.speakers = (0..self.agents.voice.len()).filter(|&i| self.agents.voice[i] > 0).collect();
        self.sort_crowd();
        self.mingle();
        self.court();
    }

    pub fn step(&mut self, actions: &[u8]) {
        let n = self.agents.x.len();
        for v in [&mut self.agents.gained, &mut self.agents.effort, &mut self.agents.moved, &mut self.agents.bitter, &mut self.agents.sweet] {
            v.fill(0.0);
        }
        self.agents.died.fill(LIVING);
        self.agents.born.fill(0);
        self.agents.conceived.fill(0);
        self.agents.voice.fill(0);
        self.agents.helped.fill(-1);
        self.agents.harmed.fill(-1);
        self.agents.felt.copy_from_slice(&self.agents.hurt);
        self.meals.clear();
        self.agents.ate.fill(-1);
        let lit = self.light();
        let start = self.tick as usize % n;
        for i in (start..n).chain(0..start) {
            if self.agents.energy[i] > 0.0 && self.agents.born[i] == 0 {
                self.act(i, actions[i], lit);
            }
        }
        self.sort_crowd();
        self.move_animals();
        self.contagion();
        self.deliver();
        self.conceive();
        self.change_weather();
        self.spread_fire();
        self.renew_soil();
        self.heal_soil();
        self.wear();
        self.rot_piles();
        self.tend_plants();
        self.sow(self.set.regrow * self.map.land.len() as f64 / 1000.0, false);
        self.drift_facts();
        self.tick += 1;
        self.look_around();
    }

    /// Does this world have the part that action a belongs to?
    #[inline]
    pub fn can(&self, a: u8) -> bool {
        match a {
            GIVE => self.set.has(SOCIAL),
            CRACK..=COOK => self.set.has(TREATMENTS),
            LIGHT..=BUILD => self.set.has(BUILDINGS),
            CALL.. => self.set.has(CALLS),
            _ => true,
        }
    }

    /// What forager i could do right now, given what it senses. A body knows that it cannot walk through a
    /// cliff, drink without water or give with empty hands; whether any of it is wise is not said here.
    pub fn possible(&self, i: usize, s: &Senses) -> [bool; N_ACTIONS] {
        let t = self.tile(i);
        let (holds, someone) = (self.agents.held[i] > 0.0, s.who[0] >= 0);
        let food = self.within_reach(i, t);
        let ashore = self.map.kind[t] != SEA && !self.tiles.wet[t];
        std::array::from_fn(|a| {
            self.can(a as u8)
                && match a as u8 {
                    1..=8 => s.places[a][P_BLOCKED] == 0.0,
                    EAT => food.is_some() && self.agents.gut[i] < GUT * self.agents.mass[i],
                    DRINK_UP => s.places[0][P_WATER] > 0.0,
                    TAKE => food.is_some_and(|(from, look, ..)| from != Where::Hands && (!holds || self.agents.held_look[i] == look as i8)),
                    DROP => holds,
                    GIVE => holds && someone,
                    HIT => someone || s.places[0][P_ANIMAL..P_ANIMAL + 4].iter().any(|&v| v > 0.0),
                    CRACK => holds,
                    SOAK => holds && s.places[0][P_WATER] > 0.0,
                    COOK => holds && s.places.iter().any(|p| p[P_HEARTH] > 0.7),
                    LIGHT => ashore && (self.weather[0] == 0 || self.tiles.hearth[t] > 0),
                    PLANT => self.agents.held[i] >= SEEDLING && self.agents.held_look[i] != MEAT as i8 && self.map.fertile[t] && self.tiles.plant_at[t] < 0,
                    BUILD => ashore,
                    _ => true,
                }
        })
    }

    fn act(&mut self, i: usize, a: u8, lit: f64) {
        let mut t = self.tile(i);
        let why = self.live(i, t, lit);
        if why != LIVING {
            self.die(i, why);
            return;
        }
        self.agents.blocked[i] = false;
        self.agents.last_action[i] = a;
        let mut cost = 0.0;
        let mother = self.mother_near(i).filter(|_| self.agents.age[i] < CARRIED);
        self.agents.carried[i] = mother.is_some();
        if let Some(m) = mother {
            (self.agents.x[i], self.agents.y[i]) = (self.agents.x[m], self.agents.y[m]);
        } else if (1..=8).contains(&a) {
            cost = self.walk(i, t, a as usize);
            self.drift(i, t);
        } else {
            self.drift(i, t);
            let less = self.agents.tired[i] - RESTING;
            self.agents.tired[i] = if less > 0.0 { less } else { 0.0 };
        }
        t = self.tile(i);
        match a {
            EAT => self.eat(i, t),
            DRINK_UP => self.drink(i, t),
            TAKE => self.take(i, t),
            DROP => self.drop_held(i, t),
            GIVE => self.give(i),
            HIT => {
                let (killed, spent) = self.hit(i);
                cost = spent;
                if let Some(j) = killed {
                    self.die(j, FOUGHT);
                }
                if self.agents.hurt[i] >= 1.0 {
                    self.die(i, FOUGHT);
                    return;
                }
            }
            CRACK..=COOK if self.set.has(TREATMENTS) => cost = self.treat(i, t, a),
            LIGHT if self.set.has(BUILDINGS) => cost = self.light_fire(t),
            PLANT if self.set.has(BUILDINGS) => cost = self.plant(i, t),
            BUILD if self.set.has(BUILDINGS) => cost = self.build(i, t),
            CALL.. if self.set.has(CALLS) => self.agents.voice[i] = a - CALL + 1,
            _ => {}
        }
        if !self.set.has(THIRSTY) {
            self.agents.water[i] = WATER_FULL;
        }
        self.agents.effort[i] = cost;
        self.agents.energy[i] -= cost;
        if self.tiles.burning[t] > 0 {
            self.agents.hurt[i] += BURN;
            if self.agents.hurt[i] >= 1.0 {
                self.die(i, BURNED);
                return;
            }
        }
        if self.agents.energy[i] <= 0.0 {
            self.die(i, STARVED);
        }
    }

    pub fn die(&mut self, i: usize, why: u8) {
        let t = self.tile(i);
        self.drop_held(i, t);
        self.feed_soil(t, 0.3);
        self.agents.energy[i] = 0.0;
        self.agents.died[i] = why;
        if !self.set.has(BIRTHS) {
            self.replace(i);
            // Others may still look for neighbours this tick, and the newcomer stands somewhere else.
            self.sort_crowd();
        }
    }
}
