//! Foragers played by hand-written rules. They show what a skill or a fact is worth to someone who knows how
//! to use it: the same rules are run with that skill and without it.

use crate::agent::hands::{Food, Source};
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
pub const SKILLS: [&str; 8] = ["plants", "tools", "fire", "farming", "gifts", "fighting", "hunting", "homes"];

/// Biomass per tile walked: with less than this in view, a garden is the better choice.
const SCARCE: f64 = 0.08;

/// C below comfort that send one home for the night.
const HARSH: f64 = 8.0;
/// Tiles from which it still goes home.
const NEAR_HOME: f64 = 12.0;
/// Biomass that is enough for a winter.
const LARDER: f64 = 10.0;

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
        Planner { notes: vec![], rng: Rng::from_seed(seed ^ 0x5EED), skills, share, mine: 0 }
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
        if w.can_drink(w.tile(i)) {
            note.water = Some(w.tile(i));
        }
    }

    /// What a bite of this food is worth to it, 1 for a harmless plant.
    fn worth(&self, i: usize, food: &Food) -> f64 {
        match food.look {
            MEAT => MEAT_ENERGY,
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
        if water < 0.9 && w.can_drink(t) {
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
            return if w.apart2(i, j) < 1.0 { REST } else { self.go(w, i, a.x[j], a.y[j]) };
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

    /// Runs from a hunter that is close, unless there is safety in company.
    fn beware(&mut self, w: &World, i: usize) -> Option<u8> {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (10.0, None);
        for b in 0..w.animals.len() {
            let (ex, ey) = (w.animals.x[b] - x, w.animals.y[b] - y);
            let d2 = ex * ex + ey * ey;
            if w.animals.food[b] > 0.0 && w.animals.kind[b] != GRAZER && d2 < best.0 {
                best = (d2, Some((ex, ey)));
            }
        }
        let (ex, ey) = best.1?;
        if w.safe(i) {
            return None;
        }
        Some(self.go(w, i, x - ex, y - ey))
    }

    fn use_food(&self, w: &World, i: usize, full: f64) -> Option<u8> {
        let (from, food) = w.within_reach(i, w.tile(i))?;
        let good = self.worth(i, &food) > 0.2;
        let room = w.agents.gut[i] < 0.8 * GUT * w.agents.mass[i];
        let night = brightness(w.tick) < 0.2;
        let stored = from == Source::Pile && w.home_on(w.tile(i)).is_some_and(|h| w.belongs(i, h));
        let saves = self.knows(GIVING) || (self.knows(FIREMAKING) && !night);
        let keeps = from == Source::Hands && saves && full > 0.4 || stored && full > 0.6;
        if good && room && full < 1.0 && !keeps {
            return Some(EAT);
        }
        let holds = w.agents.held_look[i];
        let fits = holds < 0 || holds == food.look as i8;
        let light = w.agents.held[i] < 0.9 * HANDS * w.agents.mass[i];
        (good && from != Source::Hands && !stored && fits && light).then_some(TAKE)
    }

    fn use_skills(&mut self, w: &World, i: usize, t: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        let can = w.possible(i);
        let may = |act: u8| can[act as usize];
        let busy = a.last_action[i] == MAKE && a.tool[i] < 0.95;
        if self.knows(TOOLMAKING) && may(MAKE) && (a.tool[i] < 0.4 || busy) {
            return Some(MAKE);
        }
        let night = brightness(w.tick) < 0.2;
        let cold = w.air(t, w.light()) < w.critical(i) - 2.0;
        if self.knows(FIREMAKING) && full > 0.5 && (night || cold) {
            let low = w.tiles.fire[t] > 0 && w.tiles.fire[t] < FUEL / 2;
            if may(KINDLE) && (low || !w.fire_near(a.x[i], a.y[i])) {
                return Some(KINDLE);
            }
        }
        if self.knows(HUNTING) && full < 0.9 {
            if let Some(act) = self.stalk(w, i) {
                return Some(act);
            }
        }
        if self.knows(GIVING) && a.held[i] > 0.0 && full > 0.3 {
            if let Some(j) = self.hungry_child(w, i, full - 0.15) {
                let there = w.neediest(i) == Some(j);
                return Some(if there && may(GIVE) { GIVE } else { self.go(w, i, a.x[j], a.y[j]) });
            }
        }
        if self.knows(ROBBING) && full < 0.4 && a.hurt[i] < 0.4 && w.neighbour(i).is_none() {
            let rich = |h: &usize| w.tiles.pile[w.homes.tile[*h] as usize] > 0.3;
            if w.strange_home(i).filter(rich).is_some() {
                return Some(HIT);
            }
        }
        if let Some(j) = w.neighbour(i) {
            let stronger = a.mass[i] * (1.0 + a.tool[i]) > a.mass[j] * (1.0 + a.tool[j]);
            let kin = a.line[i] == a.line[j];
            let store = w.tiles.home[w.tile(j)] >= 0 && w.tiles.pile[w.tile(j)] > 0.3;
            let greedy = !kin && full < 0.6 && (a.held[j] > 0.2 || store) && a.hurt[i] < 0.4;
            if self.knows(ROBBING) && greedy && stronger {
                return Some(HIT);
            }
        }
        None
    }

    /// Runs a grazer down: it is faster, but tires sooner.
    fn stalk(&mut self, w: &World, i: usize) -> Option<u8> {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (if w.agents.tool[i] > 0.3 { 36.0 } else { 4.0 }, None);
        for b in 0..w.animals.len() {
            let (ex, ey) = (w.animals.x[b] - x, w.animals.y[b] - y);
            let d2 = ex * ex + ey * ey;
            if w.animals.food[b] > 0.0 && w.animals.kind[b] == GRAZER && d2 < best.0 {
                best = (d2, Some(b));
            }
        }
        let b = best.1?;
        if best.0 < REACH * REACH {
            return Some(HIT);
        }
        Some(self.go(w, i, w.animals.x[b], w.animals.y[b]))
    }

    /// Builds where there is wood, and water in sight but not at the door. Fills the store when full, and is home at
    /// night, in the cold and when hungry with food at home.
    fn keep_house(&mut self, w: &World, i: usize, t: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        if !self.knows(HOMEMAKING) || a.age[i] < ADULT / 2 {
            return None;
        }
        let cold = w.air(t, w.light()) < w.critical(i) - HARSH;
        let harsh = cold && brightness(w.tick) < 0.2 || w.weather[0] > 0;
        let home = usize::try_from(a.home[i]).ok().filter(|&h| w.roof(h) > 0.0);
        let Some(home) = home else {
            let spot = w.wood_near(t) && !w.can_drink(t) && self.sees_water(w, i);
            return (full > 0.6 && a.age[i] >= ADULT && spot && w.can_build(i, t)).then_some(BUILD);
        };
        let (x, y) = w.map.grid.centre(home);
        let far = ((x - a.x[i]).powi(2) + (y - a.y[i]).powi(2)).sqrt();
        if t == home {
            let spare = a.held[i] > 0.0 && full > 0.7 && w.may_store(i, t);
            let weak = w.roof(t) < 0.9 * HOUSE && full > 0.5 && w.can_build(i, t);
            let stay = harsh && full > 0.3;
            return if spare { Some(GIVE) } else if weak { Some(BUILD) } else { stay.then_some(REST) };
        }
        let laden = a.held[i] > 0.6 * HANDS * a.mass[i] && full > 0.7;
        let mend = w.roof(home) < 1.5 && full > 0.6;
        let supper = full < 0.5 && w.tiles.pile[home] > 0.2;
        let worth_it = far < NEAR_HOME && (harsh && full > 0.3 || laden || mend || supper);
        worth_it.then(|| self.go(w, i, x, y))
    }

    /// Gathers for the winter while there is plenty.
    fn lay_by(&mut self, w: &World, i: usize, full: f64) -> Option<u8> {
        let (a, t) = (&w.agents, w.tile(i));
        let home = usize::try_from(a.home[i]).ok().filter(|&h| w.roof(h) > 0.0)?;
        let (x, y) = w.map.grid.centre(home);
        let near = (x - a.x[i]).powi(2) + (y - a.y[i]).powi(2) < 200.0;
        let of_year = (w.tick % YEAR) as f64 / YEAR as f64;
        let season = (0.25..0.6).contains(&of_year) && brightness(w.tick) > 0.2;
        if !self.knows(HOMEMAKING) || !near || !season || full < 0.6 || w.tiles.pile[home] > LARDER {
            return None;
        }
        let (score, goal) = self.best_plant(w, i);
        let (gx, gy) = w.map.grid.centre(goal.filter(|_| score > SCARCE)?);
        Some(self.go(w, i, gx, gy))
    }

    fn sees_water(&self, w: &World, i: usize) -> bool {
        let mut found = false;
        w.each_in_view(w.tile(i), |t| found |= w.tiles.wet[t]);
        found
    }

    fn hungry_child(&self, w: &World, i: usize, limit: f64) -> Option<usize> {
        let a = &w.agents;
        let mut best = (25.0, None);
        w.each_near(i, 5.0, |j| {
            let mine = a.mother[j] == a.uid[i] || a.father[j] == a.uid[i];
            let needy = a.age[j] < ADULT && a.energy[j] + a.broth[j] < limit.min(0.7) * a.cap[j];
            if mine && needy && w.apart2(i, j) < best.0 {
                best = (w.apart2(i, j), Some(j));
            }
        });
        best.1
    }

    fn tends_garden(&self, w: &World, i: usize, t: usize) -> bool {
        let f = w.tiles.plant_at[t];
        let grows = f >= 0 && w.plants.biomass[f as usize] < 0.6 * (1.0 + w.plants.care[f as usize]) && w.tiles.rich[t] > 0.4;
        let food = w.within_reach(i, t).map(|(_, food)| food);
        let good = food.is_none_or(|food| food.look != MEAT && self.worth(i, &food) > 0.2);
        let useful = self.knows(GARDENING) && w.growing_warmth(t) > 0.15 && good && (f < 0 || grows);
        useful && w.possible(i)[FARM as usize]
    }

    /// The tile in view with the most to eat for the way there.
    fn best_plant(&self, w: &World, i: usize) -> (f64, Option<usize>) {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let reach = w.sight();
        let mut best = (0.0, None);
        w.each_in_view(w.tile(i), |t| {
            let food = match w.tiles.plant_at[t] {
                f if f >= 0 => {
                    let (f, seed) = (f as usize, w.seed_of(f as usize));
                    let (look, toxin, bitter) = (seed.look, seed.toxin, seed.bitter);
                    Food { look, amount: w.leaves(f), toxin, bitter }
                }
                _ if w.tiles.pile_look[t] >= 0 => w.pile_on(t),
                _ => return,
            };
            let (tx, ty) = w.map.grid.centre(t);
            let far = ((tx - x) * (tx - x) + (ty - y) * (ty - y)).sqrt();
            let worth = self.worth(i, &food);
            let score = worth * food.amount / (2.0 + far);
            if far <= reach && worth > 0.2 && food.amount > 0.1 && score > best.0 {
                best = (score, Some(t));
            }
        });
        best
    }

    fn seek_water(&mut self, w: &World, i: usize) -> u8 {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (f64::MAX, None);
        w.each_in_view(w.tile(i), |t| {
            let (tx, ty) = w.map.grid.centre(t);
            let d2 = (tx - x) * (tx - x) + (ty - y) * (ty - y);
            if w.tiles.wet[t] && d2 < best.0 {
                best = (d2, Some(t));
            }
        });
        if self.notes[i].water == Some(w.tile(i)) {
            self.notes[i].water = None; // it has run dry
        }
        match best.1.or(self.notes[i].water) {
            Some(goal) => {
                let (gx, gy) = w.map.grid.centre(goal);
                self.go(w, i, gx, gy)
            }
            None => self.wander(w, i),
        }
    }

    /// Steps towards a point, and after running into something goes round it for a while.
    fn go(&mut self, w: &World, i: usize, x: f64, y: f64) -> u8 {
        if w.agents.blocked[i] && self.notes[i].detour == 0 {
            self.notes[i].detour = 14;
        }
        if self.notes[i].detour > 0 {
            self.notes[i].detour -= 1;
            return self.wander(w, i);
        }
        crate::agent::senses::direction(x - w.agents.x[i], y - w.agents.y[i]) as u8
    }

    fn wander(&mut self, w: &World, i: usize) -> u8 {
        let (x, y) = (w.agents.x[i] as i32, w.agents.y[i] as i32);
        let open = |way: u8| {
            let (nx, ny) = (x + STEP_X[way as usize], y + STEP_Y[way as usize]);
            w.map.passable(x, y, nx, ny)
                && w.map.kind[ny as usize * w.set.w + nx as usize] > FRESH
        };
        let mut way = self.notes[i].way;
        for _ in 0..8 {
            if open(way) && !w.agents.blocked[i] && self.rng.unit() > 0.02 {
                break;
            }
            way = 1 + self.rng.below(8) as u8;
            if open(way) {
                break;
            }
        }
        self.notes[i].way = way;
        way
    }
}
