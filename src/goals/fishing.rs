//! Going out for fish: get rod, bait, barrel and salt together, row or sail to a shoal, fish until there is enough,
//! cut up and salt what needs it, and bring it home. Whether to go at all is chosen by the mind.

use super::*;
use crate::world::boats::able;
use crate::world::owners::Right;
use crate::world::salt::SALTS;

/// In `agents.seeks`: on the way home, and ashore again with what was caught.
const HOMEWARD: u8 = 21;
pub(super) const LANDED: u8 = 22;
/// The same, on the way to the store of the village.
pub(super) const FOR_ALL: u8 = 23;
/// Food for so many days for each who lives at home comes first; what is over goes to the store [chosen].
const HOME_FIRST: f64 = 1.0;
/// What a grown person eats in a day, biomass.
const EATS: f64 = 3.2;
/// Tiles from home at which the catch is still carried there.
const CARRIES_CATCH: f64 = 30.0;

impl World {
    /// Has boat b caught enough to go home?
    fn caught_enough(&self, b: usize) -> bool {
        let (v, able) = (&self.boats, self.able(b));
        let food = v.food[b] + v.whole[b];
        let keeps = v.lots[b][LOT_SALT] > 0.0 || self.casks(b).food >= 1.0;
        self.cargo(b) + 0.3 >= able.room || !keeps && food >= FRESH_ENOUGH * v.crew[b].max(1) as f64
    }

    /// Not enough water in the body for a trip.
    pub(super) fn is_dry(&self, i: usize) -> bool {
        self.agents.water[i] < (DRY_MOUTH + 0.35) * WATER_FULL
    }

    /// There is nothing to drink out there.
    fn thirsts(&self, i: usize) -> bool {
        self.agents.water[i] < DRY_MOUTH * WATER_FULL
    }

    /// Is it time for those in boat b to go home?
    fn turns_back(&self, i: usize, b: usize) -> bool {
        // Out of bait and with something for home, or late in the day.
        let some = self.boats.food[b] + self.boats.whole[b] >= 1.0;
        if some && (self.boats.lots[b][LOT_BAIT] < 0.05 || self.light() <= 0.0) {
            return true;
        }
        let bitten = self.tick - self.boats.landed_at[b].max(self.agents.got_on[i]).max(self.agents.goal_since[i]);
        self.weather[0] > 0
            || (0..self.agents.len()).any(|j| self.agents.boat[j] == b as i32 && self.thirsts(j))
            || self.boats.water[b] > 0.6
            || self.caught_enough(b)
            || self.over_shoal(b, CASTS).is_some() && bitten > NO_BITES
            || self.shoal_for(b).is_none()
    }

    /// Out for fish, and home with it. `at` is where the boat lay.
    pub(super) fn go_fishing(&mut self, i: usize, at: usize) -> Do {
        if self.aboard(i).is_none() {
            if self.tick - self.agents.goal_since[i] <= 2 && self.agents.seeks[i] == 0 && self.agents.ashore[i] < 0 {
                if let Some(t) = self.ice_first(i) {
                    (self.agents.vessel[i], self.agents.ashore[i]) = (-1, t as i32);
                }
            }
            if let (true, Ok(t)) = (self.agents.vessel[i] < 0, usize::try_from(self.agents.ashore[i])) {
                return self.fish_through_ice(i, t);
            }
        }
        let Some(b) = self.vessel(i) else { return Do::Stuck };
        if self.aboard(i).is_none() {
            return match self.agents.seeks[i] {
                HOMEWARD | LANDED | FOR_ALL => {
                    if self.agents.seeks[i] == HOMEWARD {
                        self.agents.seeks[i] = LANDED;
                    }
                    self.bring_in(i, b)
                }
                _ => self.fit_out(i, b, at),
            };
        }
        // On a river or a lake one drinks over the side, and else from a bucket that one took along.
        let (water, did) = (self.agents.water[i] / WATER_FULL, self.agents.last_action[i]);
        if (water < DRINKS_ABOARD || did == DRINK_UP && water < 0.95) && self.can(i, DRINK_UP) {
            self.agents.got_on[i] = self.tick;
            return Do::Act(DRINK_UP);
        }
        // A bite of the catch, for whoever needs it.
        let hungry = self.agents.gut[i] < 0.5 * GUT * self.agents.mass[i] && self.agents.energy[i] < 0.7 * self.agents.cap[i];
        if hungry && self.agents.held[i] > 0.0 && self.can(i, EAT_HELD) {
            return Do::Act(EAT_HELD);
        }
        if hungry && self.eats_aboard(i) && self.agents.held[i] <= 0.0 {
            return Do::Act(UNSTOW);
        }
        // Whoever steers says when it is enough.
        let steers = self.helmsman(b).is_none_or(|j| j == i);
        if self.agents.seeks[i] != HOMEWARD {
            let j = self.helmsman(b).unwrap_or(i);
            let home = if steers { self.turns_back(i, b) } else { self.agents.goal[j] != FISHING || self.agents.seeks[j] == HOMEWARD };
            if !home {
                return self.after_fish(i, b);
            }
            self.agents.seeks[i] = HOMEWARD;
        }
        // First the large ones into pieces, and salt on them, as long as it is calm.
        let calm = self.weather[0] <= 0 && self.boats.water[b] < 0.5;
        let others = (0..self.agents.len()).any(|j| j != i && self.agents.boat[j] == b as i32 && self.agents.last_action[j] == GUT_FISH);
        if calm && !others && (self.boats.whole[b] > 0.0 || self.to_salt(b) > 0.05) {
            self.now_does(i, CUTS_FISH);
            self.agents.got_on[i] = self.tick;
            return Do::Act(GUT_FISH);
        }
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| self.tiles_between(h, at) <= CARRIES_CATCH).unwrap_or(at);
        let t = self.boat_tile(b);
        let land = self.landing_near(self.shores.basin[t], home).map_or(at, |k| k.0.land as usize);
        self.voyage(i, b, land).unwrap_or(Do::Stuck)
    }

    /// To the best shoal, and there a hook in the water.
    fn after_fish(&mut self, i: usize, b: usize) -> Do {
        let t = self.boat_tile(b);
        // A line broke, and there is no other.
        if self.boats.lots[b][LOT_RODS] < 0.05 {
            self.now_does(i, MAKES_ROD);
            return Do::Act(TWINE);
        }
        // Once they are at it they stay, and else they go right up to it.
        let reach = if self.boats.lines_were[b] > 0 { CASTS } else { 0.6 * CASTS };
        if self.boats.water[b] <= BAIL_FIRST && self.over_shoal(b, reach).is_some() && (self.boats.lines[b] as f64) < self.boats.lots[b][LOT_RODS].ceil() {
            if self.helmsman(b).is_none_or(|j| j == i) {
                (self.boats.helm[b], self.boats.to[b]) = (i as i32, t as i32);
            }
            self.now_does(i, HOLDS_ROD);
            return Do::Act(ANGLE);
        }
        if self.helmsman(b).is_some_and(|j| j != i) {
            return Do::Act(self.lends_a_hand(i, b));
        }
        let Some((s, _)) = self.shoal_for(b) else { return Do::Act(REST) };
        let water = self.shoal_tile(s);
        if self.water_way(t, water, self.boats.parts[b][HULL]).is_none() {
            self.agents.seeks[i] = HOMEWARD;
            return Do::Act(REST);
        }
        (self.boats.helm[b], self.boats.to[b]) = (i as i32, water as i32);
        if self.boats.tied[b] {
            if self.others_come(i, b) {
                self.now_does(i, WAITS);
                return Do::Act(REST);
            }
            self.boats.tied[b] = false;
        }
        self.agents.got_on[i] = self.tick;
        Do::Act(self.lends_a_hand(i, b))
    }

    /// Eats and drinks before a trip, as long as there is something not far from the boat and it has use for it.
    fn has_its_fill(&mut self, i: usize, at: usize) -> Option<Do> {
        let (a, did) = (&self.agents, self.agents.last_action[i]);
        let (full, fed) = (a.gut[i] / (GUT * a.mass[i]), (a.energy[i] + a.broth[i]) / a.cap[i]);
        if fed < EATS_FIRST && (full < 0.5 || did == EAT && full < 0.95) {
            let home = usize::try_from(a.home[i]).ok().filter(|&h| self.tiles_between(h, at) <= FETCH_CASK && self.tiles.pile[h] > 0.3);
            if let Some(Do::Act(next)) = home.map(|h| self.have_meal(i, h)) {
                self.works_on(i, next, EAT);
                return Some(Do::Act(next));
            }
        }
        let water = self.agents.water[i] / WATER_FULL;
        if water < DRINKS_FIRST || did == DRINK_UP && water < 0.95 {
            // The same place wherever i is by now, or it would turn round between two.
            let far = |n: usize| self.tiles_between(at, n);
            let near = (0..self.tiles.wet.len()).filter(|&n| self.tiles.wet[n] && far(n) <= FETCH_CASK).min_by(|&p, &q| far(p).total_cmp(&far(q)));
            let any = near.or_else(|| self.place_for(i, WATER).filter(|_| self.is_dry(i)).map(|k| k.0));
            if let Some(Do::Act(next)) = any.map(|n| self.have_water(i, n)) {
                self.works_on(i, next, DRINK_UP);
                return Some(Do::Act(next));
            }
        }
        None
    }

    /// Whoever sees that it gets on does not ask itself whether to go on.
    fn works_on(&mut self, i: usize, next: u8, act: u8) {
        if next == act {
            self.agents.got_on[i] = self.tick;
        }
    }

    /// Everything that it takes, before anybody steps in.
    fn fit_out(&mut self, i: usize, b: usize, at: usize) -> Do {
        if self.seats_left(b) <= 0 || self.weather[0] > 0 || self.boats.parts[b][HULL] < 1.0 {
            return Do::Stuck;
        }
        if let Some(next) = self.has_its_fill(i, at) {
            return next;
        }
        if self.agents.load[i] > 0.0 {
            return Do::Act(PUT_DOWN);
        }
        // A barrel from home, if one stands there with nothing in it.
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| self.tiles_between(h, at) <= FETCH_CASK);
        let spare = home.and_then(|h| Some((h, self.home_on(h)?))).filter(|&(h, k)| {
            self.belongs(i, k) && self.homes.barrels[k] >= 1.0 && BARREL * (self.homes.barrels[k] - 1.0) >= self.tiles.pile[h]
        });
        let room = self.able(b).room - self.cargo(b) >= 2.0;
        if let Some((h, _)) = spare.filter(|_| self.boats.barrels[b] < CASKS_ALONG && room && !self.agents.cask[i] && self.agents.held[i] <= 0.0) {
            self.now_does(i, CARRIES);
            return self.walk_to(i, h).unwrap_or(Do::Act(CASK));
        }
        // Salt, if there is some not far off: a barrel of it if the boat has one to spare, or else a pouch.
        let enough = if self.agents.cask[i] { SALT_FETCHED } else { SALT_ABOARD[0] } - 0.01;
        let wants = self.boats.lots[b][LOT_SALT] < 0.3 && self.agents.held[i] <= 0.0 && self.agents.salt[i] < enough;
        if let Some(n) = self.map.salt_near(at, SALT_ON_THE_WAY).filter(|_| wants && (self.agents.salt[i] <= 0.0 || self.agents.seeks[i] == SALTS)) {
            if self.agents.seeks[i] != SALTS && self.casks(b).food >= 2.0 && !self.agents.cask[i] {
                self.now_does(i, CARRIES);
                if let Some(next) = self.go_to_boat(i, b) {
                    return next;
                }
                if self.beside(i, b) {
                    return Do::Act(UNSTOW);
                }
            }
            self.agents.seeks[i] = SALTS;
            self.now_does(i, FETCHES_SALT);
            return if self.map.is_salt(self.tile(i)) { Do::Act(HEW) } else { self.walk_to(i, n).unwrap_or(Do::Stuck) };
        }
        self.agents.seeks[i] = 0;
        self.now_does(i, CARRIES);
        if let Some(next) = self.go_to_boat(i, b) {
            return next;
        }
        if !self.beside(i, b) {
            return Do::Stuck;
        }
        if self.agents.held[i] > 0.0 || self.agents.cask[i] || self.agents.salt[i] > 0.0 && self.boats.lots[b][LOT_SALT] + 0.05 < self.salt_room(b) {
            if self.cargo(b) + 0.5 >= self.able(b).room {
                return Do::Stuck;
            }
            return Do::Act(STOW);
        }
        // One rod for each.
        if self.boats.lots[b][LOT_RODS].ceil() <= self.boats.crew[b] as f64 {
            self.now_does(i, MAKES_ROD);
            self.agents.got_on[i] = self.tick;
            return Do::Act(TWINE);
        }
        if self.boats.lots[b][LOT_BAIT] + 0.3 < 0.6 * self.bait_room(b) || self.agents.last_action[i] == DIG_BAIT && self.boats.lots[b][LOT_BAIT] + 0.3 < self.bait_room(b) {
            self.now_does(i, DIGS_FOR_BAIT);
            self.agents.got_on[i] = self.tick;
            return Do::Act(DIG_BAIT);
        }
        Do::Act(BOARD)
    }

    /// Does food for a day lie at the home on tile t, for everybody who lives there?
    fn has_enough(&self, t: usize) -> bool {
        let a = &self.agents;
        let live = (0..a.len()).filter(|&j| a.home[j] == t as i32 && a.energy[j] > 0.0);
        let eat: f64 = live.map(|j| (a.age[j] as f64 / ADULT as f64).clamp(0.3, 1.0)).sum();
        self.tiles.pile[t] >= HOME_FIRST * EATS * eat
    }

    /// Home with the catch, as often as it takes.
    fn bring_in(&mut self, i: usize, b: usize) -> Do {
        let laden = self.agents.held[i] > 0.0 || self.agents.cask[i];
        if !laden {
            if self.boats.food[b] < 0.05 {
                return Do::Done;
            }
            return self.go_to_boat(i, b).unwrap_or(if self.beside(i, b) { Do::Act(UNSTOW) } else { Do::Stuck });
        }
        self.carry_home(i, self.boat_tile(b))
    }

    /// Brings what i has in its arms, caught at tile `from`, home or to the store.
    pub(super) fn carry_home(&mut self, i: usize, from: usize) -> Do {
        self.now_does(i, CARRIES);
        let near = |w: &World, h: usize| w.tiles_between(from, h) <= CARRIES_CATCH;
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&h| near(self, h));
        // An armful goes to the store of the village if there is enough at home.
        let store = self.village_of(i).filter(|_| self.agents.held[i] > 0.0).map(|v| self.villages.tile[v] as usize);
        let store = store.filter(|&t| near(self, t) && self.home_on(t).is_some_and(|h| self.belongs(i, h)));
        if store.is_none() {
            self.agents.seeks[i] = LANDED;
        } else if home.is_none_or(|h| self.has_enough(h)) {
            self.agents.seeks[i] = FOR_ALL;
        }
        let home = store.filter(|_| self.agents.seeks[i] == FOR_ALL).or(home);
        let Some(h) = home else {
            // Nobody carries it further than to the mouths that are here.
            let hungry = self.can(i, EAT_HELD) && self.agents.gut[i] < 0.6 * GUT * self.agents.mass[i];
            return if self.agents.cask[i] && self.agents.held[i] <= 0.0 {
                Do::Act(CASK)
            } else if hungry {
                Do::Act(EAT_HELD)
            } else {
                Do::Done
            };
        };
        if let Some(next) = self.walk_to(i, h) {
            return next;
        }
        if self.agents.held[i] > 0.0 {
            return if self.can(i, LAY_BY) { Do::Act(LAY_BY) } else { Do::Done };
        }
        Do::Act(CASK)
    }

    /// What the fish are worth that somebody could go to from the boat on water tile t, as a mind is told.
    pub(super) fn fish_from(&self, t: usize, long: f64) -> f32 {
        let fit = self.weather[0] <= 0 && able(&[long.max(1.0), 0.0, 0.0, 0.0, 0.0]).room > 0.0;
        if fit { self.best_shoal(t, 1, false).map_or(0.0, |k| k.1.min(1.5) as f32) } else { 0.0 }
    }

    /// Could i go out for fish with the boat at hand?
    pub(super) fn could_fish(&self, i: usize) -> bool {
        !self.is_dry(i) && (self.boat_for(i).is_some_and(|b| self.could_fish_from(i, b)) || self.ice_first(i).is_some())
    }

    /// The same for boat b, whether i has to drink first or not.
    pub(super) fn could_fish_from(&self, i: usize, b: usize) -> bool {
        if !self.fishery.on || !self.boating {
            return false;
        }
        let t = self.boat_tile(b);
        self.boat_right(i, b) != Right::Theirs
            && self.boats.parts[b][HULL] >= 1.0
            && (self.aboard(i).is_some() || self.seat_for(i, b))
            && self.weather[0] <= 0
            && self.boats.water[b] < 0.5
            && self.cargo(b) + 1.0 < self.able(b).room
            && self.best_shoal(t, 1, false).is_some_and(|k| k.1 > WORTH_A_TRIP)
    }

}
