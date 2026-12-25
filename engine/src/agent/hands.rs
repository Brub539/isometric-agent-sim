//! Eating, drinking, carrying, giving and hitting.

use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

/// Food of one look, wherever it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Food {
    pub look: u8,
    pub amount: f64,
    pub toxin: f64,
    pub bitter: f64,
}

impl Food {
    pub fn portion(self, amount: f64) -> Food {
        Food { amount, ..self }
    }

    /// Both together. It goes by the look of the first.
    pub fn with(self, o: Food) -> Food {
        let amount = self.amount + o.amount;
        let blend = |a: f64, b: f64| (a * self.amount + b * o.amount) / amount;
        let (toxin, bitter) = (blend(self.toxin, o.toxin), blend(self.bitter, o.bitter));
        Food { look: self.look, amount, toxin, bitter }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Plant(usize),
    Pile,
    Hands,
}

impl World {
    /// The part of plant f that can be eaten.
    #[inline]
    pub fn leaves(&self, f: usize) -> f64 {
        let v = self.plants.biomass[f] - ROOTS;
        if v > WITHERED { v } else { 0.0 }
    }

    /// The nearest food: what grows on tile t, what lies there, or what is in the hands of i.
    #[inline]
    pub fn within_reach(&self, i: usize, t: usize) -> Option<(Source, Food)> {
        let f = self.tiles.plant_at[t];
        if f >= 0 && self.leaves(f as usize) > 0.0 {
            let (f, seed) = (f as usize, self.seed_of(f as usize));
            let (look, toxin, bitter) = (seed.look, seed.toxin, seed.bitter);
            return Some((Source::Plant(f), Food { look, amount: self.leaves(f), toxin, bitter }));
        }
        if self.tiles.pile_look[t] >= 0 {
            return Some((Source::Pile, self.pile_on(t)));
        }
        self.in_hands(i).map(|food| (Source::Hands, food))
    }

    pub fn in_hands(&self, i: usize) -> Option<Food> {
        (self.agents.held[i] > 0.0).then(|| Food {
            look: self.agents.held_look[i] as u8,
            amount: self.agents.held[i],
            toxin: self.agents.held_toxin[i],
            bitter: self.agents.held_bitter[i],
        })
    }

    fn hold(&mut self, i: usize, food: Food) {
        self.agents.held_look[i] = food.look as i8;
        self.agents.held[i] = food.amount;
        self.agents.held_toxin[i] = food.toxin;
        self.agents.held_bitter[i] = food.bitter;
    }

    /// Puts some harmless food into the hands of i: a share of what they can carry.
    pub fn fill_hands(&mut self, i: usize, share: f64) {
        let look = (0..self.plants.len()).find(|&f| self.plants.biomass[f] > 0.0 && self.plants.toxin[f] < 0.1);
        if let Some(f) = look {
            let amount = share * HANDS * self.agents.mass[i];
            let seed = self.seed_of(f);
            self.hold(i, Food { look: seed.look, amount, toxin: seed.toxin, bitter: seed.bitter });
        }
    }

    pub fn use_held(&mut self, i: usize, amount: f64) {
        self.agents.held[i] -= amount;
        if self.agents.held[i] < WITHERED {
            self.agents.held[i] = 0.0;
            self.agents.held_look[i] = -1;
        }
    }

    fn remove(&mut self, i: usize, t: usize, from: Source, amount: f64) {
        match from {
            Source::Plant(f) => {
                self.plants.biomass[f] -= amount;
                self.mark(t);
            }
            Source::Pile => {
                self.watch_store(i, t);
                self.shrink_pile(t, amount);
            }
            Source::Hands => self.use_held(i, amount),
        }
    }

    /// Food goes down the throat of i. A tool opens plants, and a fire nearby cooks everything.
    pub fn swallow(&mut self, i: usize, food: Food) {
        let cooked = self.set.has(FIRE) && self.fire_near(self.agents.x[i], self.agents.y[i]);
        let mut worth = if food.look == MEAT { MEAT_ENERGY } else { 1.0 };
        if food.look != MEAT && self.agents.tool[i] > 0.0 {
            worth *= 1.0 + TOOL_FOOD * self.agents.tool[i];
            self.agents.tool[i] = (self.agents.tool[i] - TOOL_WEAR).max(0.0);
        }
        let mut toxin = food.toxin * food.toxin * TOXICITY;
        if cooked {
            worth *= 1.0 + COOKED;
            toxin *= 1.0 - COOKED_SAFER;
        }
        self.agents.gut[i] += food.amount;
        self.agents.broth[i] += food.amount * PLANT_ENERGY * worth;
        self.agents.poison[i] += food.amount * toxin * (1.0 - DETOX * self.agents.genes[i][DIET]);
        self.agents.bitter[i] = food.bitter;
        self.agents.sweet[i] = 0.5 * worth;
        self.agents.ate[i] = food.look as i8;
    }

    pub fn eat(&mut self, i: usize, t: usize) {
        let Some((from, food)) = self.within_reach(i, t) else { return };
        let room = GUT * self.agents.mass[i] - self.agents.gut[i];
        if room <= 0.0 {
            return;
        }
        let b = food.amount;
        let grown = (self.agents.age[i] as f64 / ADULT as f64).min(1.0);
        let gathers = matches!(from, Source::Plant(_));
        let skill = if gathers { CHILD_SKILL + (1.0 - CHILD_SKILL) * grown } else { 1.0 };
        let bite = (skill * SEARCH_RATE * b / (1.0 + SEARCH_RATE * HANDLING * b)).min(room);
        if let Source::Plant(f) = from {
            self.agents.picked[i] += bite;
            self.agents.crops[i] += if self.plants.care[f] > CARE { bite } else { 0.0 };
        }
        self.remove(i, t, from, bite);
        self.swallow(i, food.portion(bite));
        self.agents.worked[i] = true;
    }

    /// Fresh water here or on one of the four sides.
    pub fn can_drink(&self, t: usize) -> bool {
        let mut found = self.tiles.wet[t];
        self.map.grid.sides(t, |n| found |= self.tiles.wet[n]);
        found
    }

    pub fn drink(&mut self, i: usize, t: usize) {
        if self.can_drink(t) && self.agents.water[i] < WATER_FULL {
            self.agents.water[i] = (self.agents.water[i] + DRINK).min(WATER_FULL);
            self.agents.worked[i] = true;
        }
    }

    pub fn take(&mut self, i: usize, t: usize) {
        let Some((from, food)) = self.within_reach(i, t) else { return };
        let room = HANDS * self.agents.mass[i] - self.agents.held[i];
        let holds = self.agents.held_look[i];
        if from == Source::Hands || room <= 0.0 || (holds >= 0 && holds != food.look as i8) {
            return;
        }
        let some = food.portion(HANDFUL.min(food.amount).min(room));
        self.remove(i, t, from, some.amount);
        self.hold(i, self.in_hands(i).map_or(some, |held| held.with(some)));
        self.agents.worked[i] = true;
    }

    pub fn drop_held(&mut self, i: usize) {
        if let Some(food) = self.in_hands(i) {
            self.lay(self.tile(i), food);
            self.agents.held[i] = 0.0;
            self.agents.held_look[i] = -1;
        }
    }

    /// The nearest other forager within a hand's reach.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(f64, usize)> = None;
        self.crowd.each(self.agents.x[i], self.agents.y[i], REACH, |j| {
            let d2 = self.apart2(i, j);
            let closer = d2 < REACH * REACH && found.is_none_or(|best| (d2, j) < best);
            if j != i && self.agents.energy[j] > 0.0 && closer {
                found = Some((d2, j));
            }
        });
        found.map(|(_, j)| j)
    }

    /// Is i at home, where it can put food by?
    pub fn may_store(&self, i: usize, t: usize) -> bool {
        self.home_on(t).is_some_and(|h| self.belongs(i, h))
    }

    /// Puts a handful by for later.
    fn store(&mut self, i: usize, food: Food) {
        let t = self.tile(i);
        if self.may_store(i, t) {
            let amount = HANDFUL.min(food.amount);
            self.use_held(i, amount);
            self.lay(t, food.portion(amount));
            self.agents.worked[i] = true;
        }
    }

    /// Notes it when i helps itself to a store that is not its own.
    fn watch_store(&mut self, i: usize, t: usize) {
        if let Some(h) = self.home_on(t).filter(|&h| !self.belongs(i, h)) {
            self.note(Kind::Stole, self.agents.uid[i], self.homes.owner[h], t);
        }
    }

    /// Whom a gift of i would go to: the hungriest of its family within reach, or else whoever is nearest. At home
    /// nobody who is half full counts, because there is the store.
    pub fn neediest(&self, i: usize) -> Option<usize> {
        if !self.set.has(GIFTS) {
            return None;
        }
        let a = &self.agents;
        let full = |j: usize| (a.energy[j] + a.broth[j]) / a.cap[j];
        let enough = if self.may_store(i, self.tile(i)) { 0.5 } else { f64::MAX };
        let takes = |j: usize| full(j) < enough && a.gut[j] < GUT * a.mass[j];
        let mut found: Option<(f64, usize)> = None;
        self.each_near(i, REACH, |j| {
            let family = a.line[j] == a.line[i] || a.father[j] == a.uid[i];
            if family && takes(j) && found.is_none_or(|best| (full(j), j) < best) {
                found = Some((full(j), j));
            }
        });
        found.map(|(_, j)| j).or_else(|| self.neighbour(i).filter(|&j| takes(j)))
    }

    /// Gives a handful to someone, or puts it by at home when nobody there is hungry.
    pub fn give(&mut self, i: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let Some(j) = self.neediest(i) else {
            return self.store(i, food);
        };
        let room = GUT * self.agents.mass[j] - self.agents.gut[j];
        let amount = HANDFUL.min(food.amount).min(room);
        self.note(Kind::Gave, self.agents.uid[i], self.agents.uid[j], self.tile(i));
        self.use_held(i, amount);
        self.swallow(j, food.portion(amount));
        self.agents.helped[j] = self.agents.uid[i];
        self.agents.gifts[i] += amount;
        self.agents.worked[i] = true;
    }

    pub fn wild_neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(f64, usize)> = None;
        for a in 0..self.animals.len() {
            let ex = self.animals.x[a] - self.agents.x[i];
            let ey = self.animals.y[a] - self.agents.y[i];
            let d2 = ex * ex + ey * ey;
            let closer = d2 < REACH * REACH && found.is_none_or(|best| (d2, a) < best);
            if closer && self.animals.food[a] > 0.0 {
                found = Some((d2, a));
            }
        }
        found.map(|(_, a)| a)
    }

    /// Forager i snatches what j holds, if its own hands are free. The rest falls to the ground.
    fn rob(&mut self, i: usize, j: usize) {
        let Some(food) = self.in_hands(j) else { return };
        let free = self.in_hands(i).is_none();
        let some = food.amount.min(HANDS * self.agents.mass[i]);
        if free {
            self.hold(i, food.portion(some));
            self.note(Kind::Robbed, self.agents.uid[i], self.agents.uid[j], self.tile(i));
            self.use_held(j, some);
        }
        self.drop_held(j);
    }

    /// Strikes the nearest animal, or failing that the nearest forager, who loses what it holds and
    /// strikes back. Returns the energy it took.
    pub fn hit(&mut self, i: usize) -> f64 {
        let strength = |w: &World, j: usize| {
            let tool = if w.set.has(TOOLS) { 1.0 + TOOL_BLOW * w.agents.tool[j] } else { 1.0 };
            w.agents.mass[j] * (1.0 - 0.5 * w.agents.tired[j]) * tool
        };
        let power = strength(self, i);
        if let Some(a) = self.wild_neighbour(i) {
            self.strike_animal(a, power);
        } else if let Some(j) = self.neighbour(i).filter(|_| self.set.has(FIGHTING)) {
            self.agents.hurt[i] += STRUCK_BACK * BLOW * strength(self, j);
            self.agents.hurt[j] += BLOW * power;
            self.agents.harmed[j] = self.agents.uid[i];
            self.note(Kind::Struck, self.agents.uid[i], self.agents.uid[j], self.tile(j));
            self.rob(i, j);
            if self.agents.hurt[j] >= 1.0 {
                self.die(j, FOUGHT);
            } else {
                self.drive_out(i, j);
            }
        } else if let Some(h) = self.strange_home(i).filter(|_| self.set.has(FIGHTING)) {
            self.batter(i, h, power);
        } else {
            return 0.0;
        }
        self.agents.tool[i] = (self.agents.tool[i] - TOOL_WEAR).max(0.0);
        self.agents.worked[i] = true;
        STRIKE_COST
    }

    fn strike_animal(&mut self, a: usize, power: f64) {
        let kind = self.animals.kind[a] as usize;
        self.animals.hurt[a] += STRIKE * power;
        if self.animals.hurt[a] >= TOUGH[kind] {
            self.animals.food[a] = 0.0;
            let meat = Food { look: MEAT, amount: MEAT_ON[kind], toxin: 0.0, bitter: 0.0 };
            self.lay(self.animal_tile(a), meat);
        }
    }
}
