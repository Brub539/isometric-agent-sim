//! What hands do to others: gifts, stores and blows.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// The nearest other forager within a hand's reach.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(f64, usize)> = None;
        self.crowd.each(self.agents.x[i], self.agents.y[i], REACH, |j| {
            let d2 = self.apart2(i, j);
            let closer = d2 < REACH * REACH && found.is_none_or(|best| (d2, j) < best);
            let walled = self.walled(self.tile(i), self.tile(j));
            if j != i && self.agents.energy[j] > 0.0 && closer && !walled {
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

    /// Whom a gift of i would go to: the hungriest of its family within reach, or else whoever is
    /// nearest. At home nobody who is half full counts, because there is the store.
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
            if family
                && takes(j)
                && !self.walled(self.tile(i), self.tile(j))
                && found.is_none_or(|best| (full(j), j) < best)
            {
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
        if self.animals.hurt[a] >= TOUGH[kind] * self.grown(a) {
            self.animals.food[a] = 0.0;
            let meat =
                Food { look: MEAT, amount: MEAT_ON[kind] * self.grown(a), toxin: 0.0, bitter: 0.0 };
            self.lay(self.animal_tile(a), meat);
        }
    }
}
