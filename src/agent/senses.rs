//! What a mind is told: some places, each described in the same words, and what it feels of its own
//! body.

use super::views::shown;
use crate::constants::*;
use crate::simulation::World;
use crate::world::sunlight::brightness;

/// Tangent of 22.5 degrees: where one of the eight directions ends and the next begins.
const EDGE: f64 = 0.41421356237309503;

/// Which of the eight directions a point lies in, as the action that steps there.
#[inline(always)]
pub fn direction(dx: f64, dy: f64) -> usize {
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax.min(ay) > EDGE * ax.max(ay) {
        return if dy > 0.0 {
            if dx > 0.0 {
                2
            } else {
                4
            }
        } else if dx > 0.0 {
            8
        } else {
            6
        };
    }
    if ax >= ay {
        return if dx >= 0.0 { 1 } else { 5 };
    }
    if dy > 0.0 {
        3
    } else {
        7
    }
}

/// A tile near by, what there is on it, and which goals could be about it.
#[derive(Clone)]
pub struct Near {
    pub tile: u32,
    pub place: [f32; PLACE],
    pub can: [bool; ON_GROUND.len()],
}

/// A piece of work that others offer: the row of the job, its goal, and the place in the same words as any.
#[derive(Clone)]
pub struct Offer {
    pub job: u32,
    pub goal: u8,
    pub place: [f32; PLACE],
}

/// The numbers a mind receives, and the row of the nearest forager in each place.
#[derive(Clone)]
pub struct Senses {
    pub places: [[f32; PLACE]; PLACES],
    pub me: [f32; SELF],
    pub who: [i32; PLACES],
    /// The rows of whoever a gift would go to and a blow would land on, or -1.
    pub feeds: i32,
    pub faces: i32,
    /// The tile of each place, or -1.
    pub goals: [i32; PLACES],
    /// The tiles near by that something could be done to, described like places. Empty for whoever
    /// carries nothing and stands beside no wall.
    pub near: Vec<Near>,
    /// Work that somebody offers.
    pub work: Vec<Offer>,
    /// The row of the animal that one could run after, or -1.
    pub prey: i32,
    /// The ore below ground that is meant by MOUTH_AT: see `agents.seam`.
    pub seam: i32,
    /// The goal that one is at.
    pub at: u8,
}

impl Default for Senses {
    fn default() -> Self {
        Senses {
            places: [[0.0; PLACE]; PLACES],
            me: [0.0; SELF],
            who: [-1; PLACES],
            feeds: -1,
            faces: -1,
            goals: [-1; PLACES],
            near: vec![],
            work: vec![],
            prey: -1,
            seam: -1,
            at: IDLE,
        }
    }
}

#[inline(always)]
pub(super) fn raise(place: &mut [f32; PLACE], k: usize, v: f32) {
    place[k] = place[k].max(v);
}

impl World {
    pub fn sight(&self) -> f64 {
        if !self.set.has(NIGHT) {
            return SIGHT as f64;
        }
        SIGHT as f64 * (0.5 + 0.5 * (3.0 * brightness(self.tick)).min(1.0))
    }

    /// Squared distance to a point if i can see the tile it is on.
    #[inline(always)]
    pub(crate) fn sees(&self, i: usize, x: f64, y: f64, reach: f64) -> Option<f64> {
        let (px, py) = (self.agents.x[i], self.agents.y[i]);
        let d2 = (x - px) * (x - px) + (y - py) * (y - py);
        if d2 > reach * reach {
            return None;
        }
        let (dx, dy) = (x as i32 - px as i32, y as i32 - py as i32);
        let here = self.ground(i);
        if !self.haze.is_empty() {
            let there = self.map.grid.tile(x.floor() as i32, y.floor() as i32)?;
            let far = self.sees_through(here, there);
            if d2 > far * far {
                return None;
            }
        }
        self.views.clear(here, dx, dy).then_some(d2)
    }

    /// Is there anything between two tiles that hides one from the other? It says nothing of how far.
    pub fn clear_view(&self, from: usize, to: usize) -> bool {
        let ((x, y), (tx, ty)) = (self.map.grid.place(from), self.map.grid.place(to));
        let (dx, dy) = (tx - x, ty - y);
        dx.abs().max(dy.abs()) <= SIGHT && self.views.clear(from, dx, dy)
    }

    /// Everything that can be seen from everywhere, to compare.
    pub fn views_of_all(&self) -> Vec<[u32; super::views::SPAN]> {
        self.views.rows.clone()
    }

    /// The tile underfoot and the body. The places one could go to come from `sense_places`.
    pub fn sense(&self, i: usize, out: &mut Senses) {
        *out = Senses::default();
        let here = self.tile(i);
        self.see_here(i, &mut out.places[0], here);
        self.see_who_is_here(i, out);
        self.each_animal_in_view(i, REACH, |a, _| {
            out.places[0][self.looks_like(a)] = 1.0;
        });
        if let Some(a) = self.wild_neighbour(i) {
            self.describe_animal(a, 1.0, &mut out.places[0]);
        }
        self.feel(i, &mut out.me, here);
        self.feel_arms(i, &mut out.me);
        self.feel_alarm(i, &mut out.me);
        self.reach_out(i, out);
        self.feel_animals(i, &mut out.me);
        self.feel_mines(i, &mut out.me);
        self.feel_pail(i, out);
        self.look_for_ground(i, here, out);
    }

    /// Whom the hands of i would feed, and whom or what they would strike.
    fn reach_out(&self, i: usize, out: &mut Senses) {
        let (a, me) = (&self.agents, &mut out.me);
        let flag = |b: bool| b as u8 as f32;
        if let Some(j) = self.neighbour(i) {
            out.feeds = j as i32;
            me[S_FEEDS] = (1.0 - (a.energy[j] + a.broth[j]) / a.cap[j]).max(0.0) as f32;
            me[S_FEEDS_CHILD] = flag(self.parent_of(i, j) && a.age[j] < ADULT);
            me[S_FEEDS_KIN] = flag(a.line[i] == a.line[j]);
        }
        if let Some((j, _)) = self.enemy(i) {
            out.faces = j as i32;
            me[S_FACES] = (a.held[j] / (HANDS * a.mass[j])) as f32;
            me[S_FACES_KIN] = flag(a.line[i] == a.line[j]);
            me[S_FACES_ASLEEP] = flag(a.asleep[j] > 0);
        }
        if let Some(h) = self.strange_home(i) {
            me[S_RAIDS] = (self.tiles.pile[self.homes.tile[h] as usize] / LARDER).min(1.0) as f32;
            me[S_GUARDS] = self.guarded(h);
            me[S_DOOR] = 0.5 * self.homes.door[h] as f32;
        }
        if let Some(h) = self.home_on(self.tile(i)).filter(|&h| self.belongs(i, h)) {
            me[S_DOOR] = 0.5 * self.homes.door[h] as f32;
            me[S_WOOD] = (self.homes.wood[h] / WOODPILE) as f32;
        }
    }

    /// Calls `f` with every tile in clear view that has anything on it.
    pub fn each_in_view(&self, here: usize, mut f: impl FnMut(usize)) {
        let (x0, y0) = (here % self.set.w, here / self.set.w);
        let half = SIGHT as usize;
        for y in y0.saturating_sub(half)..(y0 + half + 1).min(self.set.h) {
            let mut bits = self.views.rows[here][y + half - y0] & self.marks.window(x0, y);
            while bits != 0 {
                f(y * self.set.w + x0 + bits.trailing_zeros() as usize - half);
                bits &= bits - 1;
            }
        }
    }

    fn see_here(&self, i: usize, spot: &mut [f32; PLACE], here: usize) {
        spot[P_SLOW] = (1.0 - SPEED[self.ground_at(here) as usize] / 1.05) as f32;
        spot[P_COVER] = self.in_cover(here) as u8 as f32;
        spot[P_STONE] = self.stones_at(here) as u8 as f32;
        if let Some((_, food)) = self.within_reach(i, here) {
            spot[P_PLANT + seen_as(food.look)] = shown(food.amount as f32);
        }
        if self.knows_pit(i, here) {
            spot[P_STORE] = self.tiles.pit[here].min(1.0) as f32;
        }
        spot[P_WATER] = self.drinks_from(i, here).is_some() as u8 as f32;
        spot[P_FIRE] = (self.tiles.fire[here] > 0) as u8 as f32;
        spot[P_UNDERFOOT] = 1.0;
        spot[P_WOOD] = self.map.wood_at(here) as u8 as f32;
        spot[P_HOME] = self.things[here].home;
        self.see_mine(here, 1.0, spot);
        self.describe_ground(here, 1.0, spot);
        self.see_walls(here, here, 1.0, spot);
        self.see_ground(i, here, here, 1.0, spot);
        self.see_grain(here, 1.0, spot);
        self.see_core(i, here, 1.0, spot);
        if let Some(h) = self.home_on(here) {
            spot[P_GUARDS] = self.guarded(h);
            spot[P_RAIDED] = self.raided(h) as u8 as f32;
            spot[P_STORE] = self.tiles.pile[here].min(1.0) as f32;
            spot[P_MINE] = (self.agents.home[i] == here as i32) as u8 as f32;
        }
    }

    /// How well a home is guarded, from 0 to 1.
    pub(super) fn guarded(&self, h: usize) -> f32 {
        (self.guards(h) as f32 / 3.0).min(1.0)
    }

    /// What i knows of forager j at a glance.
    pub(crate) fn describe(&self, i: usize, j: usize, near: f32, place: &mut [f32; PLACE]) {
        let a = &self.agents;
        let marks = [
            (P_FORAGER, true),
            (P_MATE, a.mate[i] == j as i32),
            (P_MOTHER, a.mother[i] >= 0 && a.mother[i] == a.uid[j]),
            (P_CHILD, a.mother[j] == a.uid[i] || a.father[j] == a.uid[i]),
            (P_KIN, a.line[j] == a.line[i]),
            (P_HUNGRY, a.energy[j] < 0.4 * a.cap[j]),
            (P_LADEN, a.held[j] > 0.0),
            (P_SICK, a.sick[j] > 0),
            (P_ASLEEP, a.asleep[j] > 0),
        ];
        for (k, _) in marks.into_iter().filter(|m| m.1) {
            raise(place, k, near);
        }
        if self.parent_of(i, j) {
            raise(place, P_CRIES, near * self.cries(j));
        }
        self.see_arms(i, j, near, place);
        self.recognise(i, j, near, place);
    }

    /// How loud j cries: a child does so when it is less than half full, the hungrier the louder.
    pub(crate) fn cries(&self, j: usize) -> f32 {
        let a = &self.agents;
        if !self.set.has(GROUPS) || a.age[j] >= ADULT || a.energy[j] <= 0.0 {
            return 0.0;
        }
        (1.0 - 2.0 * (a.energy[j] + a.broth[j]) / a.cap[j]).max(0.0) as f32
    }

    fn see_who_is_here(&self, i: usize, out: &mut Senses) {
        let mut closest = f64::MAX;
        self.each_near(i, REACH, |j| {
            self.describe(i, j, 1.0, &mut out.places[0]);
            if self.apart2(i, j) < closest {
                (closest, out.who[0]) = (self.apart2(i, j), j as i32);
            }
        });
    }

    /// Calls `f` with every animal that i can see, and its squared distance.
    pub(super) fn each_animal_in_view(&self, i: usize, reach: f64, mut f: impl FnMut(usize, f64)) {
        self.game_near.each(self.agents.x[i], self.agents.y[i], reach, |a| {
            let (x, y) = (self.animals.x[a], self.animals.y[a]);
            let seen = if self.animals.food[a] > 0.0 { self.sees(i, x, y, reach) } else { None };
            if let Some(d2) = seen.filter(|&d2| !self.escapes_eye(a, d2)) {
                f(a, d2);
            }
        });
    }

    fn feel(&self, i: usize, o: &mut [f32; SELF], here: usize) {
        let a = &self.agents;
        let lit = self.light();
        let flag = |b: bool| b as u8 as f32;
        let warmth = (self.feels(i, here, lit) - self.critical(i)) / 20.0;
        let mass = a.mass[i];
        o[S_ENERGY] = (a.energy[i] / a.cap[i]) as f32;
        o[S_GUT] = (a.gut[i] / (GUT * mass)) as f32;
        o[S_WATER] = (a.water[i] / WATER_FULL) as f32;
        o[S_COLD] = ((BODY_TEMPERATURE - a.core[i]) / (BODY_TEMPERATURE - COLD_CORE)) as f32;
        o[S_HOT] = (warmth - 0.4).max(0.0) as f32;
        o[S_AIR] = warmth.clamp(-1.0, 1.0) as f32;
        o[S_HURT] = a.hurt[i] as f32;
        o[S_PAIN] = (5.0 * (a.hurt[i] - a.felt[i]).max(0.0)) as f32;
        o[S_TIRED] = a.tired[i] as f32;
        o[S_SICK] = flag(a.sick[i] > 0);
        o[S_POISON] = a.poison[i].min(1.0) as f32;
        o[S_BITTER] = a.bitter[i] as f32;
        o[S_SWEET] = a.sweet[i] as f32;
        o[S_AGE] = (a.age[i] as f64 / (80 * LIFE_YEAR) as f64) as f32;
        o[S_INFANT] = flag(a.age[i] < NURSING);
        o[S_FEMALE] = flag(a.female[i]);
        o[S_READY] = flag(a.ready[i]);
        o[S_PREGNANT] = flag(a.pregnant[i] > 0);
        o[S_COMPANY] = a.company[i] as f32;
        (o[S_NAMED], o[S_DREADED], o[S_LEARNS]) = (a.named[i], a.dreaded[i], flag(a.master[i] >= 0));
        o[S_LIGHT] = lit as f32;
        o[S_SEASON] = self.warm_days() as f32;
        o[S_TURNS] = self.turning() as f32;
        o[S_SUN] = self.sun_side() as f32;
        if self.set.has(NIGHT) {
            let hour = (self.tick % DAY) as f64 / DAY as f64;
            o[S_HOUR] = hour as f32;
            o[S_UNTIL_DARK] = (DAYLIGHT - hour).max(0.0) as f32;
            o[S_UNTIL_LIGHT] = if hour < DAYLIGHT { 0.0 } else { (1.0 - hour) as f32 };
        }
        o[S_STORM] = flag(self.weather[0] > 0);
        o[S_BLOCKED] = flag(a.blocked[i]);
        o[S_MOVED] = (a.moved[i] / (BASE_SPEED * self.walks_at)) as f32;
        o[S_SWIMS] = flag(self.in_water(i, here));
        if self.boating {
            let (x, y) = self.wind_now();
            o[S_WIND] = (x * x + y * y).sqrt() as f32;
            if let Some(b) = self.aboard(i) {
                (o[S_ABOARD], o[S_HULL]) = (1.0, self.boats.water[b] as f32);
            }
        }
        o[S_HOLDS] = (a.held[i] / (HANDS * mass)) as f32;
        o[S_TOOL] = a.tool[i] as f32;
        o[S_HELPED] = flag(a.helped[i] >= 0);
        o[S_STRUCK] = flag(a.harmed[i] >= 0);
        o[S_ATE] = flag(a.ate[i] >= 0);
        o[S_WORKED] = flag(a.worked[i]);
        o[S_SOAKED] = a.soaked[i] as f32;
        o[S_ONE] = 1.0;
        o[S_TIMBER] = if a.rock[i] || a.coal[i] { 0.0 } else { a.load[i] as f32 };
        o[S_ROCK] = if a.rock[i] && !a.ore[i] && !a.earth[i] { a.load[i] as f32 } else { 0.0 };
        o[S_ORE] = if a.rock[i] && a.ore[i] { a.load[i] as f32 } else { 0.0 };
        o[S_EARTH] = if a.rock[i] && a.earth[i] { a.load[i] as f32 } else { 0.0 };
        o[S_CUT] = if a.load[i] > 0.0 { a.cut[i] as f32 } else { 0.0 };
        o[S_IRON] = a.iron[i] as f32;
        o[S_POINTS] = (a.points[i] / QUIVER) as f32;
        o[S_REEK] = self.tiles.reek[here] as f32;
        o[S_STEEPED] = a.steeped[i] as f32;
        o[S_BEARS] = flag(a.bears[i] >= 0);
    }
}
