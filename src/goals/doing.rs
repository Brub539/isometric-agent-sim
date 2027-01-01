//! What to do next for each goal.

use super::errands::SHARPER;
use super::*;
use crate::agent::hands::Source;
use crate::agent::weapons::Craft;
use crate::world::mines::Ware;
use crate::world::posts::POST_DONE;

/// Ticks for which one waits for an answer when courting, and for an animal or a person to come into reach.
const COURTS_FOR: i32 = 24;
/// Ticks of tending that a plant gets in one go.
const TENDS_FOR: i32 = 25;
/// Tiles around the chosen place in which one goes on picking.
const PICKS_AROUND: f64 = 4.0;
/// And from which one fetches food for somebody.
const FOOD_FROM: f64 = 8.0;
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
        if let Some(next) = self.finds_it_full(i, at) {
            return next;
        }
        let next = match self.agents.goal[i] {
            IDLE => self.idle(i, at),
            NAP => self.nap(i, at),
            WATER => self.have_water(i, at),
            MEAL => self.have_meal(i, at),
            GATHER => self.gather(i, at),
            PUT_BY => self.put_by(i, at),
            FEED => self.feeds(i),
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
            SMITH => self.make_iron(i, at),
            COOPER => self.make_barrel(i, at),
            SPEAR_MAKING => self.make_spear(i, at),
            BOW_MAKING => self.make_bow(i),
            PICK_UP => self.by_hand(i, TAKE, 1),
            EMPTY_PAIL => self.by_hand(i, POUR, 1),
            HANDIWORK => self.by_hand(i, MAKE, 12),
            UNDO => self.by_hand(i, BREAK, 4),
            GUARD => self.stand_guard(i, at),
            HAUL_WOOD => self.haul(i, at, Ware::Wood),
            HAUL_STONE => self.haul(i, at, Ware::Stone),
            HAUL_ORE => self.haul(i, at, Ware::Ore),
            COLLECT => self.collect(i, at),
            PLANT_TREES => self.plant_trees(i, at),
            MARK_LAND => self.mark_land(i, at),
            _ => Do::Done,
        };
        let next = match next {
            Do::Act(act @ 9..) if !self.may_work_here(i, act, self.tile(i)) => self.looks_elsewhere(i, act),
            next => next,
        };
        if let Do::Act(9..) = next {
            self.agents.goal_did[i] += 1;
            if matches!(GOAL_KINDS[self.agents.goal[i] as usize].1, BUILDS | CRAFTS) {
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
    fn by_hand(&mut self, i: usize, act: u8, times: i32) -> Do {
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

    fn have_water(&mut self, i: usize, at: usize) -> Do {
        if self.agents.water[i] >= 0.95 * WATER_FULL {
            return Do::Done;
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

    fn have_meal(&mut self, i: usize, at: usize) -> Do {
        if self.is_sated(i) {
            return Do::Done;
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        let at = self.tile(i);
        let lies = self.within_reach(i, at).is_some_and(|(from, food)| from != Source::Hands && food.amount > 0.02);
        if lies && !self.has_had_its_share(i) && !self.others_larder(i, at) {
            return self.work(i, EAT);
        }
        if self.agents.held[i] > 0.0 {
            return self.work(i, EAT_HELD);
        }
        if self.agents.goal_did[i] > 0 {
            Do::Done
        } else {
            Do::Stuck
        }
    }

    fn gather(&mut self, i: usize, at: usize) -> Do {
        if self.agents.goal_did[i] == 0 {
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
        if !food && self.agents.load[i] <= 0.0 && (self.agents.goal_did[i] > 0 || !self.may_lay_arms(i, at)) {
            return Do::Done;
        }
        if let Some(next) = self.go(i, at) {
            self.now_does(i, CARRIES);
            return next;
        }
        if food {
            return self.work(i, LAY_BY);
        }
        if self.agents.load[i] > 0.0 && !self.may_stack(i, at) {
            return self.work(i, PUT_DOWN);
        }
        self.work(i, LAY_BY)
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
        let robbed = self.agents.held[i] > self.agents.goal_had[i] + 0.02;
        let Some(j) = self.follows(i).filter(|_| !robbed) else {
            return if self.agents.goal_did[i] > 0 { Do::Done } else { Do::Stuck };
        };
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
        if self.agents.held[i] > self.agents.goal_had[i] {
            Do::Done
        } else {
            Do::Stuck
        }
    }

    fn chase(&mut self, i: usize) -> Do {
        let Ok(a) = usize::try_from(self.agents.goal_row[i]) else { return Do::Stuck };
        if self.animals.uid[a] != self.agents.goal_who[i] {
            return Do::Stuck;
        }
        let at = self.agents.goal_at[i] as usize;
        if self.animals.food[a] <= 0.0 {
            // It fell: where it was last seen its meat lies, if nobody was quicker.
            let there = self.animal_tile(a);
            if self.tiles.pile_look[there] == MEAT as i8 {
                self.agents.goal_at[i] = there as i32;
            }
            let at = self.agents.goal_at[i] as usize;
            if self.agents.held[i] > 0.0 && self.agents.held_look[i] != MEAT as i8 {
                return self.work(i, if self.can(i, EAT_HELD) { EAT_HELD } else { LAY_BY });
            }
            if self.agents.held[i] >= 0.95 * self.arms_full(i) {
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
        if self.sees(i, x, y, self.sight()).is_some() {
            let there = self.animal_tile(a);
            self.agents.goal_at[i] = there as i32;
            return self.go(i, there).unwrap_or(Do::Act(REST));
        }
        // Out of sight: to where it was last.
        self.go(i, at).unwrap_or(Do::Stuck)
    }

    fn make_fire(&mut self, i: usize, at: usize) -> Do {
        if self.tiles.fire[at] >= BURNS_WELL {
            return Do::Done;
        }
        if self.weather[0] > 0 && !self.sheltered(at) {
            return Do::Stuck;
        }
        let t = self.tile(i);
        let lit = self.agents.goal_did[i] > 0 && self.tiles.fire[at] > 0;
        let wood = self.map.wood_at(at)
            || self.has_wood(i, 1.0 / LOGS)
            || self.home_on(at).is_some_and(|h| self.homes.wood[h] >= 1.0 && self.belongs(i, h));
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
        if let Some(next) = self.clear_away(i, at) {
            return next;
        }
        if let Some(next) = self.go(i, at) {
            return next;
        }
        let did = self.agents.goal_did[i];
        let plant = usize::try_from(self.tiles.plant_at[at]).ok();
        let cared = plant.map_or(did > 0, |f| self.plants.care[f] > 0.97);
        if did >= TENDS_FOR || did > 0 && cared && self.tiles.tilled[at] > 0.9 {
            // The rest of the field comes next, square by square.
            if let Some(next) = self.next_in_field(i, at) {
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

    /// A home goes up until its next step stands, the hut and then the whole house, load by load. Whoever is
    /// paid for it is paid for each load.
    fn build_up(&mut self, i: usize, at: usize) -> Do {
        let home = self.home_on(at);
        if home.is_some_and(|h| !self.belongs(i, h) && self.homes.owner[h] >= 0 && self.homes.strength[h] >= WINDBREAK) {
            return Do::Stuck;
        }
        let here = self.tile(i) == at;
        let stands = home.map_or(0.0, |h| self.homes.strength[h]);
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
        let brings = self.has_wood(i, 1e-3) || self.has_blocks(i);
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
    fn sharpen_first(&mut self, i: usize, least: f64) -> Option<Do> {
        let laden = self.agents.load[i] > 0.0;
        let begun = self.agents.seeks[i] == SHARPER || self.agents.tool[i] < least;
        let enough = if laden { if self.agents.goal[i] == SMITH { PICK } else { CARVES } } else if begun { 0.9 } else { least };
        self.sharpen(i, enough)
    }

    fn wall(&mut self, i: usize, at: usize) -> Do {
        let raised = self.work_on(at).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
        if raised > self.agents.goal_had[i] + 0.5 {
            return Do::Done;
        }
        let laden = self.agents.load[i] >= 1.0 && !self.agents.ore[i];
        if !laden {
            return self.fetch(i, Ware::Wood, 1.0).unwrap_or(Do::Stuck);
        }
        self.now_does(i, CARRIES);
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
        if let Some(next) = self.go(i, at) {
            return next;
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
        if self.homes.barrels[h] >= self.agents.goal_had[i] + 1.0 - 1e-6 {
            return Do::Done;
        }
        if self.homes.strength[h] < HUT {
            return Do::Stuck;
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
