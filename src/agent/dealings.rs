//! What hands do to others: gifts, stores and blows.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// The nearest other forager within a hand's reach, but for those who are breaking into the same
    /// home.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(f64, usize)> = None;
        let door = self.strange_home(i);
        self.crowd.each(self.agents.x[i], self.agents.y[i], REACH, |j| {
            let d2 = self.apart2(i, j);
            let closer = d2 < REACH * REACH && found.is_none_or(|best| (d2, j) < best);
            if j != i
                && closer
                && self.agents.energy[j] > 0.0
                && self.reaches(i, j)
                && !door.is_some_and(|h| self.side_by_side(i, j, h))
            {
                found = Some((d2, j));
            }
        });
        found.map(|(_, j)| j)
    }

    /// Is i at home, where it can put food by?
    pub fn may_store(&self, i: usize, t: usize) -> bool {
        self.home_on(t).is_some_and(|h| self.belongs(i, h))
    }

    /// Is i at home with free hands, wood within reach and room for more?
    pub fn may_stack(&self, i: usize, t: usize) -> bool {
        self.in_hands(i).is_none()
            && self.map.wood_at(t)
            && self.home_on(t).is_some_and(|h| {
                self.belongs(i, h) && self.homes.wood[h] + 1.0 <= WOODPILE
            })
    }

    /// Puts a handful of food by for later, or with free hands a load of wood.
    pub fn store(&mut self, i: usize, t: usize) {
        if self.may_stack(i, t) {
            self.homes.wood[self.tiles.home[t] as usize] += 1.0;
            self.agents.worked[i] = true;
        }
        let Some(food) = self.in_hands(i).filter(|_| self.may_store(i, t)) else { return };
        let amount = HANDFUL.min(food.amount);
        self.use_held(i, amount);
        self.lay(t, food.portion(amount));
        self.agents.worked[i] = true;
    }

    /// Whom a gift of i would go to: the hungriest of its family within reach, or else whoever is
    /// nearest.
    pub fn neediest(&self, i: usize) -> Option<usize> {
        if !self.set.has(GIFTS) {
            return None;
        }
        let a = &self.agents;
        let full = |j: usize| (a.energy[j] + a.broth[j]) / a.cap[j];
        let takes = |j: usize| a.gut[j] < GUT * a.mass[j];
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

    /// Gives a handful to someone.
    pub fn give(&mut self, i: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let Some(j) = self.neediest(i) else { return };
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

    /// How hard j strikes, next to a rested reference body with bare hands.
    fn power(&self, j: usize) -> f64 {
        let a = &self.agents;
        let tool = if self.set.has(TOOLS) { 1.0 + TOOL_BLOW * a.tool[j] } else { 1.0 };
        a.mass[j] * (1.0 - 0.5 * a.tired[j]) * tool
    }

    /// Strikes the nearest forager, who loses what it holds and strikes back, or failing that the
    /// door of others. Nobody can strike back at a blow out of a door. Returns the energy it took.
    pub fn hit(&mut self, i: usize) -> f64 {
        if !self.set.has(FIGHTING) {
            return 0.0;
        }
        let power = self.power(i);
        if let Some(j) = self.neighbour(i) {
            let out_of_door = self.walled(self.tile(i), self.tile(j));
            if !out_of_door {
                self.agents.hurt[i] += STRUCK_BACK * BLOW * self.power(j);
            }
            self.agents.hurt[j] += BLOW * power;
            self.agents.harmed[j] = self.agents.uid[i];
            self.note(Kind::Struck, self.agents.uid[i], self.agents.uid[j], self.tile(j));
            if !out_of_door {
                self.rob(i, j);
            }
            if self.agents.hurt[j] >= 1.0 {
                self.die(j, FOUGHT);
            } else {
                self.drive_out(i, j);
            }
        } else if let Some(h) = self.strange_home(i) {
            self.batter(i, h, power);
        } else {
            return 0.0;
        }
        self.wear_blow(i)
    }

    /// Strikes the nearest animal. Returns the energy it took.
    pub fn slay(&mut self, i: usize) -> f64 {
        let Some(a) = self.wild_neighbour(i) else { return 0.0 };
        let kind = self.animals.kind[a] as usize;
        self.animals.hurt[a] += STRIKE * self.power(i);
        if self.animals.hurt[a] >= TOUGH[kind] * self.grown(a) {
            self.animals.food[a] = 0.0;
            let meat =
                Food { look: MEAT, amount: MEAT_ON[kind] * self.grown(a), toxin: 0.0, bitter: 0.0 };
            self.lay(self.animal_tile(a), meat);
            self.note(Kind::Hunted, self.agents.uid[i], -1, self.animal_tile(a));
        }
        self.wear_blow(i)
    }

    /// What a blow costs whoever deals it: the edge of the tool, and energy.
    fn wear_blow(&mut self, i: usize) -> f64 {
        self.agents.tool[i] = (self.agents.tool[i] - TOOL_WEAR).max(0.0);
        self.agents.worked[i] = true;
        STRIKE_COST
    }
}
