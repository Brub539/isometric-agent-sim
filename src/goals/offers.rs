//! Which goals are possible for somebody now. It says only what a body knows: that there is no making a
//! barrel without a hut, and no feeding anybody who is not there. Whether anything is wise is not said here.

use super::*;
use super::doing::FOOD_FROM;
use crate::agent::places::*;
use crate::agent::senses::{Near, Offer, Senses};
use crate::world::council::usual;
use crate::world::owners::Right;
use crate::world::mines::Ware;

/// From this age on children take part in heavy work, and before it they play, eat and follow.
pub const WORKS_FROM: i32 = 6 * LIFE_YEAR;

impl World {
    /// Which of all choices i has.
    pub fn on_offer(&self, i: usize, s: &Senses) -> [bool; CHOICES] {
        let a = &self.agents;
        let here = self.tile(i);
        let tried = |goal: u8, t: usize| {
            a.failed[i] == goal && self.tick < a.failed_until[i] && {
                let ((x, y), (fx, fy)) = (self.map.grid.place(t), self.map.grid.place(a.failed_at[i].max(0) as usize));
                (x - fx).abs().max((y - fy).abs()) <= 2
            }
        };
        let mut can = [false; CHOICES];
        for (c, &(goal, q)) in OPTIONS.iter().enumerate() {
            let t = if q == 0 { here } else { s.goals[q].max(0) as usize };
            can[c] = (q == 0 || s.goals[q] >= 0) && self.could(i, goal, q, t, s) && !tried(goal, t) && self.is_free_for(i, goal, q, t);
        }
        // Going on is no new beginning: it only takes that nothing has ended it.
        can[GO_ON] = s.goals[AT_IT] >= 0;
        for (j, &goal) in ON_GROUND.iter().enumerate() {
            for (k, n) in s.near.iter().enumerate().take(SITES) {
                can[site_choice(j, k)] = n.can[j] && !tried(goal, n.tile as usize);
            }
        }
        for (k, work) in s.work.iter().enumerate() {
            can[FIRST_OFFER + k] = !tried(work.goal, self.jobs.tile[work.job as usize] as usize);
        }
        can[0] = true;
        self.leave_to_others(i, &mut can);
        can
    }

    /// Is there a place for i at what this goal is about? What is full is not offered: a body sees that. Out of its
    /// sight it can't know.
    fn is_free_for(&self, i: usize, goal: u8, q: usize, t: usize) -> bool {
        if !self.has_limits {
            return true;
        }
        let home = self.home_on(t);
        let what = match goal {
            MEAL | GATHER if home.is_none() => self.food_use(t),
            TEND => return self.use_of(i, FARM, t).is_none_or(|what| self.has_room(i, what, t) || self.another_like(i, TEND, t).is_some()),
            WATER if q == 0 => return true, // it goes along the shore
            SETTLE | MASON => self.use_of(i, BUILD, t),
            IDLE | NAP if home.is_none() && self.tiles.fire[t] > 0 => Some(AT_FIRE),
            IDLE | NAP | MEAL | PUT_BY if q == LIVE_AT => return home.is_none_or(|h| self.finds_place_at_home(i, h)),
            _ => None,
        };
        what.is_none_or(|what| self.has_room(i, what, t) || self.is_dying_for(i, what))
    }

    fn own_home(&self, i: usize, t: usize) -> Option<usize> {
        self.home_on(t).filter(|&h| self.belongs(i, h) && self.homes.owner[h] >= 0)
    }

    fn could(&self, i: usize, goal: u8, q: usize, t: usize, s: &Senses) -> bool {
        let a = &self.agents;
        let here = q == 0;
        let worker = a.age[i] >= WORKS_FROM;
        let own = || self.own_home(i, t);
        let who = || usize::try_from(s.who[q]).ok();
        let sharp = a.tool[i] >= PICK;
        let stones = self.map.stones[self.tile(i)] >= 0 || self.stones_at(self.tile(i));
        let has_wood = || self.map.wood[self.tile(i)] >= 0 || self.has_wood(i, 0.05);
        let hungry = a.gut[i] < 0.9 * GUT * a.mass[i] && a.energy[i] + a.broth[i] < 0.98 * a.cap[i];
        match goal {
            IDLE => true,
            NAP => {
                let bed = here || q != LIVE_AT || self.home_on(t).is_some_and(|h| self.belongs(i, h));
                bed && self.set.has(SLEEPING)
                    && a.tired[i] >= if self.light() < 0.05 { DROWSY_IN_THE_DARK } else { DROWSY }
                    && (!here || !self.in_water(i, t))
            }
            WATER if q == LIVE_AT => self.has_buckets && a.water[i] < 0.9 * WATER_FULL && own().is_some() && self.water_kept(t).0 > 0.1,
            WATER => {
                let thirsty = a.water[i] < 0.9 * WATER_FULL;
                thirsty && (!here || a.pail[i] > 0.0 || a.skin[i] > 0.0 || self.drinks_from(i, t).is_some() || self.stands_water(i).is_some())
            }
            MEAL if here => hungry && (self.can(i, EAT) && !self.others_table(i, t) || self.can(i, EAT_HELD) || self.eats_aboard(i)),
            MEAL if q == LIVE_AT => hungry && (self.tiles.pile_dry[t] <= MOSTLY || self.needs_grain(i)) && own().is_some() && s.places[q][P_FOOD_WAS] + s.places[q][P_STORE] > 0.0,
            MEAL => hungry && !self.others_table(i, t),
            GATHER => {
                let room = a.held[i] < 0.8 * self.arms_full(i);
                let has = if here { self.takes_food(i, self.within_reach(i, t)) } else { true } && !self.others_larder(i, t);
                room && has && self.light() > 0.05 && !(here && self.own_home(i, t).is_some())
            }
            PUT_BY => {
                let laden = a.held[i] > 0.0 || a.load[i] > 0.0;
                let armed = self.may_lay_arms(i, t);
                let fits = a.held[i] <= 0.0 || self.may_store(i, t);
                laden && fits && (here || q == STORE_AT && a.held[i] > 0.0 || own().is_some()) || here && armed && own().is_some()
            }
            COLLECT if CORE_AT.contains(&q) => self.finds_iron(i, t).is_some(),
            SMITH if CORE_AT.contains(&q) => self.could_smith(i, t, sharp || stones),
            COLLECT => {
                let due = self.home_on(t).and_then(|h| self.store_of(h)).map_or(0.0, |v| self.allowance(i, v));
                due > 0.2 && a.held[i] < 0.5 * self.arms_full(i)
            }
            FEED => {
                let takes = |j: usize| a.gut[j] < 0.9 * GUT * a.mass[j] && a.energy[j] + a.broth[j] < 0.95 * a.cap[j];
                // Food that it sees may belong to others, or have no room left beside it.
                let sees = || s.places[1..].iter().any(|p| p[P_PLANT..P_PLANT + 9].iter().any(|&v| v > 0.0));
                worker && who().is_some_and(takes) && (a.held[i] > 0.1 || sees() && self.finds_food(i, FOOD_FROM))
            }
            VISIT => who().is_some(),
            COURT => {
                let mate = a.mate[i];
                let there = if here { mate >= 0 && self.could_conceive(i) } else { mate >= 0 && s.who[q] == mate };
                a.ready[i] && there
            }
            EXPLORE => true,
            ATTACK => {
                let j = if here { self.enemy(i).map(|e| e.0) } else { who() };
                self.set.has(FIGHTING) && worker && j.is_some()
            }
            // Nobody sets out to rob a home of nothing.
            RAID => self.set.has(RAIDS) && worker && self.worth_robbing(t),
            CHASE => {
                let game = if here { self.wild_neighbour(i) } else { usize::try_from(s.prey).ok() };
                worker && game.is_some_and(|a| self.is_game(i, a) && self.would_hunt(i, a))
            }
            LIGHT_FIRE => {
                let dry = self.weather[0] <= 0 || self.sheltered(t);
                let ground = self.map.kind[t] > FRESH && !self.tiles.wet[t];
                let low = self.tiles.fire[t] < FUEL_FULL / 2;
                self.set.has(FIRE) && worker && dry && ground && low && has_wood() && (here || own().is_some())
            }
            FIREWOOD => worker && has_wood() && own().is_some_and(|h| self.homes.what[h] == 0 && self.homes.wood[h] + 2.0 <= WOODPILE),
            TEND => {
                let grows = self.tiles.plant_at[t] >= 0 && !self.among_graves(t);
                self.set.has(FARMING) && worker && if here { self.can(i, FARM) } else { grows && s.places[q][P_RECALLED] == 0.0 } && self.field_wants_hands(t)
            }
            SETTLE if here => self.could_settle(i, t),
            SETTLE => {
                let empty = self.home_on(t).is_some_and(|h| self.homes.owner[h] < 0 && self.homes.what[h] == 0);
                worker && has_wood() && (empty || own().is_some_and(|h| self.lacks_wood(h)))
            }
            MASON => {
                let stone = self.map.quarry[self.tile(i)] >= 0 || self.ware_of(i) == Some(Ware::Stone);
                let wants = own().is_some_and(|h| self.homes.what[h] == 0 && (HUT..self.at_best(h) - SLIGHT).contains(&self.homes.strength[h]));
                worker && wants && stone && (sharp || stones)
            }
            TOOL => worker && a.tool[i] < 0.8 && (a.iron[i] <= 0.0 || a.tool[i] < CARVES) && if here { self.stones_at(t) } else { true },
            SMITH => {
                let ore = self.ware_of(i) == Some(Ware::Ore) || self.lies_a_heap(t) && self.heap_of(Ware::Ore, t) > 0.0;
                let ground = if here { ore || self.map.vein[t] == t as i32 } else { true };
                self.set.has(WALLS) && worker && ground && (sharp || stones || ore) && has_wood()
            }
            COOPER => {
                let hut = own().filter(|&h| self.homes.strength[h] >= HUT && self.homes.what[h] == 0);
                let barrel = hut.is_some_and(|h| self.homes.barrels[h] < BARRELS);
                // Salt does the same as a barrel, without wood.
                let salt = hut.is_some_and(|h| self.wants_salt(i, h));
                let pots = own().is_some_and(|h| self.wants_pots(i, h));
                worker && (salt || pots || barrel && (sharp || stones) && has_wood())
            }
            SPEAR_MAKING => self.arms(i, sharp, stones) && a.spear[i] < 0.6 && self.map.trees_at(t),
            BOW_MAKING => self.arms(i, sharp, stones) && stones && (a.bow[i] < 0.6 || a.arrows[i] < 3.0),
            PICK_UP => self.takes_else(i, t),
            BRING_WATER if here && !(self.has_buckets && own().is_some()) => self.can_pour(i),
            BRING_WATER if !self.has_buckets || !worker => false,
            BRING_WATER if s.places[q][P_PLANT..P_PLANT + 8].iter().any(|&v| v > 0.0) && self.home_on(t).is_none() => {
                self.tiles.plant_at[t] >= 0 && self.tiles.moist[t] < THIRSTY_GROUND && a.bucket[i] > 0.0
            }
            BRING_WATER => {
                let keeps = q == STORE_AT || own().is_some();
                let (water, n) = self.water_kept(t);
                keeps && (n < BY_A_HOME || water + 0.3 < n as f64) && self.could_have_bucket(i)
            }
            ANSWER_FIRE => {
                let others = || s.places[q][P_OTHERS] > 0.0;
                self.has_buckets && worker && self.burns_by(t) && (self.could_have_bucket(i) || others())
            }
            HANDIWORK => {
                use crate::agent::weapons::Craft::{Blocks, Bucket, Pack, Shield};
                self.set.has(TOOLS) && matches!(self.craft(i, t), Some(Blocks | Bucket | Shield | Pack))
            }
            BURY | BURY_IN_BEAST | CARRY_OFF => {
                let borne = usize::try_from(a.bears[i]).ok().filter(|_| here);
                let body = borne.or_else(|| self.body_on(t)).filter(|_| self.may_see_to_bodies(i));
                body.is_some_and(|b| match goal {
                    BURY => true,
                    BURY_IN_BEAST => self.beast_for(b).is_some(),
                    _ => self.near_homes(t),
                })
            }
            PLANT_TREES => worker && has_wood() && self.wants_trees(t),
            MINE => s.places[q][P_FUEL..=P_TREASURE].iter().any(|&v| v > 0.0) && self.could_dig(i),
            SHORE_UP | LAY_TRACK => {
                let open = self.below.doors.iter().filter(|d| d.open && d.tile as usize == t);
                worker && has_wood() && open.into_iter().any(|d| if goal == SHORE_UP { d.bare > 0 } else { d.trail > 0 })
            }
            JOIN => worker && who().is_some_and(|j| self.may_join(i, j) || self.may_hand(i, j)),
            BUILD_BOAT => {
                let b = self.boat_for(i);
                // Whoever sees only the boats of others may want one too.
                let free = b.is_none_or(|b| self.boat_right(i, b) == Right::Theirs || self.wants_work(b));
                self.boating && worker && free && !(b.is_none() && self.boat_is_out(i)) && (sharp || stones) && has_wood() && self.aboard(i).is_none()
            }
            LOAD_BOAT => {
                let ours = |b: usize| {
                    self.boat_right(i, b) != Right::Theirs
                        && self.boats.parts[b][HULL] >= 1.0
                        && self.cargo(b) + 0.3 < self.able(b).room
                };
                let what = match q {
                    _ if here => a.load[i] > 0.0 && !a.earth[i] || a.held[i] > 0.0,
                    LIVE_AT => own().is_some_and(|h| {
                        s.places[q][P_FOOD_WAS] + s.places[q][P_STORE] > 0.0 || self.homes.barrels[h] >= 1.0
                    }),
                    BUILD_AT => has_wood(),
                    STONES_AT => sharp && self.map.quarry[t] >= 0,
                    _ => a.held[i] < 0.8 * self.arms_full(i) && self.light() > 0.05,
                };
                let goes = |b: usize| (0..a.len()).any(|j| j != i && a.vessel[j] == self.boats.number[b] && matches!(a.goal[j], SAIL | FISHING) && a.energy[j] > 0.0);
                worker && what && self.boat_for(i).is_some_and(|b| ours(b) && !goes(b))
            }
            UNLOAD_BOAT => {
                worker
                    && self.boat_for(i).is_some_and(|b| {
                        self.to_unload(i, b) > 0.05 && self.boat_right(i, b) != Right::Theirs
                    })
            }
            FISHING => worker && self.could_fish(i),
            MAKE_PEN | KEEP_ANIMALS | SLAUGHTER => worker && own().is_some() && self.could_husband(i, goal, t),
            DRIVE => worker && (q != ANIMAL || s.prey >= 0) && self.could_drive(i),
            BREAK_IN => worker && own().is_some() && self.could_break_in(i),
            BRING_ANIMAL => worker && usize::try_from(s.prey).is_ok_and(|k| self.may_be_herded(i, k)),
            UNDO => self.set.has(RAIDS) && self.piece_at_hand(i).is_some(),
            RAISE | BURN_COAL | SOUND_ALARM | MAKE_DRUM | GUARD => self.could_for_village(i, goal, q, t),
            _ => false,
        }
    }

    fn arms(&self, i: usize, sharp: bool, stones: bool) -> bool {
        self.set.has(WEAPONS) && self.agents.age[i] >= WORKS_FROM && (sharp || stones)
    }

    fn lacks_wood(&self, h: usize) -> bool {
        self.homes.what[h] == 0 && (self.homes.strength[h] < self.at_best(h) - SLIGHT || self.homes.door[h] < self.sound_door(h))
    }

    /// Could i begin a home on this tile, or go on with its own?
    fn could_settle(&self, i: usize, t: usize) -> bool {
        let a = &self.agents;
        let dry = self.map.kind[t] > FRESH && self.map.kind[t] != SNOW;
        let wood = self.map.wood[t] >= 0 || self.has_wood(i, 0.05);
        let housed = usize::try_from(a.home[i]).ok().filter(|&own| own != t && !self.crowded_out(i)).map_or(0.0, |own| self.roof(own));
        let free = match self.home_on(t) {
            Some(h) if self.belongs(i, h) && self.homes.owner[h] >= 0 => housed <= 0.0 && self.lacks_wood(h),
            Some(h) => self.homes.what[h] == 0 && housed < self.homes.strength[h] && self.guards(h) == 0 && !self.shut(h),
            None => housed < HUT && self.may_begin_home(t),
        };
        self.set.has(HOMES) && a.age[i] >= WORKS_FROM && dry && wood && free
    }

    /// Is there room for a home on tile t? A body that looks at a place sees that.
    pub fn may_begin_home(&self, t: usize) -> bool {
        if self.homes_are_enough(t) || self.takes_no_more(OF_HOMES, t) || self.takes_no_more(OF_BEGUN_HOMES, t) {
            return false;
        }
        if self.on_grid {
            // Whoever would live by a field gets a place beside it.
            self.on_plan && self.has_lot(t) || self.could_found(t) || self.is_field(t) && self.best_plot(A_WINDBREAK, t, FITS_WITHIN, None).is_some()
        } else {
            self.tiles.work[t] < 0
        }
    }

    /// Some tiles near by, drawn by lot: ground to build on. With another draw each time everybody gets to
    /// see many places, and a mind can wait for a good one.
    pub fn look_for_ground(&self, i: usize, here: usize, out: &mut Senses) {
        let a = &self.agents;
        if a.age[i] < ADULT / 2 || self.map.wood[here] < 0 && a.load[i] <= 0.0 {
            return;
        }
        let homeless = usize::try_from(a.home[i]).map_or(true, |t| self.roof(t) < HUT) || self.crowded_out(i);
        let walls = self.set.has(WALLS);
        let (x, y) = self.map.grid.place(here);
        let side = 2 * SITE_REACH + 1;
        // Chance without the dice of the world, so that looking changes nothing.
        let mut lot = (a.uid[i] as u64) << 32 ^ self.tick as u64 ^ 0x9E37_79B9_7F4A_7C15;
        let mut seen = [usize::MAX; SITES];
        let mut n = 0;
        for _ in 0..2 * SITES {
            lot = (lot ^ lot >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            lot = (lot ^ lot >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
            lot ^= lot >> 31;
            let (dx, dy) = ((lot % side as u64) as i32 - SITE_REACH, (lot >> 20) as i32 % side);
            let dy = dy.rem_euclid(side) - SITE_REACH;
            let Some(t) = self.map.grid.tile(x + dx, y + dy) else { continue };
            if t == here || seen[..n].contains(&t) || !self.clear_view(here, t) {
                continue;
            }
            let ground = self.map.kind[t] > FRESH && self.map.kind[t] != SNOW;
            let settle = homeless && ground && self.home_on(t).is_none() && self.may_begin_home(t);
            let wall = walls && self.may_wall(i, t);
            let post = self.may_post(i, t);
            let core = self.weigh_core_ground(i, t);
            if !settle && !wall && !post && !core {
                continue;
            }
            let mut place = [0.0; PLACE];
            let steps = dx.abs().max(dy.abs());
            self.see_near(i, here, t, 6.0 / (6.0 + steps as f32), &mut place);
            place[P_WOOD] = self.map.wood_at(t) as u8 as f32;
            place[P_OTHERS] = self.others_at(i, t);
            if core {
                self.see_core_ground(i, t, &mut place);
            }
            out.near.push(Near { tile: t as u32, place, can: [settle, wall, post, false, core] });
            seen[n] = t;
            n += 1;
            if n == SITES {
                return;
            }
        }
    }

    /// The store of its village, or of the one that owes it something, wherever that is: people know the way.
    /// And the nearest offers of work that it could take.
    pub fn sense_village(&self, i: usize, here: usize, out: &mut Senses) {
        self.offer_tie(i, here, out);
        if !self.set.has(VILLAGES) || self.villages.tile.is_empty() {
            return;
        }
        let a = &self.agents;
        let owes = usize::try_from(a.owed_by[i]).ok().filter(|_| a.owed[i] > 0.0);
        if let Some(v) = owes.or(self.village_of(i)).filter(|&v| self.storehouse(v).is_some()) {
            let t = self.villages.tile[v] as usize;
            let near = self.offer(out, STORE_AT, (i, here), t, t == here || self.clear_view(here, t));
            let due = if a.owed_by[i] == v as i32 { a.owed[i] } else { 0.0 };
            let place = &mut out.places[STORE_AT];
            place[P_DUE] = near * (due / 4.0).min(1.0) as f32;
            place[P_SPARE] = near * ((self.allowance(i, v) - due) / RATION).clamp(0.0, 1.0) as f32;
            self.see_smoke_and_water(i, t, near, place);
        }
        let mut works: Vec<(f64, usize)> = (0..self.jobs.len())
            .filter(|&k| self.jobs.number[k] >= 0 && self.can_be_hired(i, k))
            .map(|k| (self.cost(i, here, self.jobs.tile[k] as usize), k))
            .collect();
        works.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
        // One chore is enough to ask somebody about whose work that isn't. They lie close by, and would hide everything else.
        let (own, mut asked) = (a.trade[i] == UPKEEP as i8, false);
        works.retain(|w| own || !self.jobs.upkeep[w.1] || !std::mem::replace(&mut asked, true));
        for (cost, k) in works.into_iter().take(OFFERS) {
            let t = self.jobs.tile[k] as usize;
            let mut place = [0.0; PLACE];
            self.see_near(i, here, t, nearness(cost), &mut place);
            place[P_WOOD] = self.map.wood_at(t) as u8 as f32;
            place[P_OTHERS] = self.others_at(i, t);
            self.whose_there(i, t, 1.0, &mut place);
            self.see_pay(i, k, self.jobs.offers[k], &mut place);
            self.see_core(i, t, nearness(cost), &mut place);
            if self.jobs.goal[k] == RAISE {
                if self.raises_at(t) < ALONE {
                    place[P_CORES + self.raises_at(t)] = 1.0;
                }
            }
            if let Some(j) = self.row_of(self.jobs.by[k]).filter(|_| self.standing) {
                (place[P_LIKED_ONE], place[P_AWE]) = (self.likes(i, j), self.awe(i, j));
            }
            out.work.push(Offer { job: k as u32, goal: self.jobs.goal[k], place });
        }
    }

    /// A helper knows where its master is about, and a master where its helper is.
    fn offer_tie(&self, i: usize, here: usize, out: &mut Senses) {
        if !self.trades {
            return;
        }
        let near = |j: &usize| self.apart2(i, *j) <= TIE_REACH * TIE_REACH && self.tile(*j) != here;
        let other = self.master_of(i).filter(near);
        let Some(j) = other.or_else(|| self.helpers_of(i).filter(near).min_by(|&a, &b| self.apart2(i, a).total_cmp(&self.apart2(i, b)))) else { return };
        let there = self.tile(j);
        let near = self.offer(out, TIE_AT, (i, here), there, self.clear_view(here, there));
        self.describe(i, j, near, &mut out.places[TIE_AT]);
        out.who[TIE_AT] = j as i32;
    }

    /// What job k brings i for this wage, and how long i would take: whoever is good at it is done sooner. Work that is
    /// paid in turns is worth most to those who still wait for a home.
    fn see_pay(&self, i: usize, k: usize, wage: f64, place: &mut [f32; PLACE]) {
        let (a, goal) = (&self.agents, self.jobs.goal[k]);
        let housed = usize::try_from(a.home[i]).is_ok_and(|t| self.roof(t) >= HUT);
        let worth = if self.jobs.turns[k] && housed { HAS_ALL } else { 1.0 };
        // To mend or put away something takes no longer than to bring something.
        let (goal, trade) = if self.jobs.upkeep[k] { (CARRY, Some(UPKEEP)) } else { (goal, self.trade_in(goal)) };
        let pace = trade.map_or(1.0, |trade| self.skill_pace(i, trade));
        place[P_PAY] = (worth * wage / 4.0).min(1.5) as f32;
        place[P_TAKES] = (usual(goal).0 / pace / 200.0).min(1.5) as f32;
        place[P_BY_TIME] = self.jobs.by_day[k] as u8 as f32;
    }

    /// Whose the home or the heap of food on tile t is, as far as i is concerned.
    fn whose_there(&self, i: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        let whose = match self.home_on(t) {
            Some(h) => self.whose_home(h),
            None if self.tiles.pile_look[t] >= 0 => self.whose_heap(t),
            None => {
                let grows = self.tiles.plant_at[t] >= 0 || self.map.trees_at(t);
                place[P_OTHERS_OWN] = if grows { near * self.grows_for_others(i, t) } else { 0.0 };
                return;
            }
        };
        match self.right(i, whose) {
            Right::Free => {}
            Right::Mine | Right::OurFamilys | Right::OurCrafts => place[P_FAMILYS] = near,
            Right::OurVillages => place[P_VILLAGES] = near,
            Right::Theirs => place[P_OTHERS_OWN] = near,
        }
    }

    /// Is there room for a load of wood on this tile?
    fn may_wall(&self, i: usize, t: usize) -> bool {
        let loads = self.work_on(t).map_or(0.0, |k| self.works.wood[k] + self.works.stone[k]);
        let rock = self.ware_of(i) == Some(Ware::Stone);
        let wood = self.work_on(t).map_or(0.0, |k| self.works.wood[k]);
        loads + 1.0 <= MOST_LOADS + 0.5 && (rock || wood + 1.0 <= MOST_WOOD + 0.5) && self.may_raise(i, t) && (self.work_on(t).is_some() || !self.takes_no_more(OF_WALLS, t))
    }

    /// How many others are at something on this tile, 1 for many.
    pub fn others_at(&self, i: usize, t: usize) -> f32 {
        let mine = (self.agents.goal_at[i] == t as i32) as u16;
        (self.aimed[t].saturating_sub(mine) as f32 / 3.0).min(1.0)
    }

    /// What i is at, in the words of any place, and what it feels about that.
    pub fn sense_goal(&self, i: usize, here: usize, why: u8, out: &mut Senses) {
        let a = &self.agents;
        let me = &mut out.me;
        me[S_WHY + why as usize] = 1.0;
        me[S_SINCE] = ((self.tick - a.goal_since[i]) as f32 / 100.0).min(1.0);
        (me[S_BOLD], me[S_PATIENT], me[S_CAREFUL]) = (a.bold[i] as f32, a.patient[i] as f32, a.careful[i] as f32);
        for trade in 0..FELT_TRADES {
            me[S_TRADES + trade] = a.practice[i][trade] as f32;
        }
        for q in 0..AT_IT {
            let Ok(t) = (if q == 0 { Ok(here) } else { usize::try_from(out.goals[q]) }) else { continue };
            let near = if q == 0 { 1.0 } else { out.places[q][P_NEAR] };
            let place = &mut out.places[q];
            place[P_OTHERS] = near * self.others_at(i, t);
            self.whose_there(i, t, near, place);
            if let Some(owner) = usize::try_from(out.prey).ok().filter(|_| q == ANIMAL).map(|a| self.animals.owner[a]).filter(|&o| o >= 0) {
                place[if owner == a.house[i] { P_FAMILYS } else { P_OTHERS_OWN }] = near;
            }
            if self.lies_a_heap(t) {
                place[P_HEAP_WOOD] = near * self.tiles.heap_wood[t].min(1.0) as f32;
                place[P_HEAP_STONE] = near * self.tiles.heap_stone[t].min(1.0) as f32;
                place[P_HEAP_ORE] = near * self.tiles.heap_ore[t].min(1.0) as f32;
            }
            if let Some(h) = self.own_home(i, t) {
                place[P_LACKS] = near * ((self.at_best(h) - self.homes.strength[h]).max(0.0) / HOUSE) as f32;
            }
            if let Ok(j) = usize::try_from(out.who[q]) {
                place[P_WOOS] = near * (a.wants[j] > 0) as u8 as f32;
                if a.asleep[j] <= 0 {
                    place[P_IS_AT + GOAL_KINDS[a.goal[j] as usize].1 as usize] = near;
                }
            }
        }
        if !matches!(why, DONE | STUCK) && a.goal_at[i] >= 0 {
            let t = a.goal_at[i] as usize;
            self.offer(out, AT_IT, (i, here), t, t == here || self.clear_view(here, t));
            if let Some(j) = self.goal_person(i) {
                let near = out.places[AT_IT][P_NEAR];
                self.describe(i, j, near, &mut out.places[AT_IT]);
                out.who[AT_IT] = j as i32;
            }
            let place = &mut out.places[AT_IT];
            place[P_AT_IT] = 1.0;
            place[P_DONE] = self.progress(i) as f32;
            if let Some(k) = self.job_of(i) {
                self.see_pay(i, k, a.wage[i], place);
            }
            out.goals[AT_IT] = t as i32;
            out.at = a.goal[i];
        }
    }
}
