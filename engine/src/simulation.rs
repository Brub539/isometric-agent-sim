//! Port of isosim/simulation.py: the state of one world and one tick of it.

use crate::agent::body::capacity;
use crate::agent::vision::Remembered;
use crate::rng::Rng;
use crate::settings::*;
use crate::world::terrain::{generate, Land};

pub struct World {
    pub set: Settings,
    pub map: Land,
    // Level and slowness with a border WINDOW wide, so close-ups are plain row copies. The border is
    // infinitely high, which the clamp in `observe` turns into a wall.
    pub(crate) pad_level: Vec<f32>,
    pub(crate) pad_slow: Vec<f32>,

    pub food_at: Vec<i16>,
    pub foodx: Vec<i32>,
    pub foody: Vec<i32>,
    // Middles of the plants' tiles; an empty slot sits at infinity, out of everyone's range.
    pub(crate) midx: Vec<f64>,
    pub(crate) midy: Vec<f64>,
    pub(crate) grave: i32,

    pub px: Vec<f64>,
    pub py: Vec<f64>,
    // The tile under each forager: the floor of (px, py).
    pub(crate) tx: Vec<i32>,
    pub(crate) ty: Vec<i32>,
    pub energy: Vec<f64>,
    pub genes: Vec<[f64; N_GENES]>,
    pub eaten: Vec<f64>,
    pub warmth: Vec<f64>,
    pub groupx: Vec<f64>,
    pub groupy: Vec<f64>,
    pub groupw: Vec<f64>,
    pub gained: Vec<f64>,
    pub age: Vec<i32>,
    pub team: Vec<u8>,
    pub uid: Vec<i32>,
    pub line: Vec<i32>,
    pub mother: Vec<i32>,
    pub father: Vec<i32>,
    pub generation: Vec<i32>,
    pub children: Vec<i32>,
    pub rest: Vec<i32>,
    pub ready: Vec<bool>,
    pub mate: Vec<i32>,
    pub told: Vec<i32>,
    pub last_action: Vec<u8>,
    pub blocked: Vec<bool>,
    pub heading: Vec<u8>,
    pub died: Vec<u8>,
    pub born: Vec<u8>,

    pub(crate) spotted: Vec<i32>,
    pub(crate) seen: Vec<Vec<(u32, f64)>>,
    pub(crate) rays: Vec<Remembered>,

    pub rng: Rng,
    /// Randomness for whoever controls the foragers, kept apart so that it never shifts the world's.
    pub mind: Rng,
    pub tick: i64,
    pub next_uid: i32,
    /// Children of this tick, in order: slot, mother's slot, father's slot (-1 for founders).
    pub births: Vec<(usize, i32, i32)>,
}

impl World {
    pub fn new(set: Settings, seed: u64, founders: &[u8]) -> Self {
        let mut rng = Rng::from_seed(seed);
        let map = generate(set.w, set.h, &mut rng);
        let pw = set.w + 2 * WINDOW;
        let ph = set.h + 2 * WINDOW;
        let mut pad_level = vec![f32::INFINITY; pw * ph];
        let mut pad_slow = vec![1.0f32; pw * ph];
        for y in 0..set.h {
            for x in 0..set.w {
                let p = (y + WINDOW) * pw + x + WINDOW;
                pad_level[p] = map.level[y * set.w + x] as f32;
                pad_slow[p] = (1.0 - SPEED[map.ttype[y * set.w + x] as usize] / 1.2) as f32;
            }
        }
        let n = set.slots;
        let mut world = World {
            food_at: vec![-1; set.w * set.h],
            foodx: vec![-1; set.food],
            foody: vec![0; set.food],
            midx: vec![f64::INFINITY; set.food],
            midy: vec![f64::INFINITY; set.food],
            grave: -1,
            px: vec![0.0; n],
            py: vec![0.0; n],
            tx: vec![0; n],
            ty: vec![0; n],
            energy: vec![0.0; n],
            genes: vec![[0.0; N_GENES]; n],
            eaten: vec![0.0; n],
            warmth: vec![0.0; n],
            groupx: vec![0.0; n],
            groupy: vec![0.0; n],
            groupw: vec![0.0; n],
            gained: vec![0.0; n],
            age: vec![0; n],
            team: vec![0; n],
            uid: vec![-1; n],
            line: vec![-1; n],
            mother: vec![-1; n],
            father: vec![-1; n],
            generation: vec![0; n],
            children: vec![0; n],
            rest: vec![0; n],
            ready: vec![false; n],
            mate: vec![-1; n],
            told: vec![-1; n],
            last_action: vec![0; n],
            blocked: vec![false; n],
            heading: vec![0; n],
            died: vec![LIVING; n],
            born: vec![0; n],
            spotted: vec![-1; n],
            seen: vec![vec![]; n],
            rays: vec![Remembered::new(set.food); n],
            rng,
            mind: Rng::from_seed(seed ^ 0x5E_ED0F_A117),
            tick: 0,
            next_uid: 0,
            births: vec![],
            set,
            map,
            pad_level,
            pad_slow,
        };
        for (i, &team) in founders.iter().enumerate() {
            world.settle(i, team);
        }
        world.grow(set.food as f64 * 0.7, true);
        world.mingle();
        world.court();
        world
    }

    #[inline]
    pub fn tile(&self, i: usize) -> usize {
        self.ty[i] as usize * self.set.w + self.tx[i] as usize
    }

    pub fn alive(&self, i: usize) -> bool {
        self.energy[i] > 0.0
    }

    pub fn step(&mut self, actions: &[u8]) {
        let n = self.px.len();
        self.gained.fill(0.0);
        self.died.fill(LIVING);
        self.born.fill(0);
        self.births.clear();
        let start = (self.tick % n as i64) as usize;
        for k in 0..n {
            let i = (k + start) % n;
            if self.energy[i] <= 0.0 {
                continue;
            }
            let a = actions[i];
            self.blocked[i] = false;
            let mut cost = self.resting_cost(i);
            if a > 0 {
                cost += self.walk(i, a as usize);
            }
            self.drift(i);
            self.last_action[i] = a;
            self.age[i] += 1;
            if self.rest[i] > 0 {
                self.rest[i] -= 1;
            }
            let cap = capacity(self.age[i]);
            let e = self.energy[i] - cost;
            self.energy[i] = if e > cap { cap } else { e };
            let here = self.tile(i);
            if self.energy[i] > 0.0 && self.food_at[here] >= 0 {
                self.eat(i, here, cap);
            }
            if self.energy[i] <= 0.0 {
                self.die(i, here, STARVED);
            } else if self.age[i] >= MAX_AGE {
                self.die(i, here, OLD_AGE);
            }
        }
        if self.set.births {
            self.breed();
        }
        self.grow(self.set.regrow, false);
        self.tick += 1;
        self.mingle();
        self.court();
    }

    fn eat(&mut self, i: usize, here: usize, cap: f64) {
        let before = self.energy[i];
        let mut fed = before + self.meal(i, here);
        if fed > cap {
            fed = cap;
        }
        let f = self.food_at[here] as usize;
        self.food_at[here] = -1;
        self.foodx[f] = -1;
        self.midx[f] = f64::INFINITY;
        self.energy[i] = fed;
        self.gained[i] = fed - before;
        self.eaten[i] += fed - before;
        self.share_meal(i, fed - before);
    }

    fn die(&mut self, i: usize, here: usize, why: u8) {
        self.energy[i] = 0.0;
        self.died[i] = why;
        if self.map.fertile[here] {
            self.grave = here as i32;
        }
        if !self.set.births {
            self.replace(i);
        }
    }
}
