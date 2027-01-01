//! Foragers played by hand-written rules. They show what a skill or a fact is worth to someone who
//! knows how to use it: the same rules are run with that skill and without it.

pub mod hands;
mod household;
mod paths;
mod skills;

use crate::agent::hands::Food;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;
use crate::world::sunlight::brightness;

/// What the rules may use, as bits. The first is learning by tasting which looks of plant do harm.
pub const PLANTS: u32 = 1 << 0;
pub const TOOLMAKING: u32 = 1 << 1;
pub const FIREMAKING: u32 = 1 << 2;
pub const GARDENING: u32 = 1 << 3;
pub const GIVING: u32 = 1 << 4;
pub const ROBBING: u32 = 1 << 5;
pub const HUNTING: u32 = 1 << 6;
pub const HOMEMAKING: u32 = 1 << 7;
pub const SKILLS: [&str; 8] =
    ["plants", "tools", "fire", "farming", "gifts", "fighting", "hunting", "homes"];

/// Biomass per tile walked: with less than this in view, a garden is the better choice.
const SCARCE: f64 = 0.08;

/// What one of them remembers.
#[derive(Clone)]
struct Notes {
    /// How each look of plant has agreed with it, from -1 to 1.
    tastes: [f64; LOOKS],
    water: Option<usize>,
    poison: f64,
    detour: u32,
    way: u8,
}

const NEWBORN: Notes = Notes { tastes: [0.3; LOOKS], water: None, poison: 0.0, detour: 0, way: 1 };

pub struct Planner {
    notes: Vec<Notes>,
    yields: Vec<hands::Yield>,
    rng: Rng,
    /// Skills of some families, and of all others.
    skills: [u32; 2],
    /// Share of the families that are of the first kind.
    share: f64,
    /// Those of whoever is deciding.
    mine: u32,
}

impl Planner {
    pub fn new(seed: u64, skills: [u32; 2], share: f64) -> Self {
        Planner { notes: vec![], yields: vec![], rng: Rng::from_seed(seed ^ 0x5EED), skills, share, mine: 0 }
    }

    /// Is this family of the first kind? Spreads them evenly over the numbers.
    pub fn first(&self, family: i32) -> bool {
        (family as f64 * 0.618_033_988_75).fract() < self.share
    }

    fn knows(&self, skill: u32) -> bool {
        self.mine & skill != 0
    }

    /// One action for every row.
    pub fn decide(&mut self, w: &World, out: &mut Vec<u8>) {
        self.notes.resize(w.agents.len(), NEWBORN);
        out.clear();
        out.resize(w.agents.len(), REST);
        for (i, act) in out.iter_mut().enumerate() {
            if w.agents.born[i] != 0 {
                self.notes[i] = NEWBORN;
            }
            if w.agents.energy[i] > 0.0 {
                self.mine = self.skills[!self.first(w.agents.line[i]) as usize];
                self.learn(w, i);
                *act = self.choose(w, i);
            }
        }
    }

    fn learn(&mut self, w: &World, i: usize) {
        let tastes = self.knows(PLANTS);
        let note = &mut self.notes[i];
        let look = w.agents.ate[i];
        if tastes && (0..LOOKS as i8).contains(&look) {
            let worse = w.agents.poison[i] - note.poison;
            let verdict = (1.0 - 5.0 * worse.max(0.0)).max(-1.0);
            note.tastes[look as usize] += 0.3 * (verdict - note.tastes[look as usize]);
        }
        note.poison = w.agents.poison[i];
        if w.drinks_from(i, w.tile(i)).is_some() {
            note.water = Some(w.tile(i));
        }
    }

    /// What a bite of this food is worth to it, 1 for a harmless plant.
    fn worth(&self, i: usize, food: &Food) -> f64 {
        match food.look {
            MEAT.. => richness(food.look),
            look => self.notes[i].tastes[look as usize],
        }
    }

    fn choose(&mut self, w: &World, i: usize) -> u8 {
        let a = &w.agents;
        let t = w.tile(i);
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        let water = a.water[i] / WATER_FULL;
        if let Some(act) = self.beware(w, i) {
            return act;
        }
        if w.set.has(SLEEPING) && a.tired[i] > 0.6 && !w.swims(t) {
            return SLEEP;
        }
        if water < 0.9 && w.drinks_from(i, t).is_some() {
            return DRINK_UP;
        }
        if water < 0.45 {
            return self.seek_water(w, i);
        }
        if let Some(act) = self.use_food(w, i, full) {
            return act;
        }
        if let Some(act) = self.use_skills(w, i, t, full) {
            return act;
        }
        if a.mate[i] >= 0 {
            let j = a.mate[i] as usize;
            return if w.could_conceive(i) { WOO } else { self.go(w, i, a.x[j], a.y[j]) };
        }
        if let Some(act) = self.keep_house(w, i, t, full) {
            return act;
        }
        if let Some(m) = w.mother_near(i).filter(|_| a.age[i] < ADULT && full < 0.8) {
            let far = w.apart2(i, m);
            if (4.0..100.0).contains(&far) {
                return self.go(w, i, a.x[m], a.y[m]);
            }
        }
        self.gather(w, i, t, full)
    }

    /// With nothing pressing: the garden, the store, sleep, or the best plant in view.
    fn gather(&mut self, w: &World, i: usize, t: usize, full: f64) -> u8 {
        if full > 0.6 && w.growing_warmth(t) > 0.2 && self.tends_garden(w, i, t) {
            return FARM;
        }
        if let Some(act) = self.lay_by(w, i, full) {
            return act;
        }
        let night = brightness(w.tick) == 0.0;
        if full > if night { 0.6 } else { 0.9 } {
            return REST;
        }
        let (score, goal) = self.best_plant(w, i);
        if score < SCARCE && self.tends_garden(w, i, t) {
            return FARM;
        }
        match goal {
            Some(goal) => {
                let (x, y) = w.map.grid.centre(goal);
                self.go(w, i, x, y)
            }
            None => self.wander(w, i),
        }
    }
}
