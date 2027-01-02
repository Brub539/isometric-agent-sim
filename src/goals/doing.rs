//! What to do next for each goal.

use super::errands::SHARPER;
use crate::world::pots::POTTED;
use crate::world::salt::SALTS;
use super::*;
use crate::agent::weapons::Craft;
use crate::attack::NO_ATTACK;
use crate::world::mines::Ware;
use crate::world::posts::POST_DONE;

/// Ticks for which one waits for an answer when courting, and for an animal or a person to come into reach.
const COURTS_FOR: i32 = 24;
/// Ticks of tending that a plant gets in one go.
const TENDS_FOR: i32 = 25;
/// Tiles around the chosen place in which one goes on picking.
const PICKS_AROUND: f64 = 4.0;
/// And from which one fetches food for somebody.
pub(super) const FOOD_FROM: f64 = 8.0;
/// How long a fire should burn for one who lights it.
const BURNS_WELL: i32 = 150;
/// Loads of wood on the shoulder that make it worth going to a fire, and to begin a home.
const ARMFUL_OF_WOOD: f64 = 0.75;
/// Tiles at which one keeps somebody company.
const BESIDE: f64 = 1.8;

/// In `agents.seeks`, for whoever waits its turn at the water: this and the ticks it has waited.
const WAITED: u8 = 100;

impl World {
    /// The next thing that i does for its goal.
    pub fn pursue(&mut self, i: usize) -> Do {
        let Ok(at) = usize::try_from(self.agents.goal_at[i]) else { return Do::Done };
        // A building may have spread over it since.
        let at = self.heart(at);
        self.now_does(i, WALKS);
        self.agents.door[i] = -1;
        if self.is_below(i) && (self.agents.bears[i] >= 0 || !World::is_mining(self.agents.goal[i])) {
            if let Some(act) = self.bears_below(i) {
                self.now_does(i, CARRIES);
                return Do::Act(act);
            }
            return self.climb_out(i);
        }
        if self.waits_for_them(i) {
            self.now_does(i, WAITS);
            return Do::Act(REST);
        }
        if let Some(next) = self.finds_it_full(i, at) {
            return next;
        }
        if let Some(next) = self.packs_first(i, at) {
            return next;
        }
        let next = match self.agents.goal[i] {
            IDLE => self.idle(i, at),
            NAP => self.nap(i, at),
            WATER => self.have_water(i, at),
            MEAL => self.have_meal(i, at),
            GATHER => self.gather(i, at),
            PUT_BY => self.put_by(i, at),
            FEED if self.agents.serves[i] => self.serves_food(i),
            BRING_WATER if self.agents.serves[i] => self.serves_water(i),
            FEED => self.feeds(i),
            VISIT if self.is_healing(i) => self.treat(i, at),
            VISIT => self.visit(i),
            COURT => self.courts(i),
            EXPLORE => self.go(i, at).unwrap_or(Do::Done),
            ATTACK => self.attack(i),
            RAID => self.raid(i, at),
            CHASE => self.chase(i),
            LIGHT_FIRE => self.make_fire(i, at),
            FIREWOOD => self.stack_wood(i, at),
            TEND => self.tend(i, at),
            SETTLE => self.build_up(i, at),
            MASON => self.set_stone(i, at),
            WALL => self.wall(i, at),
            TOOL => self.make_sharp(i, at),
            SMITH if self.is_smithy(at) => self.make_iron_hot(i, at),
            SMITH => self.make_iron(i, at),
            COOPER => self.make_barrel(i, at),
            SPEAR_MAKING => self.make_spear(i, at),
            BOW_MAKING => self.make_bow(i),
            // Somebody else may have been quicker.
            PICK_UP if !self.takes_else(i, self.tile(i)) => Do::Done,
            PICK_UP => self.by_hand(i, TAKE, 1),
            BRING_WATER => self.bring_water(i, at),
            ANSWER_FIRE => self.answer_fire(i, at),
            HANDIWORK => self.by_hand(i, MAKE, 12),
            UNDO => self.by_hand(i, BREAK, 4),
            GUARD => self.stand_guard(i, at),
            CARRY => self.carry(i, at),
            HAUL_STONE => self.haul(i, at, Ware::Stone),
            HAUL_ORE => self.haul(i, at, Ware::Ore),
            COLLECT => self.collect(i, at),
            PLANT_TREES => self.plant_trees(i, at),
            MARK_LAND => self.mark_land(i, at),
            BUILD_BOAT => self.build_boat(i, at),
            LOAD_BOAT => self.load_boat(i, at),
            UNLOAD_BOAT => self.unload_boat(i),
            SAIL => self.sail(i, at),
            FISHING => self.go_fishing(i, at),
            MINE => self.mine(i, at),
            SHORE_UP => self.fit_mine(i, at, SHORE),
            LAY_TRACK => self.fit_mine(i, at, RAIL),
            BURY => self.bury(i, false),
            BURY_IN_BEAST => self.bury(i, true),
            CARRY_OFF => self.carry_off(i, at),
            RAISE => self.raise_for_village(i, at),
            BURN_COAL => self.burn_coal(i, at),
            SOUND_ALARM => self.sound_alarm(i, at),
            MAKE_DRUM => self.make_drum(i, at),
            MAKE_PEN => self.make_pen(i),
            BRING_ANIMAL => self.bring_home(i, at),
            KEEP_ANIMALS => self.look_after(i),
            SLAUGHTER => self.slaughter(i),
            BREAK_IN => self.break_in(i),
            DRIVE => self.drive(i),
            _ => Do::Done,
        };
        let next = match next {
            Do::Act(act @ 9..) if !self.may_work_here(i, act, self.tile(i)) => self.looks_elsewhere(i, act),
            next => next,
        };
        if self.agents.goal[i] == CARRY && matches!(next, Do::Act(1..=8)) {
            let trade = if self.agents.errand[i] == Good::Food as u8 { FIELDWORK } else { HAULING };
            self.practise(i, if self.keeps_up(i) { UPKEEP } else { trade });
        } else if matches!(next, Do::Act(1..)) && self.keeps_up(i) {
            self.practise(i, UPKEEP);
        }
        if self.agents.serves[i] && matches!(next, Do::Act(_)) {
            self.practise_service(i);
        }
        if let Do::Act(9..) = next {
            self.agents.goal_did[i] += 1;
            if self.agents.job[i] >= 0 || self.agents.serves[i] || matches!(GOAL_KINDS[self.agents.goal[i] as usize].1, BUILDS | CRAFTS) {
                self.agents.got_on[i] = self.tick;
            }
        }
        next
    }

    pub(super) fn work(&mut self, i: usize, act: u8) -> Do {
        self.now_does(i, WORKS);
        if self.can(i, act) {
            Do::Act(act)
        } else {
            Do::Stuck
        }
    }

    /// Fetches a stake, takes down what others put up there, and sets up or renews its own.
    fn mark_land(&mut self, i: usize, at: usize) -> Do {
        if self.post_at(at).is_some_and(|p| self.is_ours(i, p.family) && p.sound >= POST_DONE) {
            return Do::Done;
        }
        if let Some(next) = self.fetch(i, Ware::Wood, POST_WOOD) {
            // The rest of the stake is enough once it is begun.
            if !(self.tile(i) == at && self.can_post(i, at)) {
                return next;
            }
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Post) {
            self.work(i, MAKE)
        } else {
            Do::Stuck
        }
    }

    /// One act on what is here, so many times.
    pub(super) fn by_hand(&mut self, i: usize, act: u8, times: i32) -> Do {
        let did = self.agents.goal_did[i];
        if did >= times || did > 0 && !self.can(i, act) {
            return Do::Done;
        }
        self.work(i, act)
    }

    fn idle(&mut self, i: usize, at: usize) -> Do {
        if let Some(next) = self.go_to_rest(i, at) {
            return next;
        }
        self.now_does(i, WAITS);
        Do::Act(REST)
    }

    fn nap(&mut self, i: usize, at: usize) -> Do {
        let at = self.bed_in_loft(i).unwrap_or(at);
        if let Some(next) = self.go_to_rest(i, at) {
            return next;
        }
        let at = self.tile(i);
        let dark = self.light() < 0.05;
        let slept = self.agents.goal_did[i] > 0;
        if slept && (self.agents.tired[i] < 0.1 || !dark && self.agents.tired[i] < DROWSY) {
            return Do::Done;
        }
        if self.can_sleep(i, at) {
            Do::Act(SLEEP)
        } else {
            Do::Stuck
        }
    }

    pub(super) fn have_water(&mut self, i: usize, at: usize) -> Do {
        if self.agents.water[i] >= 0.95 * WATER_FULL {
            return if self.agents.goal_did[i] > 0 && self.fills_skin(i, self.tile(i)) { Do::Act(PACK_UP) } else { Do::Done };
        }
        if self.can(i, DRINK_UP) {
            return self.drink_in_turn(i);
        }
        self.go(i, at).unwrap_or(Do::Stuck)
    }

    /// Drinks from a place of its own on the shore. Whoever finds it taken goes along the shore to a free one, or
    /// waits its turn.
    fn drink_in_turn(&mut self, i: usize) -> Do {
        let t = self.tile(i);
        if !self.has_limits || self.drinks_from(i, t).is_none() || self.is_dying_for(i, AT_SHORE) {
            return self.work(i, DRINK_UP);
        }
        // Nobody stands in the water to drink who could stand beside it.
        if (self.is_shore(t) || self.home_on(t).is_some()) && self.take_place(i, AT_SHORE, t) {
            self.agents.seeks[i] = 0;
            return self.work(i, DRINK_UP);
        }
        if let Some(next) = self.free_shore(i, t).and_then(|n| self.go(i, n)) {
            return next;
        }
        if !self.is_shore(t) && self.take_place(i, AT_SHORE, t) {
            return self.work(i, DRINK_UP);
        }
        self.now_does(i, WAITS);
        self.agents.seeks[i] = self.agents.seeks[i].max(WAITED).saturating_add(1);
        if (self.agents.seeks[i] - WAITED) as i32 > WAITS_FOR_ITS_TURN {
            self.agents.seeks[i] = 0;
            return Do::Stuck;
        }
        Do::Act(REST)
    }

    /// Has i room for more, and use for it?
    fn is_sated(&self, i: usize) -> bool {
        let a = &self.agents;
        a.gut[i] >= 0.98 * GUT * a.mass[i] || a.energy[i] + a.broth[i] >= a.cap[i]
    }

    pub(super) fn have_meal(&mut self, i: usize, at: usize) -> Do {
        if self.is_sated(i) {
            return if self.agents.goal_did[i] > 0 && self.packs_here(i) { Do::Act(PACK_UP) } else { Do::Done };
        }
        if !self.waits_at_door(i, at) {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        let at = self.hands_at(i);
        let lies = self.edible(i, at).is_some_and(|(_, food)| food.amount > 0.02);
        if lies && !self.has_had_its_share(i) && !self.others_table(i, at) {
            return self.work(i, EAT);
        }
        if self.agents.held[i] > 0.0 && self.may_eat_held(i) || self.agents.pack_food[i] > 0.0 {
            return self.work(i, EAT_HELD);
        }
        if self.aboard(i).is_some_and(|b| self.boats.food[b] > 0.0) {
            return Do::Act(UNSTOW);
        }
        if self.agents.goal_did[i] > 0 {
            Do::Done
        } else {
            Do::Stuck
        }
    }

    fn gather(&mut self, i: usize, at: usize) -> Do {
        if let Some(next) = self.reap_with_team(i, at) {
            return next;
        }
        // What it came for may be gone. Then it looks further from there, and doesn't turn back at the first step.
        if self.agents.goal_did[i] == 0 && !self.agents.came[i] {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        match self.fetch_food(i, f64::MAX, PICKS_AROUND) {
            Some(Do::Stuck) if self.agents.goal_did[i] > 0 => Do::Done,
            Some(next) => next,
            None => Do::Done,
        }
    }

    /// Home, or wherever it stands, with what it carries.
    fn put_by(&mut self, i: usize, at: usize) -> Do {
        let food = self.agents.held[i] > 0.0;
        if !food && self.agents.load[i] <= 0.0 && !self.stows_bucket(i, at) && (self.agents.goal_did[i] > 0 || !self.may_lay_arms(i, at)) {
            return Do::Done;
        }
        if !(food && self.waits_at_door(i, at)) {
            if let Some(next) = self.go(i, at) {
                self.now_does(i, CARRIES);
                return next;
            }
        }
        if food {
            return self.work(i, LAY_BY);
        }
        if self.stows_bucket(i, at) {
            self.agents.pail_to[i] = AS_IT_IS;
            return Do::Act(SET_BUCKET);
        }
        if self.agents.load[i] > 0.0 && !self.may_stack(i, at) {
            return self.work(i, PUT_DOWN);
        }
        self.work(i, LAY_BY)
    }

    /// Has i a bucket to set down by its home, now that it is there anyway?
    fn stows_bucket(&self, i: usize, at: usize) -> bool {
        let own = self.home_on(at).is_some_and(|h| self.belongs(i, h));
        self.has_buckets && own && self.agents.bucket[i] > 0.0 && self.tile(i) == at && self.water_kept(at).1 < BY_A_HOME
    }

    /// The person that this is about, as long as i sees them, or has only just lost sight of them.
    fn follows(&mut self, i: usize) -> Option<usize> {
        let j = self.goal_person(i)?;
        let reach = self.sight();
        let sees = (reach + 1.0).min(SIGHT as f64);
        let own = self.parent_of(i, j) || self.parent_of(j, i);
        let near = self.apart2(i, j) <= (2.0 * reach).powi(2);
        let seen = self.sees(i, self.agents.x[j], self.agents.y[j], sees).is_some();
        (seen || own && near || self.agents.mate[i] == j as i32).then_some(j)
    }

    fn feeds(&mut self, i: usize) -> Do {
        if self.agents.goal_did[i] > 0 && self.agents.gave_at[i] == self.tick - 1 {
            return Do::Done;
        }
        let Some(j) = self.follows(i) else { return Do::Stuck };
        let room = (GUT * self.agents.mass[j] - self.agents.gut[j]).max(0.0);
        if room < 0.03 {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        if let Some(next) = self.fetch_food(i, room.min(0.6), FOOD_FROM) {
            return next;
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go_to(i, j, REACH - 0.1) {
            return next;
        }
        if self.takes_from(i) == Some(j) {
            self.agents.gave_at[i] = self.tick;
            return self.work(i, GIVE);
        }
        Do::Stuck
    }

    fn visit(&mut self, i: usize) -> Do {
        let Some(j) = self.follows(i) else {
            // They have gone their own ways after a while together.
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        };
        if let Some(next) = self.go_to(i, j, BESIDE) {
            return next;
        }
        self.now_does(i, WAITS);
        self.agents.goal_did[i] += 1;
        Do::Act(REST)
    }

    fn courts(&mut self, i: usize) -> Do {
        if !self.agents.ready[i] {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        let Some(j) = self.follows(i).filter(|&j| self.agents.mate[i] == j as i32) else { return Do::Stuck };
        if let Some(next) = self.go_to(i, j, MATE_REACH - 0.3) {
            return next;
        }
        if self.agents.goal_did[i] >= COURTS_FOR || !self.could_conceive(i) {
            return Do::Stuck;
        }
        self.work(i, WOO)
    }

    fn attack(&mut self, i: usize) -> Do {
        if self.agents.attack[i] != NO_ATTACK {
            return self.next_in_attack(i);
        }
        let robbed = self.agents.held[i] > self.agents.goal_had[i] + 0.02;
        let Some(j) = self.follows(i).filter(|_| !robbed) else {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        };
        // Most fights between people end when one of them has had enough.
        let a = &self.agents;
        let strikes_back = a.hits[j] == i as i32 && self.tick - a.hits_at[j] < HAD_ENOUGH;
        if self.lets_go && a.hurt[j] >= BEATEN && !strikes_back {
            return Do::Done;
        }
        match self.enemy(i) {
            Some((k, by_arrow)) if k == j && (!by_arrow || self.odds_at_person(i, j) > 0.15) => self.work(i, HIT),
            _ => {
                let there = self.tile(j);
                self.agents.goal_at[i] = there as i32;
                self.go(i, there).unwrap_or(Do::Stuck)
            }
        }
    }

    fn raid(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| !self.belongs(i, h)) else { return Do::Stuck };
        if self.agents.held[i] >= 0.9 * self.arms_full(i) {
            return Do::Done;
        }
        if self.shut(h) {
            if self.strange_home(i) == Some(h) {
                // The careful work softly at the latch while it is dark, and others break the door.
                let softly = self.light() < 0.05 && self.agents.careful[i] > 0.5;
                let softly = softly && !self.takes_food(i, self.within_reach(i, self.tile(i)));
                return self.work(i, if softly { TAKE } else { BREAK });
            }
            return self.go(i, at).unwrap_or(Do::Stuck);
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.tiles.pile[at] > 0.0 && self.can(i, TAKE) {
            return self.work(i, TAKE);
        }
        if let Some(next) = self.rob_goods(i, at) {
            return next;
        }
        if self.agents.held[i] > self.agents.goal_had[i] {
            Do::Done
        } else {
            Do::Stuck
        }
    }

    pub(super) fn chase(&mut self, i: usize) -> Do {
        if self.hunts && self.agents.goal[i] == CHASE && self.agents.goal_did[i] == 0 && self.agents.goal_since[i] >= self.tick - 1 && self.hunts_together(i) {
            return self.drive(i);
        }
        let Ok(a) = usize::try_from(self.agents.goal_row[i]) else { return Do::Stuck };
        if self.animals.uid[a] != self.agents.goal_who[i] {
            return Do::Stuck;
        }
        if self.scripted && self.animals.food[a] > 0.0 && self.animals.owner[a] < 0 {
            let foe = self.foe_animal(a);
            if self.agents.attack[i] == NO_ATTACK && self.begin_attack(i, foe).is_none() {
                self.agents.attack[i] = crate::attack::LOST;
                return Do::Stuck;
            }
            return self.next_in_attack(i);
        }
        let at = self.agents.goal_at[i] as usize;
        if self.animals.food[a] <= 0.0 {
            // What those get who brought it down together.
            let share = if self.agents.goal_had[i] > 0.0 { self.agents.goal_had[i] } else { f64::MAX };
            // It fell: where it was last seen its meat lies, if nobody was quicker.
            let there = self.animal_tile(a);
            if self.tiles.pile_look[there] == MEAT as i8 {
                self.agents.goal_at[i] = there as i32;
            }
            let at = self.agents.goal_at[i] as usize;
            if self.agents.held[i] > 0.0 && self.agents.held_look[i] != MEAT as i8 {
                return self.work(i, if self.can(i, EAT_HELD) { EAT_HELD } else { LAY_BY });
            }
            if self.agents.held[i] >= share.min(0.95 * self.arms_full(i)) {
                return Do::Done;
            }
            if let Some(next) = self.go(i, at) {
                return next;
            }
            if self.tiles.pile_look[at] == MEAT as i8 && self.can(i, TAKE) {
                return self.work(i, TAKE);
            }
            return if self.agents.held[i] > 0.0 { Do::Done } else { Do::Stuck };
        }
        if let Some((k, _)) = self.game(i) {
            if k == a {
                return self.work(i, HUNT);
            }
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        if self.sees(i, x, y, self.sight()).is_some_and(|d2| !self.escapes_eye(a, d2)) {
            let there = self.animal_tile(a);
            self.agents.goal_at[i] = there as i32;
            return self.go(i, there).unwrap_or(Do::Act(REST));
        }
        // Out of sight: to where it was last.
        self.go(i, at).unwrap_or(Do::Stuck)
    }

    fn make_fire(&mut self, i: usize, at: usize) -> Do {
        if self.tiles.fire[at] >= BURNS_WELL {
            // Where it burns already one sits down beside it.
            return self.go(i, at).filter(|_| self.agents.goal_did[i] == 0 && self.on_plan && !self.at_hand(self.ground(i), at)).unwrap_or(Do::Done);
        }
        if self.weather[0] > 0 && !self.sheltered(at) {
            return Do::Stuck;
        }
        let t = self.tile(i);
        let lit = self.agents.goal_did[i] > 0 && self.tiles.fire[at] > 0;
        let wood = self.map.wood_at(at)
            || self.has_wood(i, 1.0 / LOGS)
            || self.home_on(at).is_some_and(|h| self.homes.what[h] == 0 && self.homes.wood[h] >= 1.0 && self.belongs(i, h));
        if !wood {
            if lit {
                return Do::Done;
            }
            return self.fetch(i, Ware::Wood, ARMFUL_OF_WOOD).unwrap_or(Do::Stuck);
        }
        if t != at {
            // Where trees stand by the fire none need to be brought.
            self.now_does(i, CARRIES);
            return self.go(i, at).unwrap_or(Do::Stuck);
        }
        self.now_does(i, LIGHTS_FIRE);
        if self.hearth(i, t).is_some() {
            Do::Act(KINDLE)
        } else if lit {
            Do::Done
        } else {
            Do::Stuck
        }
    }

    fn stack_wood(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.belongs(i, h)) else { return Do::Stuck };
        if self.homes.wood[h] + 1.0 > WOODPILE || self.homes.wood[h] > self.agents.goal_had[i] + 0.5 && self.agents.goal_did[i] > 0 {
            return Do::Done;
        }
        if let Some(next) = self.fetch(i, Ware::Wood, 1.0) {
            return next;
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        self.work(i, LAY_BY)
    }

    fn tend(&mut self, i: usize, at: usize) -> Do {
        if let Some(next) = self.tend_with_team(i, at) {
            return next;
        }
        if let Some(next) = self.clear_away(i, at) {
            return next;
        }
        if let Some(next) = self.brings_dung(i, at).or_else(|| self.waters_bed(i, at)) {
            return next;
        }
        let did = self.agents.goal_did[i];
        let plant = usize::try_from(self.tiles.plant_at[at]).ok();
        let cared = plant.map_or(did > 0, |f| self.plants.care[f] > 0.97);
        let done = did >= TENDS_FOR || did > 0 && cared && self.tiles.tilled[at] > 0.9;
        // Whoever is done here may be on the way to another square already.
        if !done {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        if done {
            // The rest of the field comes next, square by square.
            // Whoever is hired keeps to what grows, and leaves new ground to those whose field it is.
            if let Some(next) = self.next_on_round(i, at).or_else(|| self.next_in_field(i, at)) {
                (self.agents.goal_at[i], self.agents.goal_did[i]) = (next as i32, 0);
                return self.go(i, next).unwrap_or(Do::Done);
            }
            return self.level_field(i, at).unwrap_or(Do::Done);
        }
        if did > 0 && !self.can(i, FARM) {
            return Do::Done;
        }
        self.work(i, FARM)
    }

    /// Whoever is hired to look after the fields goes on to whatever close by needs it next, and round again, as long as
    /// that is near enough to the place they are paid for.
    fn next_on_round(&self, i: usize, at: usize) -> Option<usize> {
        let k = self.job_of(i).filter(|&k| self.jobs.by_day[k])?;
        let (x, y) = self.map.grid.place(self.jobs.tile[k] as usize);
        let near = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            (u - x).abs().max((v - y).abs()) as f64 <= AT_THE_FIELD - 1.0
        };
        let needs = |n: usize| self.keeps_bed(n) && usize::try_from(self.tiles.plant_at[n]).is_ok_and(|f| self.plants.care[f] < CARED_WELL || self.tiles.tilled[n] < CARED_WELL);
        let free = |n: usize| self.home_on(n).is_none() && self.use_of(i, FARM, n).is_none_or(|what| self.has_room(i, what, n));
        self.nearest_around(at, AT_THE_FIELD as i32, |n| near(n) && needs(n) && free(n))
    }

    /// A home goes up until its next step stands, the hut and then the whole house, load by load. Whoever is
    /// paid for it is paid for each load.
    fn build_up(&mut self, i: usize, at: usize) -> Do {
        let home = self.home_on(at);
        if home.is_some_and(|h| !self.belongs(i, h) && self.homes.owner[h] >= 0 && self.homes.strength[h] >= WINDBREAK) {
            return Do::Stuck;
        }
        let here = self.tile(i) == at;
        let stands = home.map_or(0.0, |h| self.homes.strength[h]);
        if self.keeps_up(i) && home.is_some_and(|h| !self.wants_mending(h)) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        if home.is_some() && self.agents.goal_did[i] > 0 {
            let more = stands - self.agents.goal_had[i];
            let hired = self.agents.job[i] >= 0;
            let begun_as_hut = self.agents.goal_had[i] < SOUND_HUT - SLIGHT;
            let load_in = stands > SOUND_HUT - SLIGHT && (begun_as_hut || hired && more > 0.9 * (HOUSE - SOUND_HUT) / HOUSE_LOADS);
            let mended = self.belongs(i, home.unwrap()) && !self.needs_any_work(i, home.unwrap());
            if load_in || mended {
                return Do::Done;
            }
        }
        if let Some(next) = home.and_then(|h| self.level_for_house(i, h, at)) {
            return next;
        }
        let woods = self.map.wood_at(at);
        // Whoever is at winning a load goes back with a whole one, and not with the first chips.
        let wins = self.on_plan && self.agents.seeks[i] == 1 && !here && !woods && self.ware_of(i).is_none_or(|w| w == Ware::Wood) && self.agents.load[i] < ARMFUL_OF_WOOD;
        let brings = !wins && (self.has_wood(i, 1e-3) || self.has_blocks(i));
        if woods || brings {
            // With trees at the door nothing has to be carried.
            if let Some(next) = self.go(i, at) {
                self.now_does(i, if brings { CARRIES } else { WALKS });
                return next;
            }
        }
        if here && self.can_build(i, at) && (woods || brings) {
            return self.work(i, BUILD);
        }
        if here && (woods || brings) {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        }
        self.fetch(i, Ware::Wood, 1.0).unwrap_or(Do::Stuck)
    }

    /// Would any work on home h make it better, whatever that takes?
    fn needs_any_work(&self, _i: usize, h: usize) -> bool {
        self.homes.strength[h] < self.at_best(h) - SLIGHT || self.homes.door[h] < self.sound_door(h)
    }

    fn set_stone(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.belongs(i, h)) else { return Do::Stuck };
        let more = self.homes.strength[h] - self.agents.goal_had[i];
        if self.agents.job[i] >= 0 && more > 0.9 * (HOUSE - SOUND_HUT) / HOUSE_LOADS || self.homes.strength[h] >= self.at_best(h) {
            return Do::Done;
        }
        if let Some(next) = self.level_for_house(i, h, at) {
            return next;
        }
        if self.has_blocks(i) {
            self.now_does(i, CARRIES);
            if let Some(next) = self.go(i, at) {
                return next;
            }
            return self.work(i, BUILD);
        }
        if let Some(next) = self.sharpen_first(i, PICK) {
            return next;
        }
        if let Some(next) = self.fetch(i, Ware::Stone, 1.0) {
            return next;
        }
        if self.wants_to_make(i, Craft::Blocks) {
            return self.work(i, MAKE);
        }
        Do::Stuck
    }

    /// Whoever carries something already doesn't go back for a better edge unless it has none at all.
    pub(super) fn sharpen_first(&mut self, i: usize, least: f64) -> Option<Do> {
        let laden = self.agents.load[i] > 0.0;
        let begun = self.agents.seeks[i] == SHARPER || self.agents.tool[i] < least;
        let enough = if laden { if self.agents.goal[i] == SMITH { PICK } else { CARVES } } else if begun { 0.9 } else { least };
        self.sharpen(i, enough)
    }

    fn wall(&mut self, i: usize, at: usize) -> Do {
        let raised = self.work_on(at).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
        // A new door is hung with a load too, though the gate is no higher then.
        let ours = self.raises_ring(i, at);
        let hung = self.agents.load[i] <= 0.0 && self.ring_is_whole(i, at);
        if raised > self.agents.goal_had[i] + if ours { 0.2 } else { 0.5 } || hung {
            return Do::Done;
        }
        let enough = if ours { self.ring_takes(at).max(0.1) } else { 1.0 };
        let laden = self.agents.load[i] >= enough - 1e-6 && !self.agents.ore[i] && !self.agents.coal[i] && !(ours && self.agents.earth[i]);
        if !laden {
            return self.fetch(i, self.wall_ware(i, at), 1.0).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.steps_off_ring(i, at) {
            return next;
        }
        match self.go_on_with(i, at, LAY) {
            Some(LAY) => {
                self.now_does(i, WORKS);
                Do::Act(LAY)
            }
            Some(step) => Do::Act(step),
            None => Do::Stuck,
        }
    }

    fn make_sharp(&mut self, i: usize, at: usize) -> Do {
        if self.agents.tool[i] >= 0.99 {
            return Do::Done;
        }
        if !self.agents.came[i] {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        self.sharpen(i, 0.99).unwrap_or(Do::Done)
    }

    fn make_iron(&mut self, i: usize, _at: usize) -> Do {
        let edge = self.agents.iron[i] * self.agents.tool[i];
        if edge > self.agents.goal_had[i] + 0.05 {
            return Do::Done;
        }
        if self.ware_of(i) != Some(Ware::Ore) || self.agents.load[i] < 1.0 {
            // A pick has to last until the load is full.
            let heap = self.lies_a_heap(self.tile(i)) && self.heap_of(Ware::Ore, self.tile(i)) > 0.0;
            if !heap {
                if let Some(next) = self.sharpen_first(i, 1.5 * PICK) {
                    return next;
                }
            }
            return self.fetch(i, Ware::Ore, 1.0).unwrap_or(Do::Stuck);
        }
        if self.agents.goal_did[i] > 0 && self.agents.forged_at[i] == self.tick - 1 {
            return Do::Done;
        }
        if self.needs_smithy(i) {
            return self.puts_by(i, self.village_of(i).and_then(|v| self.storehouse(v)));
        }
        if let Some(next) = self.find_forge(i) {
            return next;
        }
        // It smelts what it carries, whatever else it could make here.
        if self.wants_to_make(i, Craft::Iron) {
            return self.work(i, MAKE);
        }
        self.free_hands_for_work(i).unwrap_or(Do::Stuck)
    }

    fn make_barrel(&mut self, i: usize, at: usize) -> Do {
        let Some(h) = self.home_on(at).filter(|&h| self.belongs(i, h)) else { return Do::Stuck };
        if self.homes.barrels[h] >= self.agents.goal_had[i] + 1.0 - 1e-6 || self.agents.seeks[i] == POTTED {
            return Do::Done;
        }
        if self.wants_pots(i, h) {
            return self.make_pots(i, at);
        }
        if self.homes.strength[h] < HUT {
            return Do::Stuck;
        }
        if self.agents.seeks[i] == SALTS || self.agents.salt[i] > 0.0 || self.wants_salt(i, h) {
            return self.salt_food(i, at);
        }
        if let Some(next) = self.sharpen_first(i, PICK) {
            return next;
        }
        if let Some(next) = self.fetch(i, Ware::Wood, 0.05) {
            return next;
        }
        self.now_does(i, CARRIES);
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Barrel) {
            return self.work(i, MAKE);
        }
        self.free_hands_for_work(i).unwrap_or(Do::Stuck)
    }

    /// Fills a pouch at the nearest salt flat and rubs it into the food at home.
    fn salt_food(&mut self, i: usize, home: usize) -> Do {
        let t = self.tile(i);
        let full = self.agents.salt[i] >= 0.99 || self.agents.salt[i] > 0.0 && self.agents.seeks[i] != SALTS;
        if full {
            self.agents.seeks[i] = 0;
            self.now_does(i, CARRIES);
            if let Some(next) = self.go(i, home) {
                return next;
            }
            return if self.wants_to_make(i, Craft::Salting) { self.work(i, MAKE) } else { Do::Done };
        }
        if let Some(next) = self.free_hands_for_work(i) {
            return next;
        }
        self.agents.seeks[i] = SALTS;
        self.now_does(i, FETCHES_SALT);
        if self.map.is_salt(t) {
            return Do::Act(HEW);
        }
        match self.salt_for(i, home) {
            Some(n) => self.go(i, n).unwrap_or(Do::Stuck),
            None => Do::Stuck,
        }
    }

    fn make_spear(&mut self, i: usize, at: usize) -> Do {
        if self.agents.spear[i] >= 0.99 {
            return Do::Done;
        }
        if let Some(next) = self.sharpen_first(i, PICK) {
            return next;
        }
        if self.ware_of(i).is_some() {
            return Do::Act(PUT_DOWN);
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        if self.wants_to_make(i, Craft::Spear) {
            return self.work(i, MAKE);
        }
        self.free_hands_for_work(i).unwrap_or(Do::Stuck)
    }

    fn make_bow(&mut self, i: usize) -> Do {
        let a = &self.agents;
        if a.bow[i] >= 0.99 && (a.points[i] < FLETCHED || a.arrows[i] + FLETCHED > QUIVER) && a.arrows[i] >= 3.0 {
            return Do::Done;
        }
        let points = a.points[i] + a.arrows[i];
        if points < 0.7 * QUIVER && a.load[i] <= 0.0 {
            // First a sharp tool and points, out of the same stones.
            if let Some(next) = self.sharpen_first(i, 0.99) {
                return next;
            }
            self.now_does(i, FETCHES_STONE);
            let t = self.tile(i);
            if self.wants_to_make(i, Craft::Tool) {
                return Do::Act(MAKE);
            }
            if !self.stones_at(t) {
                return match usize::try_from(self.map.stones[t]) {
                    Ok(n) => self.go(i, n).unwrap_or(Do::Stuck),
                    Err(_) => Do::Stuck,
                };
            }
        }
        if let Some(next) = self.fetch(i, Ware::Wood, BOW_WOOD) {
            return next;
        }
        if self.wants_to_make(i, Craft::Bow) {
            return self.work(i, MAKE);
        }
        Do::Stuck
    }
}
