//! Eating, drinking, carrying, giving and hitting.

use crate::constants::*;
use crate::simulation::World;
use crate::world::pits::knob;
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
    Pit,
    Hands,
}

static BY_FIRE: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("BYFIRE", FIRELIGHT));
static DARK: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("DARK", DARK_HIDES));

/// Only for tests: how fast food is found by day, next to the usual.
static BY_DAY: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("BYDAY", 1.0));

/// Only for tests: how well the youngest find food, and how late in childhood that skill comes.
static YOUNG: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("YOUNG", CHILD_SKILL));
static LEARNS: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| knob("LEARNS", 1.0));

impl World {
    /// The part of plant f that can be eaten.
    #[inline]
    pub fn leaves(&self, f: usize) -> f64 {
        let v = self.plants.biomass[f] - ROOTS;
        if v > WITHERED {
            v
        } else {
            0.0
        }
    }

    /// The nearest food: what grows on tile t, what lies there, or what is in the hands of i.
    #[inline]
    pub fn within_reach(&self, i: usize, t: usize) -> Option<(Source, Food)> {
        let lies = (self.tiles.pile_look[t] >= 0).then(|| self.pile_on(t));
        let f = self.tiles.plant_at[t];
        // A plant doesn't hide the larger heap that lies under it, such as an animal brought down.
        let grows = f >= 0 && self.leaves(f as usize) > lies.map_or(0.0, |food| food.amount);
        if grows {
            let (f, seed) = (f as usize, self.seed_of(f as usize));
            let (look, toxin, bitter) = (seed.look, seed.toxin, seed.bitter);
            return Some((Source::Plant(f), Food { look, amount: self.leaves(f), toxin, bitter }));
        }
        if self.knows_pit(i, t) && self.tiles.pit[t] > lies.map_or(0.0, |food| food.amount) {
            return Some((Source::Pit, self.pit_on(t)));
        }
        if let Some(food) = lies {
            return Some((Source::Pile, food));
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

    pub(super) fn hold(&mut self, i: usize, food: Food) {
        self.agents.held_look[i] = food.look as i8;
        self.agents.held[i] = food.amount;
        self.agents.held_toxin[i] = food.toxin;
        self.agents.held_bitter[i] = food.bitter;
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
            Source::Pit => self.dig_up(i, t, amount),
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

    /// Eats what lies or grows on tile t.
    pub fn eat(&mut self, i: usize, t: usize) {
        if let Some((from, food)) =
            self.within_reach(i, t).filter(|(from, _)| *from != Source::Hands)
        {
            self.eat_from(i, t, from, food);
        }
    }

    /// Eats out of the hand.
    pub fn eat_held(&mut self, i: usize) {
        if let Some(food) = self.in_hands(i) {
            self.eat_from(i, self.tile(i), Source::Hands, food);
        }
    }

    /// How well i gets food out of there, next to a grown-up. Children gather little, by mouth or by
    /// hand, from plants or out of the ground. What others have gathered they eat as well as anyone.
    fn skill(&self, i: usize, from: Source) -> f64 {
        if matches!(from, Source::Pile | Source::Hands) {
            return 1.0;
        }
        let grown = (self.agents.age[i] as f64 / ADULT as f64).min(1.0);
        (*YOUNG + (1.0 - *YOUNG) * grown.powf(*LEARNS)) * self.sees_to_pick(i) * self.vigour(i)
    }

    /// How well i can tell food from the rest in this light, next to full day. A fire beside it helps.
    fn sees_to_pick(&self, i: usize) -> f64 {
        let fire = self.fire_near(self.agents.x[i], self.agents.y[i]);
        let light = if fire { self.light().max(*BY_FIRE) } else { self.light() };
        *BY_DAY * (1.0 - *DARK * (1.0 - (light / FULL_LIGHT).min(1.0)))
    }

    fn eat_from(&mut self, i: usize, t: usize, from: Source, food: Food) {
        let room = GUT * self.agents.mass[i] - self.agents.gut[i];
        if room <= 0.0 {
            return;
        }
        let b = food.amount;
        let skill = self.skill(i, from);
        let bite = (skill * SEARCH_RATE * b / (1.0 + SEARCH_RATE * HANDLING * b)).min(room);
        if let Source::Plant(f) = from {
            self.agents.picked[i] += bite;
            self.agents.crops[i] += if self.plants.care[f] > CARE { bite } else { 0.0 };
        }
        self.remove(i, t, from, bite);
        self.swallow(i, food.portion(bite));
        self.agents.worked[i] = true;
    }

    /// Drinks water for thirst, or else milk. Returns the energy it took.
    pub fn drink(&mut self, i: usize, t: usize) -> f64 {
        let gulp = DRINK.min(WATER_FULL - self.agents.water[i]);
        let thirsty = self.agents.water[i] < 0.95 * WATER_FULL;
        let pool = self.drinks_from(i, t);
        if !(thirsty && (pool.is_some() || self.agents.pail[i] > 0.0)) && self.milch(i).is_some() {
            return self.milk(i);
        }
        match pool {
            Some(pool) if gulp > 0.0 => {
                self.agents.water[i] += gulp;
                self.draw(pool, gulp);
                self.agents.worked[i] = true;
            }
            Some(_) => {}
            None => self.sip(i),
        }
        0.0
    }

    /// Could i take some of the food that is in its reach?
    pub fn takes_food(&self, i: usize, food: Option<(Source, Food)>) -> bool {
        let holds = self.agents.held_look[i];
        food.is_some_and(|(from, food)| {
            from != Source::Hands
                && (holds < 0 || holds == food.look as i8)
                && self.agents.held[i] < self.arms_full(i)
        })
    }

    /// Is there anything else to take here?
    pub fn takes_else(&self, i: usize, t: usize) -> bool {
        self.finds_arms(i, t).is_some()
            || self.can_dip(i, t)
            || self.finds_dung(i, t)
            || self.finds_shoot(i, t)
            || self.could_sneak(i)
    }

    /// Takes food into the hands, or else weapons, water into its bucket, dung, or a shoot.
    /// Returns the energy it took.
    pub fn take_up(&mut self, i: usize, t: usize) -> f64 {
        if self.takes_food(i, self.within_reach(i, t)) {
            self.take(i, t);
            0.0
        } else if self.finds_arms(i, t).is_some() {
            self.take_arms(i, t);
            0.0
        } else if self.can_dip(i, t) {
            self.dip(i, t)
        } else if self.finds_dung(i, t) {
            self.gather_dung(i, t)
        } else if self.finds_shoot(i, t) {
            self.pull_shoot(i, t)
        } else {
            self.sneak(i);
            0.0
        }
    }

    pub fn take(&mut self, i: usize, t: usize) {
        let Some((from, food)) = self.within_reach(i, t) else { return };
        let room = (self.arms_full(i) - self.agents.held[i]).max(0.0);
        let holds = self.agents.held_look[i];
        if from == Source::Hands || room <= 0.0 || (holds >= 0 && holds != food.look as i8) {
            return;
        }
        // Picking goes by the handful. What lies in a heap is gathered up in one go.
        let most = match from {
            Source::Pile => food.amount,
            Source::Pit => (DIGS * self.skill(i, from)).min(food.amount),
            _ => (HANDFUL * self.skill(i, from)).min(food.amount),
        };
        let some = food.portion(most.min(room));
        self.remove(i, t, from, some.amount);
        self.hold(i, self.in_hands(i).map_or(some, |held| held.with(some)));
        self.agents.worked[i] = true;
    }

    pub fn drop_held(&mut self, i: usize) {
        let t = self.tile(i);
        self.tiles.dung[t] += std::mem::take(&mut self.agents.dung[i]);
        if let Some(food) = self.in_hands(i) {
            self.lay(self.tile(i), food);
            self.agents.held[i] = 0.0;
            self.agents.held_look[i] = -1;
        }
    }

    /// Notes it when i helps itself to a store that is not its own.
    fn watch_store(&mut self, i: usize, t: usize) {
        if let Some(h) = self.home_on(t).filter(|&h| !self.belongs(i, h)) {
            self.note(Kind::Stole, self.agents.uid[i], self.homes.owner[h], t);
        }
    }
}
