//! A pack on the back: making it, filling it, and living off it wherever one is. What is in it is there when its bearer wants it, so that
//! whoever works far from home need not look for food and water there. See constants/packs.rs for the numbers, and goals/packing.rs for
//! what people put into one before they set out.

use super::hands::{Food, Source};
use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;

impl World {
    /// Has i a pack that holds anything?
    pub fn has_pack(&self, i: usize) -> bool {
        self.has_packs && self.agents.pack[i] >= PACK_WORN
    }

    /// Room for food, and for water. A poor pack holds less, and small people carry less.
    pub fn pack_holds(&self, i: usize) -> f64 {
        PACK_FOOD * self.agents.pack[i] * self.agents.mass[i].min(1.0)
    }

    pub fn skin_holds(&self, i: usize) -> f64 {
        PACK_WATER * self.agents.pack[i] * self.agents.mass[i].min(1.0)
    }

    pub(super) fn can_sew(&self, i: usize) -> bool {
        self.has_packs && self.agents.pack[i] < 1.0 && self.agents.tool[i] >= CARVES && self.agents.age[i] >= HIRED_FROM
    }

    /// Makes a pack out of what is here: a hide, reeds, or bark. Returns the energy it took.
    pub(super) fn sew_pack(&mut self, i: usize, t: usize) -> f64 {
        let hide = self.agents.held_look[i] == MEAT as i8 || self.tiles.pile_look[t] == MEAT as i8;
        let work = if hide || self.map.reeds_at(t) { PACK_WORK } else { PACK_OF_BARK * PACK_WORK };
        self.agents.pack[i] = (self.agents.pack[i] + work).min(1.0);
        self.blunt(i, CARVING);
        self.agents.worked[i] = true;
        WORK_COST
    }

    pub fn in_pack(&self, i: usize) -> Option<Food> {
        let a = &self.agents;
        (a.pack_food[i] > 0.0).then(|| Food {
            look: a.pack_look[i] as u8,
            amount: a.pack_food[i],
            toxin: a.pack_toxin[i],
            bitter: a.pack_bitter[i],
            foul: a.pack_foul[i],
            dry: a.pack_dry[i],
        })
    }

    fn set_pack(&mut self, i: usize, food: Option<Food>) {
        let food = food.filter(|f| f.amount >= WITHERED);
        let a = &mut self.agents;
        (a.pack_food[i], a.pack_look[i]) = food.map_or((0.0, -1), |f| (f.amount, f.look as i8));
        if let Some(f) = food {
            (a.pack_toxin[i], a.pack_bitter[i], a.pack_foul[i], a.pack_dry[i]) = (f.toxin, f.bitter, f.foul, f.dry);
        }
    }

    /// Could some of this go into the pack of i? Meat and plants don't go together, nor does what makes ill with what doesn't.
    pub fn packs_food(&self, i: usize, food: Food) -> bool {
        let goes = self.in_pack(i).is_none_or(|p| (p.look >= MEAT) == (food.look >= MEAT) && (p.toxin - food.toxin).abs() < 0.3);
        self.has_pack(i) && goes && self.agents.poison[i] < TURNS_SICK && self.agents.pack_food[i] < 0.9 * self.pack_holds(i)
    }

    /// A handful of what i eats from goes into its pack. It takes nothing that is somebody else's, and no more out of the store of a
    /// village than that can spare it.
    pub(super) fn stow_handful(&mut self, i: usize, t: usize, from: Source, food: Food) {
        if from == Source::Hands || !self.packs_food(i, food) {
            return;
        }
        let room = self.pack_holds(i) - self.agents.pack_food[i];
        let most = if matches!(from, Source::Pile) { food.amount } else { HANDFUL * self.skill(i, from) };
        let some = food.portion(self.fair_share(i, from, most.min(room).min(food.amount)));
        if some.amount <= 0.0 {
            return;
        }
        match from {
            Source::Plant(f) if food.dry == 0.0 => {
                self.take_growth(i, t);
                self.pick_leaves(f, some.amount);
                self.mark(t);
            }
            _ => self.remove(i, t, from, some.amount),
        }
        let all = self.in_pack(i).map_or(some, |p| p.with(some));
        self.set_pack(i, Some(all));
        self.agents.worked[i] = true;
    }

    /// Food that i could put into its pack where it is: what it would eat of, and before a long way grain as well. Nothing that is
    /// somebody else's, and nothing out of a store that isn't its due.
    pub fn stowable(&self, i: usize) -> Option<(Source, Food)> {
        let t = self.hands_at(i);
        let there = if self.will_lack(i)[1] > 0.0 { self.within_reach(i, t) } else { self.edible(i, t) };
        let (from, food) = there.filter(|(from, _)| *from != Source::Hands)?;
        let theirs = self.others_larder(i, t) || matches!(from, Source::Plant(_)) && self.grows_for_others(i, t) > 0.0;
        let due = self.at_store(i).is_none_or(|v| self.allowance(i, v) > 0.05);
        (!theirs && due && food.amount > 2.0 * WITHERED && self.packs_food(i, food)).then_some((from, food))
    }

    /// Puts food that is here into the pack, and water into the skin. Returns the energy it took.
    pub(crate) fn pack_up(&mut self, i: usize) -> f64 {
        let t = self.tile(i);
        if let Some(pool) = self.drinks_from(i, t).filter(|_| self.fills_skin(i, t)) {
            let some = self.fill_skin(i);
            self.draw(pool, some);
            self.agents.worked[i] = true;
        } else if let Some((from, food)) = self.stowable(i) {
            self.stow_handful(i, self.hands_at(i), from, food);
        }
        0.0
    }

    /// Whoever drinks at the water holds the skin into it as well.
    pub(super) fn fill_skin(&mut self, i: usize) -> f64 {
        if !self.has_pack(i) {
            return 0.0;
        }
        let some = DRINK.min(self.skin_holds(i) - self.agents.skin[i]).max(0.0);
        self.agents.skin[i] += some;
        some
    }

    pub fn fills_skin(&self, i: usize, t: usize) -> bool {
        self.has_pack(i) && self.agents.skin[i] < 0.9 * self.skin_holds(i) && self.drinks_from(i, t).is_some()
    }

    /// Drinks out of the skin.
    pub(super) fn sip_skin(&mut self, i: usize) {
        let gulp = DRINK.min(WATER_FULL - self.agents.water[i]).min(self.agents.skin[i]);
        if gulp > 0.0 {
            self.agents.water[i] += gulp;
            self.agents.skin[i] -= gulp;
            self.agents.worked[i] = true;
        }
    }

    /// Eats out of the pack.
    pub(super) fn eat_packed(&mut self, i: usize) {
        let Some(food) = self.in_pack(i) else { return };
        let room = GUT * self.agents.mass[i] - self.agents.gut[i];
        if room <= 0.0 {
            return;
        }
        let bite = (SEARCH_RATE * food.amount / (1.0 + SEARCH_RATE * HANDLING * food.amount)).min(room);
        self.set_pack(i, Some(food.portion(food.amount - bite)));
        self.ledger[8] += bite * food.dry;
        self.swallow(i, food.portion(bite), true);
        self.agents.worked[i] = true;
    }

    /// One tick with a pack: it wears, food in it spoils a little, and whoever gets hungry or thirsty takes something out of it without
    /// stopping for that. Nobody does that in their sleep.
    pub(crate) fn live_off_pack(&mut self, i: usize) {
        if !self.has_packs || self.agents.pack[i] <= 0.0 {
            return;
        }
        if self.agents.pack[i] < PACK_WORN {
            return; // only just begun
        }
        self.agents.pack[i] -= PACK_WEARS;
        if let Some(food) = self.in_pack(i) {
            self.set_pack(i, Some(food.portion(food.amount - PACK_ROTS * if food.dry > MOSTLY { DRY_ROTS } else { 1.0 })));
        }
        if self.agents.pack[i] < PACK_WORN {
            self.spill_pack(i);
            return;
        }
        if self.agents.asleep[i] > 0 || self.agents.carried[i] {
            return;
        }
        if self.agents.skin[i] > 0.0 && self.agents.water[i] < PARCHED_AT * WATER_FULL {
            self.sip_skin(i);
        }
        let a = &self.agents;
        if a.pack_food[i] > 0.0 && a.poison[i] >= TURNS_SICK && a.pack_toxin[i] * a.pack_toxin[i] * TOXICITY > TURNS_SICK {
            self.set_pack(i, None);
        } else if a.pack_food[i] > 0.0 && a.energy[i] + a.broth[i] < PECKISH * a.cap[i] {
            self.eat_packed(i);
        }
    }

    /// The pack of i, who died, goes to somebody of its house who has none, as it is: its children first.
    pub(crate) fn hand_down_pack(&mut self, i: usize) {
        if !self.has_pack(i) {
            return;
        }
        let a = &self.agents;
        let fits = |j: &usize| {
            let j = *j;
            j != i && a.energy[j] > 0.0 && a.house[j] == a.house[i] && a.pack[j] < PACK_WORN && a.age[j] >= HIRED_FROM && self.apart2(i, j) <= PACK_PASSES * PACK_PASSES
        };
        let heir = (0..a.len()).filter(fits).min_by(|&p, &q| {
            let rank = |j: usize| (!self.parent_of(i, j), self.apart2(i, j));
            rank(p).partial_cmp(&rank(q)).unwrap()
        });
        if let Some(j) = heir {
            let (food, sound, water) = (self.in_pack(i), self.agents.pack[i], self.agents.skin[i]);
            (self.agents.pack[j], self.agents.skin[j]) = (sound, water.min(PACK_WATER * sound * self.agents.mass[j].min(1.0)));
            self.set_pack(j, food);
            self.set_pack(i, None);
            (self.agents.pack[i], self.agents.skin[i]) = (0.0, 0.0);
        }
    }

    /// The pack is gone, and what was in it lies on the ground.
    pub(crate) fn spill_pack(&mut self, i: usize) {
        if let Some(food) = self.in_pack(i) {
            self.lay_for(self.tile(i), food, Whose::House(self.agents.house[i]));
        }
        self.set_pack(i, None);
        (self.agents.pack[i], self.agents.skin[i]) = (0.0, 0.0);
    }

    /// How full a pack is, food and water together, from 0 to 1.
    pub fn pack_laden(&self, i: usize) -> f64 {
        0.5 * (self.agents.pack_food[i] / PACK_FOOD + self.agents.skin[i] / PACK_WATER)
    }

    /// Room in the pack for what one brings home in it, next to an armful.
    pub(super) fn pack_room(&self, i: usize) -> f64 {
        if self.has_pack(i) {
            PACK_ROOM * self.agents.pack[i] * (1.0 - self.agents.pack_food[i] / PACK_FOOD).max(0.0)
        } else {
            0.0
        }
    }
}
