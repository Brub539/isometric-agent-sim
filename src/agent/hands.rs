//! Eating, drinking, carrying, giving and hitting.

use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::{Right, Whose};
use crate::world::Kind;

/// Food of one look, wherever it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Food {
    pub look: u8,
    pub amount: f64,
    pub toxin: f64,
    pub bitter: f64,
    /// How much of what makes ill is in it, from 0 to 1: it grew on fouled ground, or came from a sick animal.
    /// The share of it that is dry grain, which keeps.
    pub foul: f64,
    pub dry: f64,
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
        Food { look: self.look, amount, toxin, bitter, dry: blend(self.dry, o.dry), foul: blend(self.foul, o.foul) }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Plant(usize),
    Pile,
    Pit,
    Hands,
}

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
        // In the dark nobody can pick anything, and what grows here doesn't hide what lies here.
        let sees = self.sees_to_pick() > 0.0;
        let f = if sees { self.tiles.plant_at[t] } else { -1 };
        // A plant doesn't hide the larger heap that lies under it, such as an animal brought down.
        let grows = f >= 0 && self.food_on(f as usize) > lies.map_or(0.0, |food| food.amount);
        if grows {
            let (f, seed) = (f as usize, self.seed_of(f as usize));
            let (look, toxin, bitter) = (seed.look, seed.toxin, seed.bitter);
            return Some((Source::Plant(f), Food { look, amount: self.food_on(f), toxin, bitter, dry: self.grain_share(f), foul: self.tiles.foul[t] }));
        }
        if sees && self.knows_pit(i, t) && self.tiles.pit[t] > lies.map_or(0.0, |food| food.amount)
        {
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
            foul: self.agents.held_foul[i],
            dry: self.agents.held_dry[i],
        })
    }

    pub fn hold(&mut self, i: usize, food: Food) {
        self.agents.held_look[i] = food.look as i8;
        self.agents.held[i] = food.amount;
        self.agents.held_toxin[i] = food.toxin;
        self.agents.held_bitter[i] = food.bitter;
        self.agents.held_foul[i] = food.foul;
        self.agents.held_dry[i] = food.dry;
    }

    pub fn use_held(&mut self, i: usize, amount: f64) {
        self.agents.held[i] -= amount;
        if self.agents.held[i] < WITHERED {
            self.agents.held[i] = 0.0;
            self.agents.held_look[i] = -1;
            self.agents.held_whose[i] = 0;
            self.agents.held_dry[i] = 0.0;
        }
    }

    pub(super) fn remove(&mut self, i: usize, t: usize, from: Source, amount: f64) {
        match from {
            Source::Plant(f) => {
                self.pick(f, amount);
                self.mark(t);
            }
            Source::Pile => {
                self.watch_store(i, t);
                match self.at_store(i) {
                    Some(v) => {
                        if amount > self.allowance(i, v) + 1e-9 {
                            self.catch_thief(i, t, self.whose_heap(t));
                        }
                        self.draw_from_store(i, v, amount);
                    }
                    None => self.watch_goods(i, t, self.whose_heap(t)),
                }
                self.shrink_pile(t, amount);
            }
            Source::Pit => self.dig_up(i, t, amount),
            Source::Hands => self.use_held(i, amount),
        }
    }

    /// Food goes down the throat of i. A tool opens plants, and a fire nearby cooks what somebody brought
    /// to it, but not what one eats off the ground.
    pub fn swallow(&mut self, i: usize, food: Food, brought: bool) {
        // What grows around the home of somebody with a pot is not eaten raw either.
        let pot = self.pot_for(i);
        let fire = brought && self.set.has(FIRE) && self.fire_near(self.agents.x[i], self.agents.y[i]);
        self.swallow_cooked(i, food, fire, pot);
    }

    /// The same, for food that has been over a fire or in the pot of a home.
    pub(crate) fn swallow_cooked(&mut self, i: usize, food: Food, fire: bool, pot: Option<(usize, f64)>) {
        let cooked = fire || pot.is_some();
        let mut worth = richness(food.look);
        if self.agents.tool[i] > 0.0 {
            worth *= 1.0 + TOOL_FOOD * self.edge(i);
            self.blunt(i, TOOL_WEAR);
        }
        let mut toxin = food.toxin * food.toxin * TOXICITY;
        if cooked {
            worth *= 1.0 + COOKED;
            toxin *= 1.0 - pot.map_or(COOKED_SAFER, |p| p.1);
        }
        if let Some((h, _)) = pot.filter(|_| !fire) {
            self.homes.wood[h] = (self.homes.wood[h] - KETTLE_BURNS * food.amount).max(0.0);
        }
        if food.foul > 0.0 {
            self.eat_foul(i, food, cooked);
        }
        if self.dungs {
            let bound = HARVEST_NUTRIENT * (1.0 - food.dry + food.dry / CROP_FOOD / self.yields);
            self.agents.waste[i] += PEOPLE_GIVE * bound * food.amount;
        }
        self.ledger[5] += food.amount;
        self.ledger[6] += food.amount * food.dry;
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
            self.edible(i, t)
        {
            self.eat_from(i, t, from, food);
        }
    }

    /// Eats out of the hand, or else out of the pack.
    pub fn eat_held(&mut self, i: usize) {
        match self.in_hands(i).filter(|_| self.may_eat_held(i)) {
            Some(food) => self.eat_from(i, self.tile(i), Source::Hands, food),
            None => self.eat_packed(i),
        }
    }

    /// How well i gets food out of there, next to a grown-up. Children gather little, by mouth or by
    /// hand, from plants or out of the ground. What others have gathered they eat as well as anyone.
    pub(super) fn skill(&self, i: usize, from: Source) -> f64 {
        if matches!(from, Source::Pile | Source::Hands) {
            return 1.0;
        }
        let grown = (self.agents.age[i] as f64 / ADULT as f64).min(1.0);
        // From five on children find a good part of their own food [real: up to half among the Hadza].
        let skill = CHILD_SKILL + (1.0 - CHILD_SKILL) * grown * grown;
        skill * self.sees_to_pick() * self.vigour(i) * self.on_own_ground(i, KNOWS_GROUND)
    }

    /// How well i can tell food from the rest in this light, next to full day. The glow of a fire is not enough for that.
    fn sees_to_pick(&self) -> f64 {
        1.0 - DARK_HIDES * (1.0 - (self.light() / FULL_LIGHT).min(1.0))
    }

    fn eat_from(&mut self, i: usize, t: usize, from: Source, food: Food) {
        let room = GUT * self.agents.mass[i] - self.agents.gut[i];
        if room <= 0.0 {
            return;
        }
        let b = food.amount;
        let skill = self.skill(i, from);
        let bite = (skill * SEARCH_RATE * b / (1.0 + SEARCH_RATE * HANDLING * b)).min(room);
        let bite = self.fair_share(i, from, bite);
        if let Source::Plant(f) = from {
            self.agents.picked[i] += bite;
            self.take_growth(i, t);
            self.agents.crops[i] += if self.plants.care[f] > CARE { bite } else { 0.0 };
        }
        self.ledger[match from { Source::Plant(_) => 7, Source::Hands => 8, _ => 9 }] += bite * food.dry;
        match from {
            Source::Plant(f) if food.dry == 0.0 => {
                self.pick_leaves(f, bite);
                self.mark(t);
            }
            _ => self.remove(i, t, from, bite),
        }
        self.swallow(i, food.portion(bite), matches!(from, Source::Pile | Source::Hands));
        self.agents.worked[i] = true;
    }

    /// Drinks water for thirst, or else milk. Returns the energy it took.
    pub fn drink(&mut self, i: usize, t: usize) -> f64 {
        let gulp = DRINK.min(WATER_FULL - self.agents.water[i]);
        let thirsty = self.agents.water[i] < 0.95 * WATER_FULL;
        let pool = self.drinks_from(i, t);
        if !(thirsty && (pool.is_some() || self.agents.pail[i] > 0.0 || self.stands_water(i).is_some())) && self.milch(i).is_some() {
            return self.milk(i);
        }
        match pool {
            Some(pool) if gulp > 0.0 => {
                self.agents.water[i] += gulp;
                let skin = self.fill_skin(i);
                self.draw(pool, gulp + skin);
                self.agents.worked[i] = true;
            }
            Some(_) => {}
            None => match self.stands_water(i).filter(|_| self.agents.pail[i] <= 0.0) {
                Some(k) => self.sip_from(i, k),
                None if self.agents.pail[i] <= 0.0 => self.sip_skin(i),
                None => self.sip(i),
            },
        }
        0.0
    }

    /// Can i hold this together with what is in its hands already? Food of one look, or grain of any.
    pub fn goes_with(&self, i: usize, food: Food) -> bool {
        self.agents.held_look[i] == food.look as i8 || self.agents.held_dry[i] > MOSTLY && food.dry > MOSTLY
    }

    /// Could i take some of the food that is in its reach?
    pub fn takes_food(&self, i: usize, food: Option<(Source, Food)>) -> bool {
        let holds = self.agents.held_look[i];
        food.is_some_and(|(from, food)| {
            let food = self.cuts_ears(i, from, food);
            from != Source::Hands
                && (holds < 0 || self.goes_with(i, food))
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
            || self.finds_goods(i, t)
            || self.finds_bucket(i)
    }

    /// Does a bucket stand within its reach, and has it none?
    fn finds_bucket(&self, i: usize) -> bool {
        self.has_buckets && self.agents.bucket[i] <= 0.0 && self.bucket_at_hand(i).is_some()
    }

    /// Takes food into the hands, or else weapons, water into its bucket, dung, or a shoot.
    /// Returns the energy it took.
    pub fn take_up(&mut self, i: usize, t: usize) -> f64 {
        if self.has_buckets && std::mem::replace(&mut self.agents.pail_to[i], AS_IT_IS) == TO_FILL && self.can_dip(i, t) {
            return self.dip(i, t);
        }
        if self.after_goods(i) && self.finds_iron(i, t).is_some() {
            self.take_iron(i, t);
            return 0.0;
        }
        if self.after_goods(i) && self.finds_horn(i, t) && !self.is_hidden_from(i, t) {
            return self.take_horn(i, t);
        }
        // Whoever bends down for a bucket or a spear leaves the food alone that lies beside it, also when somebody else
        // was quicker.
        if self.agents.dung_at[i] == t as i32 && self.agents.goal[i] == TEND && self.finds_dung(i, t) {
            return self.gather_dung(i, t);
        }
        let other = self.agents.goal[i] == PICK_UP;
        if other && !self.takes_else(i, t) {
            return 0.0;
        }
        if !other && self.takes_food(i, self.within_reach(i, t)) {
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
        } else if self.has_cores && self.finds_iron(i, t).is_some() {
            self.take_iron(i, t);
            0.0
        } else if self.has_cores && (self.finds_horn(i, t) || self.may_search(i, t)) {
            self.take_horn(i, t)
        } else if self.finds_bucket(i) && !self.could_sneak(i) {
            self.swap_with_ground(i)
        } else {
            self.sneak(i);
            0.0
        }
    }

    /// Out of the store of a village i takes no more than is its due, as long as anything is.
    pub(super) fn fair_share(&self, i: usize, from: Source, some: f64) -> f64 {
        let store = self.at_store(i).filter(|_| from == Source::Pile);
        let due = store.map_or(0.0, |v| self.allowance(i, v));
        if due >= WITHERED {
            some.min(due)
        } else {
            some
        }
    }

    pub fn take(&mut self, i: usize, t: usize) {
        let Some((from, food)) = self.within_reach(i, t) else { return };
        let food = self.cuts_ears(i, from, food);
        let room = (self.arms_full(i) - self.agents.held[i]).max(0.0);
        let holds = self.agents.held_look[i];
        if from == Source::Hands || room <= 0.0 || (holds >= 0 && !self.goes_with(i, food)) {
            return;
        }
        // Picking goes by the handful. What lies in a heap is gathered up in one go.
        let most = match from {
            Source::Pile => food.amount,
            Source::Pit => (DIGS * self.skill(i, from)).min(food.amount),
            _ if food.dry >= 1.0 => (self.cuts * HANDFUL * self.skill(i, from)).min(food.amount),
            // Who gathers for others every day is quick at it.
            _ => (HANDFUL * self.skill(i, from) * if self.is_cook(i) { self.skill_pace(i, COOKING) } else { 1.0 }).min(food.amount),
        };
        let some = food.portion(self.fair_share(i, from, most.min(room)));
        let due = self.at_store(i).is_some_and(|v| some.amount <= self.allowance(i, v) + 1e-9);
        let loot = match self.whose_heap(t) {
            _ if matches!(from, Source::Plant(_)) => self.take_growth(i, t),
            Whose::Village(n) if from == Source::Pile && !due => Whose::Village(n),
            whose if from == Source::Pile && !due && self.right(i, whose) == Right::Theirs => whose,
            _ => Whose::Nobody,
        };
        match from {
            Source::Plant(f) if food.dry >= 1.0 => {
                self.pick_grain(f, some.amount);
                self.mark(t);
            }
            _ => self.remove(i, t, from, some.amount),
        }
        self.hold_more(i, some, loot);
        if matches!(from, Source::Plant(_)) || from == Source::Pile && self.agents.goal[i] == CARRY {
            self.put_on_sledge(i);
        }
        self.agents.worked[i] = true;
    }

    /// Takes some food into the hands. What was another's stays that one's, in the eyes of those who know,
    /// for as long as it can be told from the rest. `loot`: from whom it was taken, if it wasn't its due.
    pub(super) fn hold_more(&mut self, i: usize, some: Food, loot: Whose) {
        if some.amount > self.agents.held[i] {
            self.agents.held_whose[i] = loot.code();
        }
        self.hold(i, self.in_hands(i).map_or(some, |held| held.with(some)));
    }

    pub fn drop_held(&mut self, i: usize) {
        let t = self.tile(i);
        self.tiles.dung[t] += std::mem::take(&mut self.agents.dung[i]);
        self.tiles.hay[t] += std::mem::take(&mut self.agents.hay[i]);
        if let Some(food) = self.in_hands(i) {
            self.lay_for(self.tile(i), food, self.whose_laid(i));
            self.agents.held[i] = 0.0;
            self.agents.held_look[i] = -1;
            self.agents.held_whose[i] = 0;
            self.agents.held_dry[i] = 0.0;
        }
    }

    /// Notes it when i helps itself to a store that is not its own.
    fn watch_store(&mut self, i: usize, t: usize) {
        if let Some(h) = self.home_on(t).filter(|&h| !self.belongs(i, h)) {
            self.note(Kind::Stole, self.agents.uid[i], self.homes.owner[h], t);
        }
    }
}
