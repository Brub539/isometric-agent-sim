//! What hands do to others: gifts, stores and blows.

use super::hands::Food;
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// Whom the hands of i would touch: whoever it last walked up to if that one is still within
    /// reach, or else the nearest.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(bool, f64, usize)> = None;
        self.crowd.each(self.agents.x[i], self.agents.y[i], REACH, |j| {
            let d2 = self.apart2(i, j);
            let met = self.agents.uid[j] == self.agents.meets[i];
            if j != i && d2 < REACH * REACH && self.agents.energy[j] > 0.0 && self.reaches(i, j) {
                let best = (!met, d2, j);
                if found.is_none_or(|f| best < f) {
                    found = Some(best);
                }
            }
        });
        found.map(|(_, _, j)| j)
    }

    /// Can i put down here what it holds? At home it can, and on open ground where nothing else lies.
    pub fn may_store(&self, i: usize, t: usize) -> bool {
        let lies = self.tiles.pile_look[t];
        match self.home_on(t) {
            Some(h) => self.belongs(i, h),
            None => {
                let dry = self.map.kind[t] > FRESH;
                self.set.has(HERDS) && dry && (lies < 0 || lies == self.agents.held_look[i])
            }
        }
    }

    /// Is i at home with free hands, wood within reach and room for more?
    pub fn may_stack(&self, i: usize, t: usize) -> bool {
        self.in_hands(i).is_none()
            && self.map.wood_at(t)
            && self
                .home_on(t)
                .is_some_and(|h| self.belongs(i, h) && self.homes.wood[h] + 1.0 <= WOODPILE)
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

    /// Whom a gift of i would go to: someone who can still eat.
    pub fn takes_from(&self, i: usize) -> Option<usize> {
        let takes = |&j: &usize| self.agents.gut[j] < GUT * self.agents.mass[j];
        self.neighbour(i).filter(|_| self.set.has(GIFTS)).filter(takes)
    }

    /// Gives a handful to someone.
    pub fn give(&mut self, i: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let Some(j) = self.takes_from(i) else { return };
        let room = GUT * self.agents.mass[j] - self.agents.gut[j];
        let amount = HANDFUL.min(food.amount).min(room);
        self.note(Kind::Gave, self.agents.uid[i], self.agents.uid[j], self.tile(i));
        self.use_held(i, amount);
        self.swallow(j, food.portion(amount));
        self.agents.helped[j] = self.agents.uid[i];
        self.agents.gifts[i] += amount;
        self.agents.worked[i] = true;
    }

    /// The animal that the hands of i would touch: the one it last went after if that is within reach,
    /// or else the nearest.
    pub fn wild_neighbour(&self, i: usize) -> Option<usize> {
        let mut found: Option<(bool, f64, usize)> = None;
        for a in 0..self.animals.len() {
            let ex = self.animals.x[a] - self.agents.x[i];
            let ey = self.animals.y[a] - self.agents.y[i];
            let d2 = ex * ex + ey * ey;
            let other = self.set.has(HERDS) && self.animals.uid[a] != self.agents.stalks[i];
            let best = (other, d2, a);
            let closer = d2 < REACH * REACH && found.is_none_or(|found| best < found);
            if closer && self.animals.food[a] > 0.0 {
                found = Some(best);
            }
        }
        found.map(|(_, _, a)| a)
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

    /// Strikes someone, who loses what it holds and strikes back. Nobody can strike back at a blow
    /// out of a door. Returns the energy it took.
    pub fn hit(&mut self, i: usize) -> f64 {
        let Some(j) = self.neighbour(i).filter(|_| self.set.has(FIGHTING)) else { return 0.0 };
        let out_of_door = self.walled(self.tile(i), self.tile(j));
        if !out_of_door {
            self.agents.hurt[i] += STRUCK_BACK * BLOW * self.power(j);
        }
        self.agents.hurt[j] += BLOW * self.power(i);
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
        self.wear_blow(i)
    }

    /// Strikes the door of others. Returns the energy it took.
    pub fn break_door(&mut self, i: usize) -> f64 {
        let Some(h) = self.strange_home(i).filter(|_| self.set.has(FIGHTING)) else { return 0.0 };
        self.batter(i, h, self.power(i));
        self.wear_blow(i)
    }

    /// Strikes the nearest animal. Returns the energy it took.
    pub fn slay(&mut self, i: usize) -> f64 {
        let Some(a) = self.wild_neighbour(i) else { return 0.0 };
        let kind = self.animals.kind[a] as usize;
        self.animals.hurt[a] += STRIKE * self.power(i);
        self.alarm(a);
        if self.animals.hurt[a] >= TOUGH[kind] * self.grown(a) {
            let amount = MEAT_ON[kind] * self.grown(a) * self.fatness(a);
            self.animals.food[a] = 0.0;
            let meat = Food { look: MEAT, amount, toxin: 0.0, bitter: 0.0 };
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
