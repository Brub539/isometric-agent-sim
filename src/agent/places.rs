//! Where one could go. The eyes and the notebook offer up to fifteen places, each described in the
//! same words and with what the way there costs. The mind weighs them and picks; the legs find the
//! way.

use super::senses::{direction, raise, Senses};
use super::views::{shown, NOTHING};
use crate::brain::notebook::{Notebook, Recollection};
use crate::constants::*;
use crate::simulation::World;

/// Which place is what. The one underfoot comes first.
pub const DRINK_AT: usize = 1;
pub const EAT_AT: [usize; 3] = [2, 3, 4];
pub const LIVE_AT: usize = 5;
pub const FAMILY: usize = 6;
pub const MEET: usize = 7;
pub const ANIMAL: usize = 8;
pub const WARM_AT: usize = 9;
pub const BUILD_AT: usize = 10;
pub const ONWARD: usize = 11;
/// Stones for a tool, or boulders to cut for whoever has one.
pub const STONES_AT: usize = 12;
/// The hungriest of its own children that it hears.
pub const CHILD_AT: usize = 13;
/// The nearest vein of iron.
pub const IRON_AT: usize = 14;
/// The nearest home of strangers in sight that is worth anything.
pub const THEIRS_AT: usize = 15;

/// Tiles between two places to eat that count as two.
const APART: f64 = 2.5;
/// Less food than this is not worth a walk.
const MORSEL: f64 = 0.08;
/// Cost of a way, in tiles of grass, that halves how near a place feels.
const HALFWAY: f64 = 6.0;
/// Tiles that one looks ahead when going on into the unknown.
const AHEAD: i32 = 6;

pub(crate) fn nearness(cost: f64) -> f32 {
    (HALFWAY / (HALFWAY + cost)) as f32
}

/// And back: the way, in tiles of easy ground, to what looks so near.
pub fn way_from(near: f32) -> f32 {
    HALFWAY as f32 * (1.0 / near.max(1e-3) - 1.0).max(0.0)
}

/// A place to eat: how good it looks from here, the tile, and what the notebook says if it is out
/// of sight.
type Meal = (f64, usize, Option<Recollection>);

impl World {
    /// Cost of the way to a tile. Too far to tell counts as somewhat further than a bird flies.
    pub(crate) fn cost(&self, i: usize, here: usize, there: usize) -> f64 {
        self.way(i, here, there).map_or_else(
            || {
                let ((x, y), (gx, gy)) = (self.map.grid.place(here), self.map.grid.place(there));
                1.5 * (((x - gx).pow(2) + (y - gy).pow(2)) as f64).sqrt()
            },
            |(cost, _)| cost,
        )
    }

    /// The way to the nearest wood and back, for whoever has none on the shoulder.
    pub fn way_for_wood(&self, i: usize) -> f64 {
        let here = self.tile(i);
        if self.minds_way == 0.0 || self.has_wood(i, 0.25) || self.map.wood_at(here) {
            return 0.0;
        }
        let there = usize::try_from(self.map.wood[here]).ok();
        let tiles = there.map_or(FAR_ENOUGH as f64, |t| self.gap_to(i, t).min(FAR_ENOUGH as f64));
        2.0 * tiles
    }

    /// Offers a tile as place q, described by what can be seen of it, or by nothing if it is only
    /// remembered.
    pub(crate) fn offer(
        &self,
        out: &mut Senses,
        q: usize,
        (i, here): (usize, usize),
        there: usize,
        seen: bool,
    ) -> f32 {
        let near = nearness(self.cost(i, here, there));
        let place = &mut out.places[q];
        out.goals[q] = there as i32;
        place[P_NEAR] = near;
        if self.boating {
            place[P_TAIL] = self.tail_wind(here, there).clamp(-1.5, 1.5) as f32;
        }
        if !seen {
            place[P_RECALLED] = 1.0;
            return near;
        }
        let thing = self.things[there];
        if thing.plant != NOTHING {
            raise(place, P_PLANT + thing.plant as usize, near * shown(thing.leaves));
        }
        if thing.pile != NOTHING {
            raise(place, P_PLANT + seen_as(thing.pile), near * shown(thing.heap));
        }
        if self.knows_pit(i, there) {
            let food = self.pit_on(there);
            raise(place, P_PLANT + seen_as(food.look), near * shown(food.amount as f32));
            place[P_STORE] = near * food.amount.min(1.0) as f32;
        }
        place[P_WATER] = near * thing.water;
        place[P_FIRE] = near * thing.fire as u8 as f32;
        if thing.home > 0.0 {
            place[P_HOME] = near * (0.5 + 0.5 * thing.home);
            place[P_STORE] = near * thing.heap.min(1.0);
        }
        if let Some(h) = self.home_on(there) {
            place[P_GUARDS] = near * self.guarded(h);
            place[P_RAIDED] = near * self.raided(h) as u8 as f32;
        }
        place[P_SLOW] = (1.0 - SPEED[self.ground_at(there) as usize] / 1.05) as f32;
        place[P_COVER] = self.in_cover(there) as u8 as f32;
        place[P_STONE] = near * self.stones_at(there) as u8 as f32;
        self.see_mine(there, near, place);
        self.describe_ground(there, near, place);
        self.see_walls(here, there, near, place);
        self.see_ground(i, here, there, near, place);
        self.see_grain(there, near, place);
        self.see_core(i, there, near, place);
        near
    }

    /// Fills in the places. `heading` is the way i goes when it has nowhere to go.
    pub fn sense_places(&self, i: usize, book: &Notebook, heading: &mut u8, out: &mut Senses) {
        let here = self.tile(i);
        let reach = self.sight();
        let (x0, y0) = self.map.grid.place(here);
        let [mut water, mut fire] = [(f64::MAX, None); 2];
        let mut meals: Vec<Meal> = Vec::with_capacity(16);
        self.each_in_view(here, |t| {
            let (x, y) = self.map.grid.place(t);
            let far = (((x - x0).pow(2) + (y - y0).pow(2)) as f64).sqrt();
            if far > reach || t == here {
                return;
            }
            let thing = self.things[t];
            if thing.water > 0.0 && far < water.0 && !self.is_deep(t) {
                water = (far, Some(t));
            }
            // One that got away catches the eye from twice as far.
            let far_fire = if self.tiles.blaze[t] > 0.0 { far / if self.has_buckets && self.tiles.home[t] >= 0 { 4.0 } else { 2.0 } } else { far };
            if thing.fire && far_fire < fire.0 {
                fire = (far_fire, Some(t));
            }
            let taste = |look: u8| 1.0 + 0.9 * book.taste(look) as f64;
            let of = |look: u8, amount: f32| {
                if look == NOTHING {
                    0.0
                } else {
                    amount as f64 * taste(look)
                }
            };
            let worth = of(thing.plant, thing.leaves).max(of(thing.pile, thing.heap));
            // What others have all the places at is no place to eat for now.
            let full = self.has_limits && worth > MORSEL && self.taken(AT_PLANT, t) > 0 && self.home_on(t).is_none();
            if full && self.food_use(t).is_some_and(|what| !self.has_room(i, what, t) && !self.is_dying_for(i, what)) {
                return;
            }
            if worth > MORSEL {
                meals.push((worth.min(2.0) / (2.0 + far), t, None));
            }
        });
        let away = |t: usize| {
            let (x, y) = self.map.grid.place(t);
            (((x - x0).pow(2) + (y - y0).pow(2)) as f64).sqrt()
        };
        for t in self.pits_of(i).filter(|&t| t != here) {
            if self.tiles.pit_look[t] < 0 && away(t) <= reach {
                continue;
            }
            // How much is left there it only learns on the spot.
            let much = if away(t) <= reach { self.tiles.pit[t].min(2.0) } else { 1.0 };
            let old = Recollection { tile: t, much: 1.0, ago: 0.0 };
            meals.push((much / (2.0 + away(t)), t, Some(old).filter(|_| away(t) > reach)));
        }
        for old in book.food(self).filter(|old| away(old.tile) > reach) {
            let worth = old.much as f64 * (1.0 - old.ago as f64);
            meals.push((worth / (2.0 + away(old.tile)), old.tile, Some(old)));
        }
        self.offer_water((i, here), water.1, book, out);
        self.offer_meals((i, here), meals, out);
        self.offer_home(i, here, book, out);
        self.offer_materials(i, here, out);
        self.offer_theirs(i, here, out);
        self.offer_company(i, here, reach, out);
        let threat = self.offer_animal(i, here, reach, out);
        if let Some(t) = fire.1.or_else(|| self.warm_ground(here, reach)) {
            self.offer(out, WARM_AT, (i, here), t, true);
        }
        if let Some(t) = self.body_in_view(i, here) {
            self.offer(out, BODY_AT, (i, here), t, true);
        }
        self.offer_onward((i, here), threat, heading, out);
        self.weigh_shots(i, out, ANIMAL);
        self.sense_land(i, book, out);
        self.sense_cores(i, here, out);
        self.offer_alarm(i, here, out);
        for q in 1..PLACES {
            if let Ok(t) = usize::try_from(out.goals[q]) {
                out.places[q][P_HARM_WAS] = book.harm_near(self, t);
            }
        }
    }

    /// The nearest dry tile in the steam of a hot spring in sight, unless one stands in it already.
    fn warm_ground(&self, here: usize, reach: f64) -> Option<usize> {
        let (grid, warm) = (self.map.grid, |t: usize| self.map.steam[t] > 0.6 && !self.tiles.wet[t]);
        let (x, y) = grid.centre(here);
        let away = |t: usize| {
            let (u, v) = grid.centre(t);
            (u - x).hypot(v - y)
        };
        let spring = self.map.hot.iter().map(|&t| t as usize).find(|&t| away(t) <= reach)?;
        if warm(here) {
            return None;
        }
        let (sx, sy) = grid.place(spring);
        let around = (-3..=3).flat_map(|dy| (-3..=3).filter_map(move |dx| grid.tile(sx + dx, sy + dy)));
        around.filter(|&t| warm(t)).min_by(|&a, &b| away(a).total_cmp(&away(b)))
    }

    fn offer_water(
        &self,
        (i, here): (usize, usize),
        seen: Option<usize>,
        book: &Notebook,
        out: &mut Senses,
    ) {
        if let Some(t) = seen {
            self.offer(out, DRINK_AT, (i, here), t, true);
            return;
        }
        let near = |old: Recollection| (nearness(self.cost(i, here, old.tile)), old);
        let best = book.water(self).filter(|old| old.tile != here).map(near);
        if let Some((_, old)) = best.max_by(|a, b| a.0.total_cmp(&b.0)) {
            let near = self.offer(out, DRINK_AT, (i, here), old.tile, false);
            out.places[DRINK_AT][P_WATER_WAS] = near * old.much;
            out.places[DRINK_AT][P_AGO] = old.ago;
        }
    }

    /// The three best places to eat that are not beside each other.
    fn offer_meals(&self, (i, here): (usize, usize), mut meals: Vec<Meal>, out: &mut Senses) {
        for q in EAT_AT {
            let Some(k) = (0..meals.len()).max_by(|&a, &b| meals[a].0.total_cmp(&meals[b].0))
            else {
                return;
            };
            let (_, t, old) = meals[k];
            let near = self.offer(out, q, (i, here), t, old.is_none());
            if let Some(old) = old {
                out.places[q][P_FOOD_WAS] = near * old.much;
                out.places[q][P_AGO] = old.ago;
            }
            if self.agents.pits[i].contains(&(t as i32)) {
                out.places[q][P_STORE] = near;
            }
            let (x, y) = self.map.grid.place(t);
            meals.retain(|m| {
                let (mx, my) = self.map.grid.place(m.1);
                (((mx - x).pow(2) + (my - y).pow(2)) as f64) > APART * APART
            });
        }
    }

    /// The nearest home in sight that nobody owns any more.
    fn empty_home(&self, here: usize) -> Option<usize> {
        let (x, y) = self.map.grid.centre(here);
        let empty = |&h: &usize| self.homes.strength[h] > 0.0 && self.homes.owner[h] < 0 && self.homes.what[h] == 0;
        let far = |h: usize| {
            let (hx, hy) = self.map.grid.centre(self.homes.tile[h] as usize);
            (hx - x).hypot(hy - y)
        };
        let near = (0..self.homes.len()).filter(empty).map(|h| (far(h), h));
        let (_, h) = near.filter(|n| n.0 <= self.sight()).min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(self.homes.tile[h] as usize).filter(|&t| t != here)
    }

    /// Is there food in the home on tile t that is worth the way? It smells, and smoke and crumbs tell of it: whoever has
    /// the home in sight can tell.
    pub fn worth_robbing(&self, t: usize) -> bool {
        self.home_on(t).is_some() && self.things[t].heap as f64 > MORSEL
    }

    /// The nearest home in sight that is somebody else's and has food in it, or else the nearest without.
    fn offer_theirs(&self, i: usize, here: usize, out: &mut Senses) {
        let (x, y) = self.map.grid.centre(here);
        let mut best = (true, self.sight(), None);
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] >= WINDBREAK && self.homes.owner[h] >= 0 && self.is_roofed(h)) {
            let t = self.homes.tile[h] as usize;
            let (hx, hy) = self.map.grid.centre(t);
            let far = (hx - x).hypot(hy - y);
            let bare = !self.worth_robbing(t);
            let better = bare == best.0 && far < best.1 || !bare && best.0 && far < self.sight();
            if better && t != here && !self.belongs(i, h) && self.clear_view(here, t) {
                best = (bare, far, Some(t));
            }
        }
        if let Some(t) = best.2 {
            self.offer(out, THEIRS_AT, (i, here), t, true);
        }
    }

    /// Is someone at the door of the home on tile t, and near enough to be heard from here?
    fn hears_raid(&self, here: usize, t: usize) -> bool {
        let ((x, y), (hx, hy)) = (self.map.grid.centre(here), self.map.grid.centre(t));
        let near = (hx - x).hypot(hy - y) <= EARSHOT;
        near && self.home_on(t).is_some_and(|h| self.raided(h))
    }

    /// Home, or for whoever has none an empty one, and the nearest place with wood.
    fn offer_home(&self, i: usize, here: usize, book: &Notebook, out: &mut Senses) {
        let home = usize::try_from(self.agents.home[i]).ok().filter(|&t| self.roof(t) > 0.0);
        if let Some(t) = home {
            if t != here {
                let near = self.offer(out, LIVE_AT, (i, here), t, false);
                let place = &mut out.places[LIVE_AT];
                (place[P_MINE], place[P_HOME]) = (near, near);
                place[P_RAIDED] = self.hears_raid(here, t) as u8 as f32;
                if self.set.has(STOCKS) && self.clear_view(here, t) {
                    place[P_BLAZE] = near * self.heat_around(t) as f32;
                }
                self.see_smoke_and_water(i, t, near, place);
                if let Some(store) = book.store(self, t) {
                    (place[P_FOOD_WAS], place[P_AGO]) = (near * store.much, store.ago);
                }
            }
            return;
        }
        if let Some(t) = self.empty_home(here) {
            self.offer(out, LIVE_AT, (i, here), t, true);
        }
        let wood = usize::try_from(self.map.wood[here]).ok().filter(|&t| t != here);
        if let Some(t) = wood {
            let near = self.offer(out, BUILD_AT, (i, here), t, true);
            out.places[BUILD_AT][P_WOOD] = near * self.map.wood_at(t) as u8 as f32;
        }
    }

    /// Someone of the family, first a partner, then who is hungriest; and the nearest of all others.
    fn offer_company(&self, i: usize, here: usize, reach: f64, out: &mut Senses) {
        let a = &self.agents;
        let mut family = (f64::MAX, None);
        let mut other = (f64::MAX, None);
        let mut friend = (KNOWN / 2.0, None);
        let groups = self.set.has(GROUPS);
        // How many grown people are in view that one knows, and that one doesn't.
        let (mut friends, mut strangers) = (0.0, 0.0);
        let (mut cry, mut child) = (0.0f32, (f64::MAX, None));
        self.crowd.each(a.x[i], a.y[i], reach, |j| {
            if j == i || a.energy[j] <= 0.0 {
                return;
            }
            if self.parent_of(i, j) {
                // Its parents know the voice, and need not see it.
                let far = self.apart2(i, j).sqrt() / (reach + 1.0);
                cry = cry.max(self.cries(j) * (1.0 - 0.7 * far as f32));
                let (full, away) = (a.energy[j] / a.cap[j], self.tile(j) != here);
                if a.age[j] < ADULT && away && !a.carried[j] && full < child.0 {
                    child = (full, Some(j));
                }
            }
            let Some(d2) = self.sees(i, a.x[j], a.y[j], reach) else { return };
            if groups && a.age[j] >= ADULT {
                let how = self.knows(i, j);
                (friends, strangers) = (friends + how, strangers + 1.0 - how);
            }
            if a.carried[j] || self.tile(j) == here {
                return;
            }
            let kin = self.ours(i, j);
            let dear = if groups && !kin { self.knows(i, j) } else { 0.0 };
            if dear > friend.0 {
                friend = (dear, Some(j));
            }
            let strikes = groups && self.knows(i, j) < KNOWN;
            let d2 = if strikes { d2 / (STRIKING * STRIKING) } else { d2 };
            let glares = groups && self.wrongs(i, j) > KNOWN;
            let d2 = if glares { d2 / (GLARING * GLARING) } else { d2 };
            let full = a.energy[j] / a.cap[j];
            if kin && full < family.0 {
                family = (full, Some(j));
            } else if !kin && d2 < other.0 {
                other = (d2, Some(j));
            }
        });
        out.me[S_CRIES] = cry;
        out.me[S_FRIENDS] = (friends / CROWD).min(1.0);
        out.me[S_STRANGERS] = (strangers / CROWD).min(1.0);
        // A partner is noticed from further than one can see.
        let mate = usize::try_from(a.mate[i]).ok().filter(|&j| self.tile(j) != here);
        // Whoever made a noise just now draws the eye, even out of sight.
        let heard = self.heard(i).filter(|&(j, _)| self.tile(j) != here && !a.carried[j]);
        let meet = heard.map(|h| h.0).or(other.1);
        for (q, j) in [(FAMILY, mate.or(family.1)), (MEET, meet), (CHILD_AT, child.1), (FRIEND_AT, friend.1.filter(|_| friend.1 != meet))] {
            let Some(j) = j else { continue };
            let near = self.offer(out, q, (i, here), self.tile(j), true);
            self.describe(i, j, near, &mut out.places[q]);
            out.who[q] = j as i32;
            if let Some((_, loud)) = heard.filter(|h| q == MEET && h.0 == j) {
                raise(&mut out.places[q], P_RAIDED, loud);
            }
        }
    }

    /// The nearest animal. Returns where it is if it hunts or has turned on people.
    fn offer_animal(&self, i: usize, here: usize, reach: f64, out: &mut Senses) -> Option<usize> {
        let mut nearest = (f64::MAX, None);
        self.each_animal_in_view(i, reach, |a, d2| {
            // Nobody walks up to a snake, and few see one.
            if self.animals.kind[a] == SNAKE {
                return;
            }
            let hunts = self.is_dangerous(a);
            // Whoever looks for game sees the wild ones first.
            let d2 = if hunts { 0.1 * d2 } else if self.animals.owner[a] >= 0 { KEPT_LOOKS_FAR * d2 } else { d2 };
            if d2 < nearest.0 && self.animal_tile(a) != here {
                nearest = (d2, Some(a));
            }
        });
        let a = nearest.1?;
        let t = self.animal_tile(a);
        let near = self.offer(out, ANIMAL, (i, here), t, true);
        out.places[ANIMAL][self.looks_like(a)] = near;
        self.describe_animal(a, near, &mut out.places[ANIMAL]);
        out.prey = a as i32;
        self.is_dangerous(a).then_some(t)
    }

    /// Straight on, as far as one can walk, or away from a hunter. Turns where the way ends.
    fn offer_onward(
        &self,
        (i, here): (usize, usize),
        threat: Option<usize>,
        heading: &mut u8,
        out: &mut Senses,
    ) {
        let (x, y) = self.map.grid.place(here);
        if let Some(t) = threat {
            let (tx, ty) = self.map.grid.place(t);
            *heading = direction((x - tx) as f64, (y - ty) as f64) as u8;
            out.places[ONWARD][P_ANIMAL] = out.places[ANIMAL][P_NEAR];
        }
        let ahead = |way: u8| {
            let (dx, dy) = (STEP_X[way as usize], STEP_Y[way as usize]);
            let free = |k: &i32| {
                let (px, py) = (x + dx * k, y + dy * k);
                self.map.passable(px - dx, py - dy, px, py)
                    && self.clear_ahead((px - dx, py - dy), (px, py), i)
                    && self.map.footing_kind(self.map.grid.tile(px, py).unwrap()) > FRESH
            };
            (1..=AHEAD).take_while(free).last().map(|k| (k, (x + dx * k, y + dy * k)))
        };
        // Straight on if there is room, else the turn with the most of it.
        let turns = [0, 1, 7, 2, 6, 3, 5, 4].map(|turn| (*heading - 1 + turn) % 8 + 1);
        let best = turns.into_iter().filter_map(|way| ahead(way).map(|(k, to)| (k, way, to)));
        let mut found: Option<(i32, u8, (i32, i32))> = None;
        for (k, way, to) in best {
            if found.is_none_or(|best| k > best.0) {
                found = Some((k, way, to));
            }
            if k >= 2 {
                break;
            }
        }
        if let Some((_, way, (gx, gy))) = found {
            *heading = way;
            let t = self.map.grid.tile(gx, gy).unwrap();
            out.goals[ONWARD] = t as i32;
            out.places[ONWARD][P_NEAR] = nearness(self.cost(i, here, t));
            out.places[ONWARD][P_ONWARD] = 1.0;
        }
    }

    /// Where the animal is that i runs after, as long as i sees it and it is out of reach.
    pub fn quarry(&self, i: usize, a: usize) -> Option<usize> {
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let far2 = self.sees(i, x, y, self.sight()).filter(|_| self.animals.food[a] > 0.0)?;
        let archer = self.is_archer(i) && self.odds_at_animal(i, a) > 0.0;
        (far2 > self.blow_reach(i).powi(2) && !archer).then(|| self.animal_tile(a))
    }

    /// The step that brings i closer to a tile, or None when it is there.
    pub fn step_towards(&self, i: usize, goal: usize) -> Option<u8> {
        if self.tile(i) == self.heart(goal) {
            return None;
        }
        let here = self.ground(i);
        let (gx, gy) = self.map.grid.centre(goal);
        let (px, py) = (self.agents.x[i], self.agents.y[i]);
        let Some((_, way)) = self.way(i, here, goal) else {
            return Some(direction(gx - px, gy - py) as u8);
        };
        if self.agents.blocked[i] || self.beside_wall(here) {
            return Some(way);
        }
        Some(self.to_the_middle(i, here, way))
    }

    /// Which way to go for the middle of the tile that a step leads to, so that nobody scrapes along cliffs.
    pub(crate) fn to_the_middle(&self, i: usize, here: usize, way: u8) -> u8 {
        let (x, y) = self.map.grid.place(here);
        let (nx, ny) = (x + STEP_X[way as usize], y + STEP_Y[way as usize]);
        direction(nx as f64 + 0.5 - self.agents.x[i], ny as f64 + 0.5 - self.agents.y[i]) as u8
    }
}
