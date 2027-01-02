//! What hands do to others: gifts, stores and blows.

use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// Whom the hands of i would touch: whoever it last walked up to if that one is still within
    /// reach, or else the nearest.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        self.nearest_within(i, REACH)
    }

    /// Whom a blow of i would land on, chosen in the same way.
    pub fn foe(&self, i: usize) -> Option<usize> {
        self.nearest_within(i, self.blow_reach(i))
    }

    fn nearest_within(&self, i: usize, reach: f64) -> Option<usize> {
        let mut found: Option<(bool, f64, usize)> = None;
        self.crowd.each(self.agents.x[i], self.agents.y[i], reach, |j| {
            let d2 = self.apart2(i, j);
            let met = self.agents.uid[j] == self.agents.meets[i];
            if j != i && d2 < reach * reach && self.agents.energy[j] > 0.0 {
                let best = (!met, d2, j);
                if found.is_none_or(|f| best < f) && self.reaches(i, j) {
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
                let dry = self.map.kind[t] > FRESH || self.map.floored(t);
                self.set.has(HERDS) && dry && (lies < 0 || lies == self.agents.held_look[i])
            }
        }
    }

    /// Is i at home with free hands, wood within reach and room for more?
    pub fn may_stack(&self, i: usize, t: usize) -> bool {
        self.in_hands(i).is_none()
            && (self.map.wood_at(t) || self.has_wood(i, 1.0 / LOGS))
            && self
                .home_on(t)
                .is_some_and(|h| self.belongs(i, h) && self.homes.what[h] == 0 && self.homes.wood[h] + 1.0 <= WOODPILE)
    }

    /// Is i at home with weapons, and with no food in its hands?
    pub fn may_lay_arms(&self, i: usize, t: usize) -> bool {
        let laid = self.agents.horn[i] > 0.0 || self.is_armed(i) && self.core_on(t).is_none();
        laid && self.in_hands(i).is_none() && self.may_store(i, t)
    }

    /// Puts all it holds by for later, or with free hands a load of wood.
    pub fn store(&mut self, i: usize, t: usize) {
        if self.may_charge(i, t) {
            return self.charge(i, t);
        }
        if self.may_stack(i, t) {
            // Wood brought along goes on the pile in one go, as far as there is room.
            let h = self.tiles.home[t] as usize;
            let room = (WOODPILE - self.homes.wood[h]).floor();
            let brought = if self.has_wood(i, 0.0) { self.agents.load[i] * LOGS } else { 0.0 };
            let some = brought.floor().min(room);
            if some >= 1.0 {
                self.use_wood(i, some / LOGS);
            } else {
                self.take_growth(i, t);
                self.fell_log(t);
            }
            self.homes.wood[h] += some.max(1.0);
            self.agents.worked[i] = true;
        }
        if self.may_lay_arms(i, t) && !self.may_stack(i, t) {
            return if self.agents.horn[i] > 0.0 { self.hang_horn(i) } else { self.lay_down(i) };
        }
        let Some(food) = self.in_hands(i).filter(|_| self.may_store(i, t)) else { return };
        // Under a roof nobody can tell any more where it came from.
        let whose = self.whose_laid(i);
        if let Some(v) = self.at_store(i) {
            self.villages.brought[v] += food.amount;
            if self.set.has(VILLAGES) {
                self.entrust(i, v, STAYS_OWN * food.amount);
            }
            self.agents.given[i] += food.amount;
        }
        self.use_held(i, food.amount);
        let brine = std::mem::take(&mut self.agents.brine[i]);
        if let Some(h) = self.home_on(t).filter(|_| brine > 0.0) {
            self.homes.salt[h] = (self.homes.salt[h] + brine).min(SALT_ROOM);
        }
        self.lay_for(t, food, whose);
        self.agents.worked[i] = true;
    }

    /// Whom a gift of i would go to: someone who can still eat.
    pub fn takes_from(&self, i: usize) -> Option<usize> {
        let takes = |&j: &usize| self.agents.gut[j] < GUT * self.agents.mass[j];
        self.neighbour(i).filter(|_| self.set.has(GIFTS)).filter(takes)
    }

    /// Gives someone as much as it can eat.
    pub fn give(&mut self, i: usize) {
        let Some(food) = self.in_hands(i) else { return };
        let Some(j) = self.takes_from(i) else { return };
        let room = GUT * self.agents.mass[j] - self.agents.gut[j];
        let amount = food.amount.min(room);
        let serves = self.agents.serves[i];
        // A cook gives nobody more than they have use for.
        let amount = if serves { amount.min(self.has_use_for(j, food)) } else { amount };
        self.note(Kind::Gave, self.agents.uid[i], self.agents.uid[j], self.tile(i));
        let hungry = (1.0 - (self.agents.energy[j] + self.agents.broth[j]) / self.agents.cap[j]).clamp(0.0, 1.0) as f32;
        self.use_held(i, amount);
        if serves {
            self.swallow_cooked(j, food.portion(amount), self.agents.cooked[i], None);
            self.packs_lunch(i, j);
        } else {
            self.swallow(j, food.portion(amount), true);
            self.agents.helped[j] = self.agents.uid[i];
        }
        self.agents.gifts[i] += amount;
        self.good_turn(i, j, LIKES_FOOD * hungry);
        self.agents.worked[i] = true;
    }

    /// Forager i snatches what j holds, if its own hands are free. The rest falls to the ground.
    fn rob(&mut self, i: usize, j: usize) {
        let Some(food) = self.in_hands(j) else { return };
        let free = self.in_hands(i).is_none();
        let some = food.amount.min(self.arms_full(i));
        if free {
            let whose = self.whose_laid(j);
            self.hold_more(i, food.portion(some), whose);
            self.note(Kind::Robbed, self.agents.uid[i], self.agents.uid[j], self.tile(i));
            self.use_held(j, some);
        }
        self.drop_held(j);
    }

    /// How hard j strikes with a stone, next to a rested reference body with bare hands.
    pub(crate) fn pounds(&self, j: usize) -> f64 {
        let a = &self.agents;
        let tool = if self.set.has(TOOLS) { 1.0 + TOOL_BLOW * self.edge(j) } else { 1.0 };
        a.mass[j] * (1.0 - 0.5 * self.weary(j)) * tool
    }

    /// How hard j strikes with the best it has in its hands.
    pub fn power(&self, j: usize) -> f64 {
        let fit = 1.0 - 0.5 * self.weary(j);
        self.pounds(j).max(self.agents.mass[j] * fit * self.spear_blow(j))
    }

    /// Strikes someone, who loses what it holds. Whether that one strikes back is up to it. Returns the
    /// energy it took.
    pub fn hit(&mut self, i: usize) -> f64 {
        let Some((j, by_arrow)) = self.enemy(i).filter(|_| self.set.has(FIGHTING)) else {
            return 0.0;
        };
        if by_arrow {
            return self.shoot(i, j);
        }
        let out_of_door = self.walled(self.tile(i), self.tile(j));
        let a = &self.agents;
        let (me, whom, apart2) = (a.uid[i], a.uid[j], self.apart2(i, j));
        let (here, there) = ((a.x[i], a.y[i]), (a.x[j], a.y[j]));
        // Whoever is struck on land that it knows gives way less.
        let power = self.power(i) * self.on_own_ground(i, STANDS_GROUND) / self.on_own_ground(j, STANDS_GROUND);
        self.turn_to(i, there);
        let wound = self.parry(j, BLOW * power, here, me);
        self.agents.hurt[j] += wound;
        self.agents.harmed[j] = me;
        self.agents.hit_at[j] = self.tick;
        (self.agents.hits_at[i], self.agents.hits[i]) = (self.tick, j as i32);
        self.feel_blow(i, j, wound);
        self.agents.asleep[j] = 0;
        self.note(Kind::Struck, me, whom, self.tile(j));
        if !out_of_door && apart2 < REACH * REACH && wound > 0.0 {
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
        let Some(h) = self.strange_home(i).filter(|_| self.set.has(RAIDS)) else { return 0.0 };
        self.put_down(i);
        self.batter(i, h, self.pounds(i));
        self.wear_tool(i)
    }

    /// Strikes the nearest animal, or shoots at it from further off. Returns the energy it took.
    pub fn slay(&mut self, i: usize) -> f64 {
        let Some((a, by_arrow)) = self.game(i) else { return 0.0 };
        if by_arrow {
            return self.shoot_animal(i, a);
        }
        self.turn_to(i, (self.animals.x[a], self.animals.y[a]));
        let pace = self.pace_at(i, HUNTING);
        self.practise(i, HUNTING);
        self.wound_animal(i, a, STRIKE * pace * self.power(i));
        self.fight_back(a, i);
        self.wear_blow(i)
    }

    /// What a blow costs whoever deals it: the edge of the spear or the tool, and energy.
    pub(crate) fn wear_blow(&mut self, i: usize) -> f64 {
        if self.agents.spear[i] <= 0.0 {
            return self.wear_tool(i);
        }
        self.agents.spear[i] = (self.agents.spear[i] - SPEAR_WEAR).max(0.0);
        self.agents.worked[i] = true;
        STRIKE_COST
    }

    pub(crate) fn wear_tool(&mut self, i: usize) -> f64 {
        self.blunt(i, TOOL_WEAR);
        self.agents.worked[i] = true;
        STRIKE_COST
    }
}
