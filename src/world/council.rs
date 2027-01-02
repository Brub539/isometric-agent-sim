//! What a village does as one, by custom: people who live around an empty hut make it their store, and
//! whoever they trust most looks at what is missing and offers work for it. Nobody has to take any, and nobody
//! has to bring anything. This much is written; whether it is of use to them people find out by themselves.

use super::below::ways::Door;
use super::goods::Spot;
use super::owners::Whose;
use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

/// Ticks that a piece of work takes at the place itself, and what is paid for it at most, in biomass.
pub fn usual(goal: u8) -> (f64, f64) {
    match goal {
        SETTLE => (130.0, 3.0),
        RAISE | MAKE_DRUM => (60.0, 1.6),
        BURN_COAL => (200.0, 4.0),
        SMITH => (150.0, 2.5),
        COOPER => (90.0, 2.5),
        BURY_IN_BEAST => (180.0, 3.0),
        FIREWOOD | CARRY | WALL | PLANT_TREES => (50.0, 1.4),
        HAUL_STONE | HAUL_ORE | MASON => (90.0, 2.5),
        ANSWER_FIRE => (60.0, 2.5),
        BRING_WATER => (60.0, 0.8),
        SHORE_UP | LAY_TRACK => (90.0, 2.0),
        MINE => (240.0, 4.5),
        _ => (SHIFT, 5.0),
    }
}

/// What is carried for a village, in the order in which that is looked at.
pub(super) const BROUGHT: [Good; 6] = [Good::Wood, Good::Food, Good::Salt, Good::Barrel, Good::Ore, Good::Coal];

/// The trade that a piece of work takes, if it takes any, where mining and guarding are trades. See `World::trade_in`.
pub fn trade_of(goal: u8) -> Option<usize> {
    match goal {
        SETTLE | COOPER | WALL | SPEAR_MAKING | BOW_MAKING | MARK_LAND | RAISE | MAKE_DRUM => Some(WOODWORK),
        MASON | TOOL => Some(STONEWORK),
        MINE | SHORE_UP | LAY_TRACK => Some(MINING),
        GUARD => Some(GUARDING),
        SMITH | BURN_COAL => Some(IRONWORK),
        TEND | PLANT_TREES => Some(FIELDWORK),
        CHASE => Some(HUNTING),
        CARRY | FIREWOOD | HAUL_STONE | HAUL_ORE | BRING_WATER => Some(HAULING),
        _ => None,
    }
}

impl World {
    /// The trade that a piece of work takes here, if it takes any.
    pub fn trade_in(&self, goal: u8) -> Option<usize> {
        match goal {
            MINE if !self.miners => Some(STONEWORK),
            SHORE_UP | LAY_TRACK if !self.miners => None,
            GUARD if !self.guards => None,
            _ => trade_of(goal),
        }
    }

    /// A custom of those who can have villages at all: where enough families live around a hut that nobody owns,
    /// it is the store of all of them from then on.
    pub(crate) fn found_villages(&mut self) {
        if !self.set.has(VILLAGES) || self.tick % self.every(VILLAGE_EVERY) != 0 {
            return;
        }
        let fit = |h: usize| if self.homes.what[h] > 0 { self.is_sound(h, 0) } else { self.homes.strength[h] >= HUT };
        let empty = |h: &usize| self.homes.owner[*h] < 0 && self.homes.village[*h] < 0 && fit(*h);
        for h in (0..self.homes.len()).filter(empty).collect::<Vec<_>>() {
            let (x, y) = self.map.grid.centre(self.homes.tile[h] as usize);
            let far = |t: u32| {
                let (vx, vy) = self.map.grid.centre(t as usize);
                (vx - x).hypot(vy - y)
            };
            let v = &self.villages;
            if (0..v.len()).any(|k| v.number[k] >= 0 && far(v.tile[k]) < 2.0 * VILLAGE_REACH) {
                continue;
            }
            let a = &self.agents;
            let near = |i: &usize| (a.x[*i] - x).hypot(a.y[*i] - y) <= VILLAGE_REACH / 2.0;
            let grown = |i: &usize| a.energy[*i] > 0.0 && a.age[*i] >= ADULT && a.village[*i] < 0;
            let people: Vec<usize> = (0..a.len()).filter(|i| grown(i) && near(i)).collect();
            let mut families: Vec<i32> = people.iter().map(|&i| a.house[i]).collect();
            families.sort_unstable();
            families.dedup();
            if people.len() < FOUNDERS || families.len() < FOUNDING_FAMILIES {
                continue;
            }
            // Whoever is known best by the others speaks for all of them.
            let trust = |i: usize| people.iter().filter(|&&j| j != i).map(|&j| self.follows_word_of(j, i)).sum::<f32>();
            let first = people.iter().copied().max_by(|&i, &j| trust(i).total_cmp(&trust(j)).then(j.cmp(&i)));
            if let Some(i) = first {
                self.found_village(i, h);
            }
        }
    }

    /// The planner looks at what the village lacks, the most pressing first, and offers work for it: a grave for
    /// the dead that lie about, barrels for food
    /// that would spoil, a hut for those who have none, a sound store, goods where they are of use, and young trees.
    /// It is paid with food where the store has some to spare, and in turns where it hasn't.
    pub fn see_to_village(&mut self, v: usize, pay: f64) {
        // A fire cannot wait for its turn.
        let (planner, board) = (self.row_of(self.villages.planner[v]), self.board_of(v));
        if let Some(i) = planner.filter(|_| self.has_buckets && self.storehouse(v).is_some()) {
            if self.offer_for_fire(v, i, pay, &board) {
                return;
            }
        }
        if let Some(i) = planner.filter(|&i| self.maintains && self.storehouse(v).is_some() && (self.looks_around(v, i) || self.maintainer_looks(v))) {
            self.point_out_chores(v, i, pay);
        }
        if self.has_planners && self.sides {
            return self.sides_offer(v, pay);
        }
        // What one has seen one tells all at once.
        for _ in 0..LOOKS_AT_ONCE {
            if !self.offers_more(v, pay) {
                return;
            }
        }
    }

    /// The planner i offers to have the body that lies nearest to the store laid into an animal's and buried, where
    /// there is one for it. Nobody is paid for a plain grave.
    pub(super) fn offers_burial(&mut self, v: usize, i: usize, board: &[usize], pay: f64) -> Option<usize> {
        let graves = board.iter().filter(|&&k| self.jobs.goal[k] == BURY_IN_BEAST).count();
        if !self.decays || !self.burials_paid || self.has_diggers(v) || matches!(self.custom, LEFT_LYING | PLAIN_GRAVES) || graves >= BURIALS_OFFERED {
            return None;
        }
        let (x, y) = self.map.grid.centre(self.villages.tile[v] as usize);
        let far = |b: usize| {
            let (bx, by) = self.map.grid.centre(self.lies_at(b));
            (bx - x).hypot(by - y)
        };
        let open = |b: &usize| {
            let uid = self.bodies.uid[*b];
            let meant = (0..self.jobs.len()).any(|k| self.jobs.goal[k] == BURY_IN_BEAST && self.jobs.person[k] == uid);
            self.can_be_laid_to_rest(*b) && self.bodies.by[*b] < 0 && far(*b) <= VILLAGE_REACH && !meant && !(self.carries_on && self.has_a_bearer(*b, usize::MAX))
        };
        let Some(b) = self.unburied().filter(open).min_by(|&b, &c| far(b).total_cmp(&far(c)).then(b.cmp(&c))) else { return None };
        let (uid, t) = (self.bodies.uid[b], self.lies_at(b));
        let k = self.offer_work(i, BURY_IN_BEAST, t, None, pay * usual(BURY_IN_BEAST).1, false, 1);
        if let Some(k) = k {
            self.jobs.person[k] = uid;
        }
        k
    }

    /// All the work that village v offers.
    pub(super) fn board_of(&self, v: usize) -> Vec<usize> {
        (0..self.jobs.len()).filter(|&k| self.jobs.village[k] == v as i32 && self.jobs.number[k] >= 0).collect()
    }

    /// Whoever is at the store of village v or in its hall sees what goes on. From afar one hears of it now and then, and asleep not at all.
    pub(super) fn looks_around(&self, v: usize, i: usize) -> bool {
        let (x, y) = self.map.grid.centre(self.villages.tile[v] as usize);
        let there = (x - self.agents.x[i]).hypot(y - self.agents.y[i]) <= AT_WORK || self.is_at_office(i, v);
        // And whoever brings word that something is done is heard at once.
        let told = self.news && self.tick - self.villages.told[v] <= COUNCIL_EVERY;
        self.agents.asleep[i] <= 0 && (there || told || self.tick % SEES_FROM_AFAR < COUNCIL_EVERY)
    }

    /// To those who run village v from its store or its hall: a place there by the day.
    pub(super) fn offer_seats(&mut self, v: usize, i: usize, board: &[usize], pay: f64, turns: bool) {
        let seats = self.stewards_of(v);
        for s in seats {
            // To keep the store and see to the work is work too, and has its own reward.
            if board.iter().any(|&k| self.jobs.goal[k] == GUARD && self.jobs.person[k] == self.agents.uid[s]) {
                continue;
            }
            if !self.has_centers && board.iter().any(|&k| self.jobs.goal[k] == GUARD && self.jobs.person[k] >= 0) {
                continue;
            }
            // A helper sits there only while there is work to pass on. It is served the sooner for it, and takes nothing
            // out of the store.
            let helps = self.agents.uid[s] != self.villages.planner[v];
            if helps && !board.iter().any(|&k| self.jobs.person[k] < 0 && self.jobs.taken[k] < self.jobs.parts[k]) {
                continue;
            }
            let office = self.office_of(v);
            if let Some(k) = self.offer_work(i, GUARD, office, Some(s), pay * usual(GUARD).1, true, 1) {
                self.jobs.turns[k] = turns || helps;
            }
        }
    }

    /// Offers one more piece of work, if anything is lacking and the board is not full.
    fn offers_more(&mut self, v: usize, pay: f64) -> bool {
        let at_work = self.stewards_at_work(v);
        let first = at_work.first().copied().or_else(|| self.row_of(self.villages.planner[v]));
        let (Some(i), Some(h)) = (first, self.storehouse(v)) else { return false };
        let board = self.board_of(v);
        let at = self.villages.tile[v] as usize;
        if self.agents.asleep[i] > 0 || at_work.is_empty() && !self.looks_around(v, i) {
            return false;
        }
        let most = ((self.villages.grown[v] / HANDS_AN_OFFER) as usize).clamp(SMALL_BOARD, GREAT_BOARD);
        let most = (between([BEGINNERS_BOARD, 1.0], self.agents.practice[i][STEWARDSHIP]) * most as f64).ceil() as usize;
        let most = most + self.board_of_hall(v, at_work.len());
        let turns = self.to_spare(v) < 1.0;
        self.offer_seats(v, i, &board, pay, turns);
        // The dead cannot wait. Whoever sees to them is paid, or is helped in turn.
        if let Some(k) = self.offers_burial(v, i, &board, pay) {
            self.jobs.turns[k] = turns;
            return true;
        }
        if self.pays_farmers && self.offer_field_work(v, i, pay, &board) {
            return true;
        }
        if self.sends_carriers && !self.pays_farmers {
            self.offer_carrying(v, i, pay, &board);
        }
        let own_board = |k: usize| self.jobs.way[k] >= 0 || self.jobs.upkeep[k] || matches!(self.jobs.goal[k], RAISE | BURN_COAL | MAKE_DRUM | SMITH | GUARD);
        let in_field = |k: usize| self.jobs.goal[k] == TEND || self.jobs.goal[k] == CARRY && self.jobs.good[k] == Good::Food as u8;
        let on = |goal: u8, t: usize| board.iter().any(|&k| self.jobs.goal[k] == goal && self.jobs.tile[k] as usize == t);
        if board.iter().filter(|&&k| !own_board(k) && !in_field(k)).count() >= most {
            return false;
        }
        let huts = board.iter().filter(|&&k| self.jobs.goal[k] == SETTLE && self.jobs.person[k] >= 0 && !self.jobs.larger[k]).count();
        let homeless = if 2 * huts < most { self.homeless(v, &board).zip(plot(self, v, &board)) } else { None };
        // Without its store there is no village.
        let (hut, masons) = (self.homes.what[h] == 0, on(MASON, at));
        // What is worn is mended by the maintainers, and builders make it better.
        let kept_up = self.maintains && self.homes.strength[h] < MENDED_FROM;
        let falls = hut && self.homes.strength[h] < HUT + STORE_AT_RISK && !on(SETTLE, at) && !kept_up;
        let barrel_for = self.hall_of(v).filter(|&c| self.lacks_barrels(c) > 0.0 && !on(COOPER, self.homes.tile[c] as usize));
        let offered = if falls {
            self.offer_work(i, SETTLE, at, None, pay * usual(SETTLE).1, false, 1)
        } else if let Some(c) = barrel_for {
            self.offer_work(i, COOPER, self.homes.tile[c] as usize, None, pay * usual(COOPER).1, false, 1)
        } else if hut && self.homes.barrels[h] < 4.0 && self.stored(v) > BARREL * (1.0 + self.homes.barrels[h].floor()) && !on(COOPER, at) {
            self.offer_work(i, COOPER, at, None, pay * usual(COOPER).1, false, 1)
        } else if self.lacks_pots(v) && !on(COOPER, at) {
            let k = self.offer_work(i, COOPER, at, None, pay * usual(COOPER).1, false, 1);
            if let Some(k) = k {
                self.jobs.good[k] = Good::Clay as u8;
            }
            k
        } else if let Some((j, t)) = homeless {
            self.offer_work(i, SETTLE, t, Some(j), pay * usual(SETTLE).1, false, 1)
        } else if hut && self.homes.strength[h] < SOUND_HUT - 0.2 && !on(SETTLE, at) && !kept_up {
            self.offer_work(i, SETTLE, at, None, pay * usual(FIREWOOD).1, false, 1)
        } else if let Some(k) = self.see_to_cores(i, v, &board, pay) {
            Some(k)
        } else if let Some(k) = self.offers_house(v, i, &board, pay) {
            Some(k)
        } else if let Some(k) = self.offers_ring(v, i, &board, pay) {
            Some(k)
        } else if let Some((good, from, to, loads)) = self.to_be_brought(v, &board, &BROUGHT) {
            // An armful of food is worth no more than an armful of food.
            let worth = if good == Good::Food { AN_ARMFUL } else { usual(CARRY).1 };
            self.offer_errand(i, good, from, to, pay * worth, loads)
        } else if let Some(t) = self.dry_home(v, &board) {
            self.offer_work(i, BRING_WATER, t, None, pay * usual(BRING_WATER).1, false, 2)
        } else if let Some(t) = self.lacks_trees(at).filter(|_| !board.iter().any(|&k| self.jobs.goal[k] == PLANT_TREES)) {
            self.offer_work(i, PLANT_TREES, t, None, pay * usual(PLANT_TREES).1, false, 1)
        } else if hut && (SOUND_HUT - 0.2..HOUSE - SLIGHT).contains(&self.homes.strength[h]) && !masons {
            self.offer_work(i, MASON, at, None, pay * usual(MASON).1, false, 1)
        } else if let Some(t) = self.hut_for_a_mason(v, &board) {
            self.offer_work(i, MASON, t, None, pay * usual(MASON).1, false, 2)
        } else {
            if self.below.on && self.to_spare(v) >= self.mines_from {
                self.see_to_mines(v, i, pay, &board);
            }
            None
        };
        let brings_food = |k: usize| self.jobs.goal[k] == CARRY && self.jobs.good[k] == Good::Food as u8;
        if let Some(k) = offered.filter(|&k| turns || brings_food(k)) {
            self.in_turns(k);
        }
        offered.is_some()
    }

    /// The homes that count for village v: its store, and those that its people own.
    fn homes_of(&self, v: usize) -> Vec<usize> {
        let of = |h: usize| self.homes.village[h] == v as i32 || self.row_of(self.homes.owner[h]).is_some_and(|j| self.agents.village[j] == v as i32);
        (0..self.homes.len()).filter(|&h| self.homes.strength[h] >= HUT && of(h)).collect()
    }

    /// What is wanted most where people of village v live or have their store, from where, to which tile, and how many
    /// times somebody has to walk for it. What can be won is brought from wherever it is; anything else has to lie
    /// somewhere near where nobody has a use for it.
    pub(super) fn to_be_brought(&self, v: usize, board: &[usize], goods: &[Good]) -> Option<(Good, Option<Spot>, usize, i32)> {
        let homes = self.homes_of(v);
        let asked = |good: Good, t: usize| {
            board.iter().any(|&k| self.jobs.goal[k] == CARRY && self.jobs.good[k] == good as u8 && self.jobs.tile[k] as usize == t)
        };
        let mut best: Option<(f64, Good, Option<Spot>, usize, i32)> = None;
        for &h in &homes {
            let t = self.homes.tile[h] as usize;
            let credit = self.row_of(self.homes.owner[h]).map_or(0.0, |j| self.credit_of(self.agents.house[j]));
            for &good in goods {
                let lacks = self.wants(good, Spot::Home(t));
                if lacks <= 0.0 || asked(good, t) {
                    continue;
                }
                // How much of what would be enough is missing, and whoever has done more is served the sooner.
                let press = lacks / (lacks + self.amount(good, Spot::Home(t))) + 0.1 * credit;
                if best.as_ref().is_some_and(|b| press <= b.0) {
                    continue;
                }
                let from = if good.grows() { None } else { self.to_be_had(good, v, t, &homes) };
                if good.grows() || from.is_some() {
                    best = Some((press, good, from, t, (lacks.ceil() as i32).clamp(1, if good == Good::Food { 2 * WALKS } else { WALKS })));
                }
            }
        }
        best.map(|(_, good, from, t, walks)| (good, from, t, walks))
    }

    /// Where some of this good lies near village v that is nobody's or the village's own, in the open or in its store.
    fn to_be_had(&self, good: Good, v: usize, to: usize, homes: &[usize]) -> Option<Spot> {
        let (x, y) = self.map.grid.place(to);
        let reach = VILLAGE_REACH as i32;
        let far = |t: usize| {
            let (a, b) = self.map.grid.place(t);
            (a - x).abs().max((b - y).abs())
        };
        let free = |s: Spot| match self.whose(good, s) {
            Whose::Nobody => true,
            Whose::Village(n) => n == self.villages.number[v],
            _ => false,
        };
        let ground: Vec<Spot> = if good == Good::Food {
            let around = (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (a, b)));
            let tiles = around.filter_map(|(a, b)| self.map.grid.tile(x + a, y + b));
            tiles.filter(|&t| self.tiles.pile_look[t] >= 0 && self.home_on(t).is_none()).map(Spot::Ground).collect()
        } else {
            self.lots.iter().filter(|l| l.good == good).map(|l| l.spot).collect()
        };
        let store = homes.iter().map(|&h| Spot::Home(self.homes.tile[h] as usize)).filter(|&s| self.wants(good, s) <= 0.0);
        let all = ground.into_iter().chain(store.filter(|_| good != Good::Food)).filter(|&s| !matches!(s, Spot::Hands(_)) && s != Spot::Home(to));
        let near = all.filter(|&s| self.amount(good, s) >= 2.0 * WORTH_CARRYING && free(s)).filter_map(|s| self.tile_of(s).map(|t| (far(t), t, s)));
        near.filter(|n| n.0 <= reach).min_by_key(|n| (n.0, n.1)).map(|n| n.2)
    }

    /// The grown of village v who are well and free of small children and could be sent to this work on tile t, at most so
    /// many: those nearest to it first, or where it is a trade those who have it.
    fn who_can_go(&self, v: usize, t: usize, goal: u8, most: usize) -> Vec<usize> {
        self.who_of_trade(v, t, goal, self.trade_in(goal).filter(|_| self.miners), most)
    }

    /// The same for work that is not of the trade that such a goal usually is, or of none.
    fn who_of_trade(&self, v: usize, t: usize, goal: u8, trade: Option<usize>, most: usize) -> Vec<usize> {
        let at = self.map.grid.centre(t);
        let a = &self.agents;
        let busy = |i: usize| a.sent[i] || matches!(a.goal[i], MINE | SHORE_UP | LAY_TRACK);
        let full = |i: usize| (a.energy[i] + a.broth[i]) / a.cap[i];
        // Whoever carries ore brings it home, and whoever broke off for a meal goes back: that comes before sending new ones, who
        // set out full.
        let begun = |i: usize| match trade {
            None => 0,
            Some(_) if a.load[i] > 0.0 && a.lode[i] > 0 => if goal == MINE { 2 } else { -1 },
            Some(MINING) => (a.pick[i] >= 2.0 * PICK_LEAST) as i64,
            Some(own) => (self.trade(i) == Some(own)) as i64,
        };
        // Those of the trade, the best of them first, then whoever has none or came by theirs by the way, as farmers do.
        let able = |i: usize| match (trade, self.trade(i)) {
            (None, Some(MINING)) if self.tracks => -1,
            (None, _) => 0,
            (Some(asked), Some(own)) if own == asked => 2 + (5.0 * a.practice[i][own]) as i64,
            (_, None) => 1,
            (_, Some(FIELDWORK | HUNTING)) => 0,
            _ => -1,
        };
        // Once a village has its miners and its guards, nobody else is called away from their own work.
        let only = trade.filter(|&own| {
            let (have, enough) = self.of_trade(v, own);
            have >= enough
        });
        let mut fit: Vec<(i64, i64, i64, i64, usize)> = (0..a.len())
            .filter(|&i| only.is_none() || self.trade(i) == only || begun(i) > 1)
            .filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32)
            .filter(|&i| {
                let (fed, drunk) = if begun(i) > 0 { BACK_TO_THE_MINE } else { (FULL_ENOUGH_TO_DIG, if trade.is_some() { DRANK_FOR_THE_MINE } else { 0.6 }) };
                let fed = if trade.is_some() { full(i) >= fed } else { a.energy[i] >= fed * a.cap[i] };
                a.asleep[i] <= 0 && fed && a.water[i] >= drunk * WATER_FULL
            })
            .filter(|&i| !a.ordered[i] && a.job[i] < 0 && !self.stays_at_its_own(i, trade)) // whoever was told to do something, or is paid for it, does that
            .filter(|&i| !busy(i) && a.pregnant[i] <= 0 && a.children[i] < 2 && a.tired[i] < 0.5 && a.hurt[i] < 0.2)
            .filter(|&i| (a.load[i] <= 0.0 || begun(i) > 1) && !(a.failed[i] == goal && self.tick < a.failed_until[i]))
            .filter(|&i| self.tile(i) == t || self.way(i, self.ground(i), t).is_some())
            .map(|i| {
                let far = ((a.x[i] - at.0).hypot(a.y[i] - at.1) * 100.0) as i64;
                (-begun(i), -able(i), if trade.is_some() { -(5.0 * full(i)) as i64 } else { 0 }, far, i)
            })
            .collect();
        fit.sort_unstable();
        fit.into_iter().take(most).map(|f| f.4).collect()
    }

    /// Who of village v goes into the mine, as long as fewer than SENT_BELOW are at such work.
    fn who_can_dig(&self, v: usize, t: usize, goal: u8) -> Vec<usize> {
        let a = &self.agents;
        let ours = |&i: &usize| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32;
        // Whoever lays a track or comes with the cart is none of them.
        let carts = |i: usize| self.tracks && self.trade(i) != Some(MINING) && (a.goal[i] == LAY_TRACK || a.seam[i] <= -2);
        let digs = (0..a.len()).filter(ours).filter(|&i| matches!(a.goal[i], MINE | SHORE_UP | LAY_TRACK) && !carts(i)).count();
        let grown = (0..a.len()).filter(ours).count();
        let most = (SENT_BELOW * grown as f64).ceil() as usize;
        self.who_can_go(v, t, goal, most.saturating_sub(digs))
    }

    /// Does a village do well enough to do without some hands? By its store, or by how its grown people look.
    fn does_well(&self, v: usize) -> bool {
        let a = &self.agents;
        let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32);
        let (all, full) = grown.fold((0.0, 0.0), |(n, sum), i| (n + 1.0, sum + (a.energy[i] / a.cap[i]).min(1.0)));
        all >= FEWEST_TO_DIG && full >= FULL_ENOUGH_TO_DIG * all
    }

    /// A village that does well sends some of its people into the mines, whether or not it has a store to pay them from.
    /// They look up from it when they are hungry or called, as from anything else.
    pub(crate) fn send_miners(&mut self, v: usize) {
        if !self.below.on || !self.sends_miners || !self.has_way(v, MINE_WAY) || self.light() <= 0.3 || !self.does_well(v) {
            return;
        }
        if let Some((goal, t, seam)) = self.what_to_dig(v) {
            let job = (0..self.jobs.len()).find(|&k| {
                let j = &self.jobs;
                j.village[k] == v as i32 && j.number[k] >= 0 && (j.goal[k], j.tile[k] as usize) == (goal, t)
            });
            // One load that lies there is for one.
            let most = if self.miners && seam <= -2 { 1 } else { self.wants_hands(goal, t) };
            for i in self.who_can_dig(v, t, goal).into_iter().take(most) {
                if !job.is_some_and(|k| self.take_job(i, k)) {
                    self.begin_goal(i, goal, t, None);
                    self.agents.seam[i] = seam;
                }
                self.is_sent(i, v, MINING);
            }
        }
        if self.tracks {
            self.send_to_tracks(v);
        }
        if self.guards {
            self.send_guards(v);
        }
    }

    /// Somebody builds the cart of a mine and lays its track, and somebody comes for the ore with it. Miners go on digging
    /// meanwhile: this is for people who don't know their trade.
    fn send_to_tracks(&mut self, v: usize) {
        for (goal, t, seam) in self.what_tracks_want(v) {
            let most = if goal == MINE { 1 } else { self.wants_hands(goal, t) };
            for i in self.who_of_trade(v, t, goal, None, most) {
                self.begin_goal(i, goal, t, None);
                (self.agents.seam[i], self.agents.sent[i]) = (seam, true);
                self.settle_mind(i, DONE);
            }
        }
    }

    /// How many of village v have this trade, and how many miners or guards it has a use for.
    fn of_trade(&self, v: usize, trade: usize) -> (usize, usize) {
        let a = &self.agents;
        let ours = |&i: &usize| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32;
        let (grown, have) = (0..a.len()).filter(ours).fold((0, 0), |(n, have), i| (n + 1, have + (self.trade(i) == Some(trade)) as usize));
        let miners = (SENT_BELOW * grown as f64).ceil() as usize;
        (have, if trade == GUARDING { miners.div_ceil(MINERS_A_GUARD) } else { miners })
    }

    /// i goes where its village sends it. From then on that is its trade, unless it has learnt another or there are enough.
    fn is_sent(&mut self, i: usize, v: usize, trade: usize) {
        let (have, enough) = self.of_trade(v, trade);
        if self.miners && have < enough && matches!(self.trade(i), None | Some(FIELDWORK | HUNTING)) {
            self.take_up_trade(i, trade);
        }
        self.agents.sent[i] = true;
        self.settle_mind(i, DONE);
    }

    /// Where somebody of village v is at work in a mine, somebody else goes along, as long as there was trouble of late. A guard on
    /// every trip cost 7 in a hundred people and brought home no more [48 islands].
    fn send_guards(&mut self, v: usize) {
        if self.tick - self.villages.beset[v] > WATCHFUL {
            return;
        }
        let a = &self.agents;
        let ours = |i: &usize| a.energy[*i] > 0.0 && a.village[*i] == v as i32 && a.sent[*i] && a.goal_at[*i] >= 0;
        let mut mines: Vec<(usize, usize, usize)> = vec![];
        for i in (0..a.len()).filter(ours) {
            let (t, guards) = (a.goal_at[i] as usize, a.goal[i] == GUARD);
            let k = mines.iter().position(|m| m.0 == t).unwrap_or_else(|| {
                mines.push((t, 0, 0));
                mines.len() - 1
            });
            mines[k].1 += !guards as usize;
            mines[k].2 += guards as usize;
        }
        for (t, diggers, guards) in mines {
            let lacks = diggers.div_ceil(MINERS_A_GUARD).saturating_sub(guards);
            for i in self.who_can_go(v, t, GUARD, lacks) {
                self.begin_goal(i, GUARD, t, None);
                self.is_sent(i, v, GUARDING);
            }
        }
    }

    /// What village v lacks from below and where it is had with the least trouble: a goal, the entrance and the seam.
    /// Coal and salt go to the store, and metal is wanted until most of its people have an edge of it. Props and rails
    /// come first where they have dug.
    pub(super) fn what_to_dig(&self, v: usize) -> Option<(u8, usize, i32)> {
        let h = self.storehouse(v)?;
        let (x, y) = self.map.grid.centre(self.villages.tile[v] as usize);
        let near = |t: u32| {
            let (u, w) = self.map.grid.centre(t as usize);
            (u - x).hypot(w - y) <= VILLAGE_REACH - 1.0
        };
        let a = &self.agents;
        let (mut grown, mut armed) = (0, 0);
        for j in (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.age[j] >= ADULT && a.village[j] == v as i32) {
            grown += 1;
            armed += (a.iron[j] >= 1.0) as i32;
        }
        let doors = || self.below.doors.iter().filter(|d| near(d.tile));
        let tracks = !self.pays_for_steps() || self.has_way(v, TRACKS_WAY);
        for goal in [SHORE_UP, LAY_TRACK].into_iter().filter(|&goal| goal == SHORE_UP || tracks) {
            let lacks = |d: &&Door| d.open && self.wants_hands(goal, d.tile as usize) > 0 && if goal == SHORE_UP { d.bare > 1 } else { d.trail > 2 };
            if let Some(t) = doors().filter(lacks).map(|d| d.tile).min() {
                return Some((goal, t as usize, -1));
            }
        }
        // Copper as long as homes do without a kettle, then iron until most have an edge of it. What nobody knows the way to
        // doesn't keep them from the next.
        let bare = self.kettles && (0..self.homes.len()).any(|k| {
            self.homes.strength[k] >= WINDBREAK && self.homes.kettle[k] < 0.1 && (k == h || self.lives_in(k, v)) && near(self.homes.tile[k])
        });
        let lacks = [
            (bare, COPPER),
            (3 * armed < 2 * grown && !self.has_iron_enough(v), IRONSTONE),
            (self.ore_at(COAL, self.homes.tile[h] as usize) < 1.0, COAL),
            (self.ore_at(SALT, self.homes.tile[h] as usize) < 0.5, SALT),
        ];
        let all = if self.miners { lacks.len() } else { 1 };
        let best = lacks.into_iter().filter(|l| l.0).take(all).find_map(|(_, wants)| {
            // Ore that lies at an entrance already comes first.
            let kind = (wants - FIRST_LODE) as usize;
            let lies = self.ore_lying().filter(|&(t, good, whose)| {
                near(t) && good == wants && matches!(whose, Whose::Nobody | Whose::Village(_))
            });
            // One goes for each load, not all for the same.
            let after = |t: u32| (0..a.len()).filter(|&j| a.goal[j] == MINE && a.goal_at[j] == t as i32 && a.seam[j] == -2 - kind as i32).count();
            let lies = lies.filter(|&(t, _, _)| !self.miners || self.ore_at(wants, t as usize) >= 0.5 + after(t) as f64);
            let lies = lies.map(|(t, _, _)| (0, t, -2 - kind as i32));
            let seams = doors().map(|d| (d.finds[0][kind], d.tile)).filter(|(f, _)| f.cell >= 0);
            lies.chain(seams.map(|(f, t)| (f.ticks + 10 * f.soft as u32, t, f.cell))).min()
        });
        best.map(|(_, t, seam)| (MINE, t as usize, seam))
    }

    /// A village that has food to spare pays its miners.
    pub(super) fn see_to_mines(&mut self, v: usize, i: usize, pay: f64, board: &[usize]) {
        if !self.has_way(v, MINE_WAY) || board.iter().any(|&k| matches!(self.jobs.goal[k], MINE | SHORE_UP | LAY_TRACK)) {
            return;
        }
        let Some((goal, t, seam)) = self.what_to_dig(v) else { return };
        if let Some(k) = self.offer_work(i, goal, t, None, pay * usual(goal).1, false, if goal == MINE { 2 } else { 1 }) {
            self.jobs.seam[k] = seam;
        }
    }

    /// Is it the time of the year to tend fields, from the end of winter until they are ripe?
    pub(crate) fn tends_now(&self) -> bool {
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        year < RIPE_FROM || year > WINTER_ENDS
    }

    /// Does something grow here that nobody has looked after?
    pub(crate) fn wants_care(&self, t: usize) -> bool {
        let least = if self.weeds_soon { WEEDED_FROM } else { 0.6 };
        self.keeps_bed(t) && usize::try_from(self.tiles.plant_at[t]).is_ok_and(|f| self.plants.care[f] < least || self.tiles.tilled[t] < least || self.bed_thirsts(t))
    }

    pub fn grain_at(&self, t: usize) -> f64 {
        usize::try_from(self.tiles.plant_at[t]).map_or(0.0, |f| self.plants.grain[f])
    }

    /// Offers work in the fields around the store: to tend them, as long as there is food to pay with, and to bring the
    /// grain in, paid out of each load.
    pub(super) fn offer_field_work(&mut self, v: usize, i: usize, pay: f64, board: &[usize]) -> bool {
        let at = self.villages.tile[v] as usize;
        let (x, y) = self.map.grid.place(at);
        let near = || (-FIELDS_NEAR..=FIELDS_NEAR).flat_map(|b| (-FIELDS_NEAR..=FIELDS_NEAR).map(move |a| (a, b)));
        let tiles = near().filter_map(|(a, b)| self.map.grid.tile(x + a, y + b).map(|t| (t, a * a + b * b)));
        let field = |&k: &usize| match self.jobs.goal[k] {
            TEND => Some(self.jobs.tile[k] as usize),
            CARRY if self.jobs.good[k] == Good::Food as u8 => Spot::from(self.jobs.from[k]).and_then(|from| self.tile_of(from)),
            _ => None,
        };
        let blocks: Vec<usize> = board.iter().filter_map(field).collect();
        let most = (self.villages.grown[v] / HANDS_A_FIELD).max(1) as usize;
        let free = |t: usize| !blocks.iter().any(|&b| self.block_of_field(b).any(|n| n == t));
        if self.harvests && self.is_ripe() {
            if blocks.len() >= 2 * most || self.wants(Good::Food, Spot::Home(at)) <= 0.0 {
                return false;
            }
            let stands = |t: usize| self.block_of_field(t).map(|n| self.grain_at(n)).sum::<f64>();
            let best = tiles.filter(|&(t, _)| self.grain_at(t) > 0.3 && free(t)).map(|(t, _)| (t, stands(t))).max_by(|p, q| p.1.total_cmp(&q.1));
            let Some((t, grain)) = best.filter(|b| b.1 > 2.0) else { return false };
            let loads = (grain / 3.0).ceil().clamp(1.0, 8.0) as i32;
            return self.offer_errand(i, Good::Food, Some(Spot::Ground(t)), at, pay * A_SHEAF_PAYS, loads).is_some();
        }
        if !self.tends_now() || blocks.len() >= most {
            return false;
        }
        // Where fields are already, and otherwise where something grows close to the store.
        let much = |t: usize| self.block_of_field(t).filter(|&n| self.wants_care(n)).count() as i32;
        let best = tiles.filter(|&(t, _)| self.wants_care(t) && self.home_on(t).is_none() && free(t)).max_by_key(|&(t, far)| 12 * much(t) - far);
        let turns = self.to_spare(v) < 2.0;
        let Some(k) = best.and_then(|(t, _)| self.offer_work(i, TEND, t, None, pay * usual(TEND).1, true, TENDERS)) else { return false };
        self.jobs.turns[k] = turns;
        true
    }

    /// While grain is ripe: lets somebody bring what stands in the fields of the village to its store, where nobody is at it or there
    /// is more than its own people can bring in. Whoever carries is paid out of each load, and half of it stays with the family
    /// whose field that is. The job is open until the field is empty, so others go on with it when somebody drops out.
    pub(super) fn offer_carrying(&mut self, v: usize, i: usize, pay: f64, board: &[usize]) {
        let at = self.villages.tile[v] as usize;
        if !self.harvests || !self.is_ripe() || self.wants(Good::Food, Spot::Home(at)) <= 0.0 {
            return;
        }
        let asked: Vec<usize> = board.iter().filter(|&&k| self.is_reaping(k)).filter_map(|&k| self.reaps_at(k)).collect();
        if asked.len() >= (self.villages.grown[v] / CARRIERS_OF).max(1) as usize {
            return;
        }
        let (x, y) = self.map.grid.place(at);
        let near = (-FIELDS_NEAR..=FIELDS_NEAR).flat_map(|b| (-FIELDS_NEAR..=FIELDS_NEAR).map(move |a| (a, b)));
        let tiles = near.filter_map(|(a, b)| self.map.grid.tile(x + a, y + b)).filter(|&t| self.grain_at(t) > WORTH_A_WAY);
        let free = |t: usize| !asked.iter().any(|&b| self.block_of_field(b).any(|n| n == t));
        let a = &self.agents;
        let worth = |t: usize| {
            let grain = self.block_of_field(t).map(|n| self.grain_at(n)).sum::<f64>();
            let at_it = (0..a.len()).any(|j| a.energy[j] > 0.0 && a.goal[j] == GATHER && a.job[j] < 0 && self.apart(self.tile(j), t) <= 9);
            if at_it { grain - MORE_THAN_THEY_CAN } else { grain }
        };
        let best = tiles.filter(|&t| free(t) && self.may_be_carried(v, t)).map(|t| (t, worth(t))).max_by(|p, q| p.1.total_cmp(&q.1));
        if let Some((t, grain)) = best.filter(|b| b.1 > WORTH_SENDING) {
            let loads = (grain / self.arms_full(i)).ceil().clamp(1.0, 8.0) as i32;
            self.offer_errand(i, Good::Food, Some(Spot::Ground(t)), at, pay * A_SHEAF_PAYS, loads);
        }
    }

    /// Does nobody own what grows on tile t, or a family of village v?
    fn may_be_carried(&self, v: usize, t: usize) -> bool {
        self.owner_there(t).is_none_or(|j| self.agents.village[j] == v as i32)
    }

    /// Somebody of the family that holds most of the land on tile t, if any of them lives.
    pub(crate) fn owner_there(&self, t: usize) -> Option<usize> {
        let Whose::House(family) = self.first_there(t) else { return None };
        let a = &self.agents;
        (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.house[j] == family).max_by_key(|&j| (a.home[j] >= 0, a.age[j]))
    }

    /// Asks for help where the store or the home of somebody of the village burns, at the full wage from the start.
    fn offer_for_fire(&mut self, v: usize, i: usize, pay: f64, board: &[usize]) -> bool {
        let store = self.villages.tile[v] as usize;
        let ours = |t: usize| t == store || t == self.office_of(v) || (0..self.agents.len()).any(|j| self.agents.village[j] == v as i32 && self.agents.home[j] == t as i32);
        let burns = self.blazes.iter().map(|&b| self.heart(b as usize)).find(|&t| self.tiles.home[t] >= 0 && ours(t));
        let posted = |w: &World, goal: u8, t: usize| board.iter().any(|&k| w.jobs.goal[k] == goal && w.jobs.tile[k] as usize == t);
        if let Some(t) = burns.filter(|&t| !posted(self, ANSWER_FIRE, t)) {
            let wage = (pay * usual(ANSWER_FIRE).1).min(self.to_spare(v) / 2.0);
            if let Some(k) = self.offer_work(i, ANSWER_FIRE, t, None, wage, false, 6) {
                self.jobs.offers[k] = wage;
                return true;
            }
        }
        false
    }

    /// The store or the hut of somebody of village v that has the least water standing by its wall, if that is too
    /// little to put out a fire with.
    pub(super) fn dry_home(&self, v: usize, board: &[usize]) -> Option<usize> {
        if !self.has_buckets {
            return None;
        }
        let store = self.villages.tile[v] as usize;
        let asked = |t: usize| board.iter().any(|&k| self.jobs.goal[k] == BRING_WATER && self.jobs.tile[k] as usize == t);
        let all = self.homes_of(v).into_iter().map(|h| self.homes.tile[h] as usize).filter(|&t| !asked(t) && self.water_kept(t).0 < WATER_WANTED);
        all.min_by(|&p, &q| (p != store, self.water_kept(p).0).partial_cmp(&(q != store, self.water_kept(q).0)).unwrap())
    }

    /// Where trees could be set, if there are fewer around the store than people use up.
    pub(super) fn lacks_trees(&self, at: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(at);
        let near = || (-WOODS_NEAR..=WOODS_NEAR).flat_map(|b| (-WOODS_NEAR..=WOODS_NEAR).map(move |a| (a, b)));
        let tile = |(a, b): (i32, i32)| self.map.grid.tile(x + a, y + b);
        let trees: f64 = near().filter_map(tile).map(|t| self.tiles.trees[t]).sum();
        if trees >= WOODS_WANTED {
            return None;
        }
        self.bare_ground(at)
    }

    /// The nearest ground around the store where trees would grow and there are none, but not at the door.
    fn bare_ground(&self, at: usize) -> Option<usize> {
        let (x, y) = self.map.grid.place(at);
        let near = || (-WOODS_NEAR..=WOODS_NEAR).flat_map(|b| (-WOODS_NEAR..=WOODS_NEAR).map(move |a| (a, b)));
        let tile = |(a, b): (i32, i32)| self.map.grid.tile(x + a, y + b);
        let outside = near().filter(|(a, b)| a.abs().max(b.abs()) >= 3);
        let fit = outside.filter_map(|d| tile(d).filter(|&t| self.wants_trees(t) && self.tiles.plant_at[t] < 0).map(|t| (d.0.abs().max(d.1.abs()), t)));
        fit.min().map(|f| f.1)
    }

    /// Whoever watches asks something of the village whose store stands on tile t. 6: the hut there becomes a store,
    /// if enough people would belong to it. 7: so does the hut on the island that most would belong to.
    /// 10 to 13: its planner offers work, a hut for a family without one, a barrel, better walls for the store, or
    /// a guard; 14: all offers are taken back; 15: it offers to have trees set; 16: food falls
    /// into the store from outside. 20 to 23: the planners offer nothing
    /// of their own accord any more, or work for half, the usual or double pay. False if that can't be.
    pub fn ask(&mut self, what: usize, t: usize) -> bool {
        if what == 6 || what == 7 {
            let best = || (0..self.homes.len()).map(|h| self.homes.tile[h] as usize).max_by_key(|&t| (self.would_join(t), t));
            let place = if what == 7 { best() } else { Some(t) };
            return place.is_some_and(|t| self.would_join(t) >= A_VILLAGE && self.dedicate_by_hand(t));
        }
        let Some(v) = self.home_on(t).and_then(|h| self.store_of(h)) else { return false };
        let Some(i) = self.row_of(self.villages.planner[v]) else { return false };
        let board: Vec<usize> = (0..self.jobs.len()).filter(|&k| self.jobs.village[k] == v as i32 && self.jobs.number[k] >= 0).collect();
        let much = if self.pays > 0.0 { self.pays } else { 1.0 };
        let pay = |goal: u8| much * usual(goal).1;
        match what {
            10 => {
                let found = self.homeless(v, &board).zip(plot(self, v, &board));
                found.is_some_and(|(j, t)| self.offer_work(i, SETTLE, t, Some(j), pay(SETTLE), false, 1).is_some())
            }
            11 => self.offer_work(i, COOPER, t, None, pay(COOPER), false, 1).is_some(),
            12 => self.offer_work(i, SETTLE, t, None, pay(FIREWOOD), false, 2).is_some(),
            13 => self.offer_work(i, GUARD, t, None, pay(GUARD), true, 1).is_some(),
            15 => self.bare_ground(t).is_some_and(|n| self.offer_work(i, PLANT_TREES, n, None, pay(PLANT_TREES), false, 1).is_some()),
            16 => {
                let (look, whose) = (self.common_food(), self.whose_store(v));
                self.lay_for(t, Food { look, amount: GIFT, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 }, whose);
                true
            }
            14 => {
                board.iter().for_each(|&k| self.withdraw(k));
                !board.is_empty()
            }
            20..=23 => {
                self.pays = [0.0, 0.5, 1.0, 2.0][what - 20];
                true
            }
            _ => false,
        }
    }

    /// A grown member of village v whose family has no hut, and for whom nobody is building yet.
    pub fn homeless(&self, v: usize, board: &[usize]) -> Option<usize> {
        let a = &self.agents;
        let housed = |house: i32| (0..a.len()).any(|j| a.house[j] == house && a.energy[j] > 0.0 && a.home[j] >= 0 && self.roof(a.home[j] as usize) >= HUT);
        let meant = |house: i32| board.iter().any(|&k| self.row_of(self.jobs.person[k]).is_some_and(|j| a.house[j] == house));
        let waits = (0..a.len()).filter(|&j| {
            a.energy[j] > 0.0 && a.age[j] >= ADULT && a.village[j] == v as i32 && !housed(a.house[j]) && !meant(a.house[j])
        });
        // Whose family has done the most for the village comes first.
        let rank = |j: usize| self.credit_of(a.house[j]);
        waits.map(|j| (rank(j), j)).max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1))).map(|w| w.1)
    }
}

/// Dry ground near the store of village v where nothing stands and wood is not far.
pub fn plot(w: &World, v: usize, board: &[usize]) -> Option<usize> {
    let (x, y) = w.map.grid.place(w.villages.tile[v] as usize);
    let mut best = None;
    for (dx, dy) in (-10i32..=10).flat_map(|dy| (-10i32..=10).map(move |dx| (dx, dy))) {
        let Some(t) = w.map.grid.tile(x + dx, y + dy) else { continue };
        let far = dx.abs().max(dy.abs());
        let dry = w.map.kind[t] > FRESH && w.map.kind[t] != SNOW && w.map.kind[t] != ROCK;
        let bare = w.home_on(t).is_none() && w.may_begin_home(t) && w.tiles.plant_at[t] < 0 && w.map.wood[t] >= 0;
        if far < 2 || !dry || !bare || board.iter().any(|&k| w.jobs.tile[k] as usize == t) {
            continue;
        }
        let (tx, ty) = w.map.grid.place(t);
        let (wx, wy) = w.map.grid.place(w.map.wood[t] as usize);
        let cost = far + 2 * (tx - wx).abs().max((ty - wy).abs());
        if best.is_none_or(|b: (i32, usize)| cost < b.0) {
            best = Some((cost, t));
        }
    }
    best.map(|b| b.1)
}
