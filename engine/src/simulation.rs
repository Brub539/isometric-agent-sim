//! Port of isosim/simulation.py: the state of one world and one tick of it.

use crate::agent::controllers::Notes;
use crate::agent::genome::Genes;
use crate::agent::hands::Where;
use crate::agent::senses::{Grounds, Marks, Senses, Thing, Views, NOTHING};
use crate::rng::Rng;
use crate::settings::*;
use crate::world::nature::Facts;
use crate::world::terrain::{generate, Land};

/// Foragers sorted by the block of tiles they are in, so that neighbours are found without asking everyone.
pub struct Crowd {
    cols: usize,
    rows: usize,
    start: Vec<u32>,
    who: Vec<u32>,
}

const BLOCK: f64 = 8.0;

impl Crowd {
    fn new(w: usize, h: usize) -> Self {
        let (cols, rows) = (w.div_ceil(BLOCK as usize), h.div_ceil(BLOCK as usize));
        Crowd { cols, rows, start: vec![0; cols * rows + 1], who: vec![] }
    }

    fn sort(&mut self, px: &[f64], py: &[f64], energy: &[f64]) {
        let cols = self.cols;
        let block = |i: usize| (py[i] / BLOCK) as usize * cols + (px[i] / BLOCK) as usize;
        self.start.fill(0);
        for i in 0..px.len() {
            if energy[i] > 0.0 {
                self.start[block(i) + 1] += 1;
            }
        }
        for b in 1..self.start.len() {
            self.start[b] += self.start[b - 1];
        }
        self.who.clear();
        self.who.resize(self.start[self.start.len() - 1] as usize, 0);
        let mut next = self.start.clone();
        for i in 0..px.len() {
            if energy[i] > 0.0 {
                let b = block(i);
                self.who[next[b] as usize] = i as u32;
                next[b] += 1;
            }
        }
    }

    /// Calls `f` with everyone who might be within reach of a point, and some who are not.
    #[inline(always)]
    pub fn each(&self, x: f64, y: f64, reach: f64, mut f: impl FnMut(usize)) {
        let low = |v: f64| ((v - reach) / BLOCK).max(0.0) as usize;
        let high = |v: f64, n: usize| (((v + reach) / BLOCK) as usize).min(n - 1);
        for row in low(y)..=high(y, self.rows) {
            let (a, b) = (row * self.cols + low(x), row * self.cols + high(x, self.cols));
            for &i in &self.who[self.start[a] as usize..self.start[b + 1] as usize] {
                f(i as usize);
            }
        }
    }
}

macro_rules! world {
    ([$tiles:ident, $plants:ident, $animals:ident, $slots:ident] $($(#[$doc:meta])* $name:ident: $t:ty = $init:expr;)*) => {
        pub struct World {
            pub set: Settings,
            pub map: Land,
            pub facts: Facts,
            pub(crate) views: Views,
            pub(crate) grounds: Grounds,
            pub(crate) marks: Marks,
            pub(crate) crowd: Crowd,
            pub rng: Rng,
            /// Randomness for hand-written controllers, kept apart so that it never shifts the world's.
            pub mind: Rng,
            $($(#[$doc])* pub $name: $t,)*
        }

        impl World {
            fn empty(set: Settings, seed: u64) -> Self {
                let mut rng = Rng::from_seed(seed);
                let map = generate(set.w, set.h, set.shape as usize, &mut rng);
                let ($tiles, $plants, $animals, $slots) = (set.w * set.h, set.food, set.animals, set.slots);
                World {
                    views: Views::new(set.w, set.h, &map.level),
                    grounds: Grounds::new(set.w, set.h, &map),
                    marks: Marks::new(set.w, set.h),
                    crowd: Crowd::new(set.w, set.h),
                    facts: Facts {
                        nature: vec![], rhythm: vec![], treat: vec![], tinder: 0, animal_look: vec![], animal_cry: vec![],
                        lasting: vec![], dry: vec![], oasis: vec![],
                    },
                    mind: Rng::from_seed(seed ^ 0x5E_ED0F_A117),
                    $($name: $init,)*
                    set, map, rng,
                }
            }
        }
    };
}

world! {
    [tiles, plants, animals, slots]
    wet: Vec<bool> = vec![false; tiles];
    /// What there is to see on each tile, kept up to date by `mark`.
    things: Vec<Thing> = vec![Thing::default(); tiles];
    moist: Vec<f64> = vec![0.0; tiles];
    rich: Vec<f64> = vec![0.0; tiles];
    burning: Vec<i8> = vec![0; tiles];
    scorched: Vec<u8> = vec![0; tiles];
    plant_at: Vec<i32> = vec![-1; tiles];
    pile_look: Vec<i8> = vec![-1; tiles];
    pile: Vec<f64> = vec![0.0; tiles];
    pile_quality: Vec<f64> = vec![0.0; tiles];
    track_look: Vec<i8> = vec![-1; tiles];
    track_tick: Vec<i32> = vec![0; tiles];
    hearth: Vec<i32> = vec![0; tiles];
    shelter: Vec<f64> = vec![0.0; tiles];
    // plants
    plantx: Vec<i32> = vec![-1; plants];
    planty: Vec<i32> = vec![0; plants];
    look: Vec<u8> = vec![0; plants];
    biomass: Vec<f64> = vec![0.0; plants];
    count: [i32; LOOKS] = [0; LOOKS];
    /// Empty plant slots, one bit each.
    free: Vec<u64> = (0..plants.div_ceil(64)).map(|k| if plants - k * 64 >= 64 { u64::MAX } else { (1 << (plants - k * 64)) - 1 }).collect();
    // animals
    ax: Vec<f64> = vec![0.0; animals];
    ay: Vec<f64> = vec![0.0; animals];
    akind: Vec<u8> = vec![0; animals];
    afood: Vec<f64> = vec![0.0; animals];
    ahurt: Vec<f64> = vec![0.0; animals];
    amode: Vec<u8> = vec![0; animals];
    aclock: Vec<i32> = vec![0; animals];
    await_: Vec<i32> = vec![0; animals];
    aprey: Vec<i32> = vec![0; animals];
    aheading: Vec<u8> = vec![0; animals];
    acry: Vec<bool> = vec![false; animals];
    // foragers
    px: Vec<f64> = vec![0.0; slots];
    py: Vec<f64> = vec![0.0; slots];
    energy: Vec<f64> = vec![0.0; slots];
    cap: Vec<f64> = vec![0.0; slots];
    mass: Vec<f64> = vec![0.0; slots];
    water: Vec<f64> = vec![0.0; slots];
    core: Vec<f64> = vec![0.0; slots];
    gut: Vec<f64> = vec![0.0; slots];
    broth: Vec<f64> = vec![0.0; slots];
    hurt: Vec<f64> = vec![0.0; slots];
    felt: Vec<f64> = vec![0.0; slots];
    poison: Vec<f64> = vec![0.0; slots];
    tired: Vec<f64> = vec![0.0; slots];
    held: Vec<f64> = vec![0.0; slots];
    held_quality: Vec<f64> = vec![0.0; slots];
    bitter: Vec<f64> = vec![0.0; slots];
    sweet: Vec<f64> = vec![0.0; slots];
    moved: Vec<f64> = vec![0.0; slots];
    effort: Vec<f64> = vec![0.0; slots];
    company: Vec<f64> = vec![0.0; slots];
    frailty: Vec<f64> = vec![0.0; slots];
    gained: Vec<f64> = vec![0.0; slots];
    eaten: Vec<f64> = vec![0.0; slots];
    gifts: Vec<f64> = vec![0.0; slots];
    thinking: Vec<f64> = vec![0.0; slots];
    genes: Vec<Genes> = vec![[0.0; N_GENES]; slots];
    unborn: Vec<Genes> = vec![[0.0; N_GENES]; slots];
    age: Vec<i32> = vec![0; slots];
    team: Vec<u8> = vec![0; slots];
    female: Vec<bool> = vec![false; slots];
    uid: Vec<i32> = vec![-1; slots];
    line: Vec<i32> = vec![-1; slots];
    mother: Vec<i32> = vec![-1; slots];
    father: Vec<i32> = vec![-1; slots];
    mother_slot: Vec<i32> = vec![-1; slots];
    sire: Vec<i32> = vec![-1; slots];
    sire_slot: Vec<i32> = vec![-1; slots];
    sire_generation: Vec<i32> = vec![0; slots];
    generation: Vec<i32> = vec![0; slots];
    children: Vec<i32> = vec![0; slots];
    rest: Vec<i32> = vec![0; slots];
    pregnant: Vec<i32> = vec![0; slots];
    ready: Vec<bool> = vec![false; slots];
    mate: Vec<i32> = vec![-1; slots];
    sick: Vec<i32> = vec![0; slots];
    immune: Vec<i32> = vec![0; slots];
    carried: Vec<bool> = vec![false; slots];
    held_look: Vec<i8> = vec![-1; slots];
    helped: Vec<i32> = vec![-1; slots];
    harmed: Vec<i32> = vec![-1; slots];
    voice: Vec<u8> = vec![0; slots];
    last_action: Vec<u8> = vec![0; slots];
    blocked: Vec<bool> = vec![false; slots];
    heading: Vec<u8> = vec![0; slots];
    died: Vec<u8> = vec![0; slots];
    /// 1 + the mother's slot for a child of this tick, -1 for a founder who took a dead one's place.
    born: Vec<i32> = vec![0; slots];
    /// 1 + the father's slot for whoever conceived this tick.
    conceived: Vec<i32> = vec![0; slots];
    // clock
    tick: i32 = 0;
    next_uid: i32 = 0;
    fires: i32 = 0;
    hearths: i32 = 0;
    planted: i32 = 0;
    weather: [i32; 2] = [0, 0];
    // helpers that hold no facts of their own
    suitors: Vec<usize> = vec![];
    /// Whoever called out this tick.
    speakers: Vec<usize> = vec![];
    /// The look of what everyone ate this tick, or -1.
    ate: Vec<i8> = vec![-1; slots];
    notes: Vec<Notes> = vec![Notes::default(); slots];
    /// Bites of this tick: slot, look, biomass. For the recorder.
    meals: Vec<(u32, u8, f32)> = vec![];
}

impl World {
    pub fn new(set: Settings, seed: u64, founders: &[u8]) -> Self {
        let mut world = World::empty(set, seed);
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

    #[inline(always)]
    pub fn tile(&self, i: usize) -> usize {
        self.py[i] as usize * self.set.w + self.px[i] as usize
    }

    /// Notes whether there is anything to see on tile t. Call it after every change to one.
    #[inline]
    pub fn mark(&mut self, t: usize) {
        let plant = self.plant_at[t];
        let leaves = if plant >= 0 { self.leaves(plant as usize) } else { 0.0 };
        self.things[t] = Thing {
            leaves: 0.5 + 0.5 * leaves,
            shelter: self.shelter[t],
            plant: if leaves > 0.0 { self.look[plant as usize] } else { NOTHING },
            pile: if self.pile_look[t] >= 0 { self.pile_look[t] as u8 } else { NOTHING },
            wet: self.wet[t],
            burning: self.burning[t] > 0,
            hearth: self.hearth[t] > 0,
        };
        let on = plant >= 0 || self.things[t].any();
        self.marks.set(t % self.set.w, t / self.set.w, on);
    }

    fn sort_crowd(&mut self) {
        self.crowd.sort(&self.px, &self.py, &self.energy);
    }

    /// Everything about one another that minds are told: who is near, who could be a partner.
    fn look_around(&mut self) {
        self.speakers = (0..self.voice.len()).filter(|&i| self.voice[i] > 0).collect();
        self.sort_crowd();
        self.mingle();
        self.court();
    }

    pub fn step(&mut self, actions: &[u8]) {
        let n = self.px.len();
        for v in [&mut self.gained, &mut self.effort, &mut self.moved, &mut self.bitter, &mut self.sweet] {
            v.fill(0.0);
        }
        self.died.fill(LIVING);
        self.born.fill(0);
        self.conceived.fill(0);
        self.voice.fill(0);
        self.helped.fill(-1);
        self.harmed.fill(-1);
        self.felt.copy_from_slice(&self.hurt);
        self.meals.clear();
        self.ate.fill(-1);
        let lit = self.light();
        let start = self.tick as usize % n;
        for i in (start..n).chain(0..start) {
            if self.energy[i] > 0.0 && self.born[i] == 0 {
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
        let (holds, someone) = (self.held[i] > 0.0, s.who[0] >= 0);
        let food = self.within_reach(i, t);
        let ashore = self.map.kind[t] != SEA && !self.wet[t];
        std::array::from_fn(|a| {
            self.can(a as u8)
                && match a as u8 {
                    1..=8 => s.places[a][P_BLOCKED] == 0.0,
                    EAT => food.is_some() && self.gut[i] < GUT * self.mass[i],
                    DRINK_UP => s.places[0][P_WATER] > 0.0,
                    TAKE => food.is_some_and(|(from, look, ..)| from != Where::Hands && (!holds || self.held_look[i] == look as i8)),
                    DROP => holds,
                    GIVE => holds && someone,
                    HIT => someone || s.places[0][P_ANIMAL..P_ANIMAL + 4].iter().any(|&v| v > 0.0),
                    CRACK => holds,
                    SOAK => holds && s.places[0][P_WATER] > 0.0,
                    COOK => holds && s.places.iter().any(|p| p[P_HEARTH] > 0.7),
                    LIGHT => ashore && (self.weather[0] == 0 || self.hearth[t] > 0),
                    PLANT => self.held[i] >= SEEDLING && self.held_look[i] != MEAT as i8 && self.map.fertile[t] && self.plant_at[t] < 0,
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
        self.blocked[i] = false;
        self.last_action[i] = a;
        let mut cost = 0.0;
        let mother = self.mother_near(i).filter(|_| self.age[i] < CARRIED);
        self.carried[i] = mother.is_some();
        if let Some(m) = mother {
            (self.px[i], self.py[i]) = (self.px[m], self.py[m]);
        } else if (1..=8).contains(&a) {
            cost = self.walk(i, t, a as usize);
            self.drift(i, t);
        } else {
            self.drift(i, t);
            let less = self.tired[i] - RESTING;
            self.tired[i] = if less > 0.0 { less } else { 0.0 };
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
                if self.hurt[i] >= 1.0 {
                    self.die(i, FOUGHT);
                    return;
                }
            }
            CRACK..=COOK if self.set.has(TREATMENTS) => cost = self.treat(i, t, a),
            LIGHT if self.set.has(BUILDINGS) => cost = self.light_fire(t),
            PLANT if self.set.has(BUILDINGS) => cost = self.plant(i, t),
            BUILD if self.set.has(BUILDINGS) => cost = self.build(i, t),
            CALL.. if self.set.has(CALLS) => self.voice[i] = a - CALL + 1,
            _ => {}
        }
        if !self.set.has(THIRSTY) {
            self.water[i] = WATER_FULL;
        }
        self.effort[i] = cost;
        self.energy[i] -= cost;
        if self.burning[t] > 0 {
            self.hurt[i] += BURN;
            if self.hurt[i] >= 1.0 {
                self.die(i, BURNED);
                return;
            }
        }
        if self.energy[i] <= 0.0 {
            self.die(i, STARVED);
        }
    }

    pub fn die(&mut self, i: usize, why: u8) {
        let t = self.tile(i);
        self.drop_held(i, t);
        self.feed_soil(t, 0.3);
        self.energy[i] = 0.0;
        self.died[i] = why;
        if !self.set.has(BIRTHS) {
            self.replace(i);
            // Others may still look for neighbours this tick, and the newcomer stands somewhere else.
            self.sort_crowd();
        }
    }
}
