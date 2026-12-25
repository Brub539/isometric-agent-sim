//! An exam: how a brain fares on islands that it was not trained on.

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use crate::settings::*;
use crate::world::Kind;

pub const SKILLS: [&str; 7] =
    ["safe food", "tools", "fire", "homes", "farming", "gifts", "robbery"];
const SAFE: usize = 0;
const TOOL: usize = 1;
const WARM: usize = 2;
const HOUSED: usize = 3;
const FARMS: usize = 4;
const GIVES: usize = 5;
const ROBS: usize = 6;

/// Days that an exam lasts: four years of seasons.
const LONG: i32 = 12;
/// Tiles across a small island, where newcomers keep at least so many alive, and a large one
/// without newcomers.
const SMALL: (usize, usize) = (32, 8);
const LARGE: (usize, usize) = (64, 100);

/// Counts over everyone who lived on some islands.
#[derive(Clone, Default, Debug)]
pub struct Marks {
    pub lived: f64,
    pub lives: f64,
    /// For each skill, how often it was called for, and how often it was there.
    asked: [f64; SKILLS.len()],
    met: [f64; SKILLS.len()],
    /// How many are alive at the end on an island without newcomers.
    pub people: usize,
}

impl Marks {
    /// Ticks from birth to death.
    pub fn life(&self) -> f64 {
        self.lived / self.lives.max(1.0)
    }

    /// How far each skill is in use. Chance alone does any act now and then, so what counts is what
    /// comes of it: the share of the time that grown-ups are free of poison, have a sharp tool, and
    /// have a fire near or a roof overhead when it is cold; the share of plant food that somebody
    /// tended; gifts and robberies in a life.
    pub fn skills(&self) -> [f64; SKILLS.len()] {
        std::array::from_fn(|k| self.met[k] / self.asked[k].max(1.0))
    }

    pub fn add(&mut self, o: &Marks) {
        (self.lived, self.lives) = (self.lived + o.lived, self.lives + o.lives);
        for k in 0..SKILLS.len() {
            self.asked[k] += o.asked[k];
            self.met[k] += o.met[k];
        }
        self.people += o.people;
    }

    fn see(&mut self, skill: usize, met: bool) {
        self.asked[skill] += 1.0;
        self.met[skill] += met as u8 as f64;
    }

    fn look(&mut self, p: &Population) {
        let (w, a, lit) = (&p.world, &p.world.agents, p.world.light());
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            self.lived += 1.0;
            if a.age[i] < ADULT {
                continue;
            }
            self.see(SAFE, a.poison[i] < 0.2);
            self.see(TOOL, a.tool[i] >= 0.5);
            if w.air(w.tile(i), lit) < w.critical(i) - 5.0 {
                self.see(WARM, w.fire_near(a.x[i], a.y[i]));
                self.see(HOUSED, w.roof(w.tile(i)) >= 1.0);
            }
        }
        for i in (0..a.len()).filter(|&i| a.died[i] != LIVING) {
            self.lives += 1.0;
            self.asked[FARMS] += a.picked[i];
            self.met[FARMS] += a.crops[i];
        }
        let count = |kind: Kind| w.events.iter().filter(|e| e.kind == kind).count() as f64;
        self.met[GIVES] += count(Kind::Gave);
        self.met[ROBS] += count(Kind::Robbed);
        (self.asked[GIVES], self.asked[ROBS]) = (self.lives, self.lives);
    }
}

/// Marks for each of so many islands. The same seed gives the same islands to every brain.
pub fn exam(stock: &[Creature], mind: u32, parts: u32, islands: u64, seed: u64) -> Vec<Marks> {
    let customs = Customs { mind, frozen: true, ..Customs::default() };
    let begin = |(size, founders), least, seed: u64| {
        let set = Settings { w: size, h: size, shape: 0, founders, parts };
        Population::new(set, seed, stock.to_vec(), Customs { least, ..customs })
    };
    let sit = |k: u64| {
        let mut marks = Marks::default();
        let mut small = begin(SMALL, SMALL.1, seed + k);
        small.world.tick = (k * YEAR as u64 / islands) as i32;
        let mut large = begin(LARGE, 0, seed + 1000 + k);
        for _ in 0..LONG * DAY {
            small.tick();
            marks.look(&small);
            large.tick();
        }
        marks.people = large.world.alive();
        marks
    };
    (0..islands).into_par_iter().map(sit).collect()
}
