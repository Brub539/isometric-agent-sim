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
pub const LONG: u64 = 12;
/// Tiles across an island, and people who land there.
const SIZE: usize = 64;
const PEOPLE: usize = 45;

/// Counts over everyone who lived on some islands.
#[derive(Clone, Default, Debug)]
pub struct Marks {
    pub lived: f64,
    pub lives: f64,
    ticks: f64,
    /// For each skill, how often it was called for, and how often it was there.
    asked: [f64; SKILLS.len()],
    met: [f64; SKILLS.len()],
    /// How many are alive at the end.
    pub people: usize,
}

impl Marks {
    /// Ticks from birth to death.
    pub fn life(&self) -> f64 {
        self.lived / self.lives.max(1.0)
    }

    /// People alive at a time, on average.
    pub fn crowd(&self) -> f64 {
        self.lived / self.ticks.max(1.0)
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
        self.ticks += o.ticks;
        self.people += o.people;
    }

    fn see(&mut self, skill: usize, met: bool) {
        self.asked[skill] += 1.0;
        self.met[skill] += met as u8 as f64;
    }

    fn look(&mut self, p: &Population) {
        let (w, a, lit) = (&p.world, &p.world.agents, p.world.light());
        self.ticks += 1.0;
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
pub fn exam(
    stock: &[Creature],
    (mind, parts): (u32, u32),
    (islands, seed): (u64, u64),
    days: u64,
) -> Vec<Marks> {
    let customs = Customs { mind, frozen: true, ..Customs::default() };
    let set = Settings { w: SIZE, h: SIZE, founders: PEOPLE, parts };
    let sit = |k: u64| {
        let mut p = Population::new(set, seed + k, stock.to_vec(), customs);
        let mut marks = Marks::default();
        for _ in 0..days * DAY as u64 {
            p.tick();
            marks.look(&p);
        }
        marks.people = p.world.alive();
        marks
    };
    (0..islands).into_par_iter().map(sit).collect()
}
