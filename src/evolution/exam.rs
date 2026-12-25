//! An exam: how a brain fares on islands that it was not trained on.

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use crate::planner::Planner;
use crate::settings::*;
use crate::simulation::World;
use crate::world::Kind;

/// What an exam measures. The first SKILLS of them are the skills that a people can pick up.
pub const MEASURES: [&str; 17] = [
    "safe food",
    "tools",
    "fire",
    "homes",
    "farming",
    "gifts",
    "robbery",
    "to others",
    "thefts",
    "break-ins",
    "held off",
    "stored",
    "children",
    "blows",
    "killed",
    "winters",
    "prey",
];
pub const SKILLS: usize = 7;
const SAFE: usize = 0;
const TOOL: usize = 1;
const WARM: usize = 2;
const HOUSED: usize = 3;
const FARMS: usize = 4;
const GIVES: usize = 5;
const ROBS: usize = 6;
const KIND: usize = 7;
const STEALS: usize = 8;
const BREAKS_IN: usize = 9;
const HOLDS: usize = 10;
const STORES: usize = 11;
const GROWN: usize = 12;
const BLOWS: usize = 13;
const KILLS: usize = 14;
const WINTERS: usize = 15;
const HUNTS: usize = 16;

/// Ticks without a blow after which whoever tried to break in has given up.
const GIVEN_UP: i32 = 40;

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
    /// For each measure, how often it was called for, and how often it was there.
    asked: [f64; MEASURES.len()],
    met: [f64; MEASURES.len()],
    /// How many are alive at the end, and how many there were as the last winter began.
    pub people: usize,
    autumn: f64,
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

    /// Chance alone does any act now and then, so what counts is what comes of it: the share of the
    /// time that grown-ups are free of poison, have a sharp tool, and have a fire near or a roof
    /// overhead when it is cold; the share of plant food that somebody tended; gifts, robberies,
    /// gifts to other families, thefts from stores and homes attacked in a life; the share of those
    /// homes that held; days of food at home for each person as winter begins; children who grew up
    /// on an island; blows in a life; the share of deaths that people dealt; the share of a people
    /// that a winter takes; and animals brought down in a life.
    pub fn measures(&self) -> [f64; MEASURES.len()] {
        std::array::from_fn(|k| self.met[k] / self.asked[k].max(1.0))
    }

    pub fn add(&mut self, o: &Marks) {
        (self.lived, self.lives) = (self.lived + o.lived, self.lives + o.lives);
        for k in 0..MEASURES.len() {
            self.asked[k] += o.asked[k];
            self.met[k] += o.met[k];
        }
        self.ticks += o.ticks;
        self.people += o.people;
    }

    fn see(&mut self, what: usize, met: bool) {
        self.asked[what] += 1.0;
        self.met[what] += met as u8 as f64;
    }

    fn look(&mut self, w: &World) {
        let (a, lit) = (&w.agents, w.light());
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
            self.see(KILLS, a.died[i] == FOUGHT);
            self.asked[FARMS] += a.picked[i];
            self.met[FARMS] += a.crops[i];
        }
        let line = |uid: i32| (0..a.len()).find(|&i| a.uid[i] == uid).map(|i| a.line[i]);
        for e in &w.events {
            match e.kind {
                Kind::Gave => {
                    self.met[GIVES] += 1.0;
                    self.met[KIND] += (line(e.who) != line(e.whom)) as u8 as f64;
                }
                Kind::Robbed => self.met[ROBS] += 1.0,
                Kind::Struck => self.met[BLOWS] += 1.0,
                Kind::Stole => self.met[STEALS] += 1.0,
                Kind::Hunted => self.met[HUNTS] += 1.0,
                _ => {}
            }
        }
        for what in [GIVES, ROBS, KIND, STEALS, BREAKS_IN, BLOWS, HUNTS] {
            self.asked[what] = self.lives;
        }
        if w.tick % YEAR == YEAR / 2 {
            let homes = (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0);
            let food: f64 = homes.map(|h| w.pile_on(w.homes.tile[h] as usize).amount).sum();
            self.met[STORES] += food * PLANT_ENERGY / (BASAL_COST * DAY as f64);
            self.asked[STORES] += w.alive() as f64;
            self.autumn = w.alive() as f64;
        }
        if w.tick % YEAR == 0 {
            self.asked[WINTERS] += self.autumn;
            self.met[WINTERS] += self.autumn - w.alive() as f64;
        }
        let grown =
            (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] == ADULT && a.generation[i] > 0);
        self.met[GROWN] += grown.count() as f64;
    }

    /// Follows every attack on a home with walls until they give way or nobody strikes any more.
    fn guard(&mut self, w: &World, sieges: &mut Vec<Siege>) {
        for e in w.events.iter().filter(|e| e.kind == Kind::Raided) {
            let Some(home) = w.home_on(e.tile as usize) else { continue };
            match sieges.iter_mut().find(|s| s.home == home) {
                Some(siege) => siege.last = w.tick,
                None => {
                    sieges.push(Siege { home, last: w.tick });
                    self.met[BREAKS_IN] += 1.0;
                }
            }
        }
        sieges.retain(|s| {
            let stands = w.shut(s.home);
            let goes_on = stands && w.tick - s.last < GIVEN_UP;
            if !goes_on {
                self.see(HOLDS, stands);
            }
            goes_on
        });
    }
}

/// Somebody is breaking into a home.
struct Siege {
    home: usize,
    last: i32,
}

/// Lets a people live for so many days and marks them.
fn sit<P>(mut people: P, tick: fn(&mut P), world: fn(&P) -> &World, days: u64) -> Marks {
    let (mut marks, mut sieges) = (Marks::default(), vec![]);
    for _ in 0..days * DAY as u64 {
        tick(&mut people);
        marks.look(world(&people));
        marks.guard(world(&people), &mut sieges);
    }
    marks.people = world(&people).alive();
    marks.asked[GROWN] = 1.0;
    marks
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
    let land = |k: u64| Population::new(set, seed + k, stock.to_vec(), customs);
    let sit = |k| sit(land(k), Population::tick, |p| &p.world, days);
    (0..islands).into_par_iter().map(sit).collect()
}

/// The same for people who follow the written rules of the planner, all of them, and learn nothing.
pub fn exam_of_rules(parts: u32, (islands, seed): (u64, u64), days: u64) -> Vec<Marks> {
    let set = Settings { w: SIZE, h: SIZE, founders: PEOPLE, parts };
    let land = |k| (World::new(set, seed + k), Planner::new(seed + k, [u32::MAX; 2], 1.0), vec![]);
    let tick = |(world, planner, acts): &mut (World, Planner, Vec<u8>)| {
        planner.decide(world, acts);
        world.step(acts);
    };
    let sit = |k| sit(land(k), tick, |p| &p.0, days);
    (0..islands).into_par_iter().map(sit).collect()
}
