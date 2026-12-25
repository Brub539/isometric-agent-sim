//! What a mind is told: nine places, each described in the same words, and what it feels of its own
//! body.

use super::views::{NOTHING, SPAN};
use crate::constants::*;
use crate::simulation::World;
use crate::world::animals::CHASING;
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

/// The numbers a mind receives, and the row of the nearest forager in each place.
#[derive(Clone)]
pub struct Senses {
    pub places: [[f32; PLACE]; PLACES],
    pub me: [f32; SELF],
    pub who: [i32; PLACES],
}

impl Default for Senses {
    fn default() -> Self {
        Senses { places: [[0.0; PLACE]; PLACES], me: [0.0; SELF], who: [-1; PLACES] }
    }
}

/// 1 when touching, 0 when out of sight.
#[inline(always)]
fn nearness(d2: f64) -> f32 {
    (1.0 - d2.sqrt() / (SIGHT as f64 + 1.0)) as f32
}

/// Direction and nearness of each of the tiles around one.
fn bearings() -> &'static [(u32, u8, f32)] {
    static TABLE: std::sync::OnceLock<Vec<(u32, u8, f32)>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let bearing = |c: usize| {
            let (dx, dy) = ((c % SPAN) as i32 - SIGHT, (c / SPAN) as i32 - SIGHT);
            let d2 = (dx * dx + dy * dy) as u32;
            (d2, direction(dx as f64, dy as f64) as u8, nearness(d2 as f64))
        };
        (0..SPAN * SPAN).map(bearing).collect()
    })
}

#[inline(always)]
fn raise(place: &mut [f32; PLACE], k: usize, v: f32) {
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
    fn sees(&self, i: usize, x: f64, y: f64, reach: f64) -> Option<f64> {
        let (px, py) = (self.agents.x[i], self.agents.y[i]);
        let d2 = (x - px) * (x - px) + (y - py) * (y - py);
        if d2 > reach * reach {
            return None;
        }
        let (dx, dy) = (x as i32 - px as i32, y as i32 - py as i32);
        self.views.clear(self.tile(i), dx, dy).then_some(d2)
    }

    pub fn sense(&self, i: usize, out: &mut Senses) {
        *out = Senses::default();
        let here = self.tile(i);
        let reach = self.sight();
        self.see_far(&mut out.places, here, reach);
        self.see_close(i, &mut out.places, here);
        self.see_foragers(i, out, reach);
        self.see_animals(i, &mut out.places, reach);
        self.feel(i, &mut out.me, here);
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

    /// Plants, food, water and fire in clear view.
    fn see_far(&self, p: &mut [[f32; PLACE]; PLACES], here: usize, reach: f64) {
        let bearings = bearings();
        let far = (reach * reach) as u32;
        let (x0, y0) = (here % self.set.w, here / self.set.w);
        let half = SIGHT as usize;
        for y in y0.saturating_sub(reach as usize)..(y0 + reach as usize + 1).min(self.set.h) {
            let r = y + half - y0;
            let mut bits = self.views.rows[here][r] & self.marks.window(x0, y);
            while bits != 0 {
                let c = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let (d2, way, near) = bearings[r * SPAN + c];
                if d2 > far || d2 == 0 {
                    continue;
                }
                let thing = self.things[y * self.set.w + x0 + c - half];
                let place = &mut p[way as usize];
                if thing.plant != NOTHING {
                    raise(place, P_PLANT + thing.plant as usize, near * thing.leaves);
                }
                if thing.pile != NOTHING {
                    raise(place, P_PLANT + thing.pile as usize, near);
                }
                if thing.wet {
                    raise(place, P_WATER, near);
                }
                if thing.fire {
                    raise(place, P_FIRE, near);
                }
                if thing.home > 0.0 {
                    raise(place, P_HOME, near * (0.5 + 0.5 * thing.home));
                    if thing.pile != NOTHING {
                        raise(place, P_STORE, near);
                    }
                }
            }
        }
    }

    /// The tile underfoot and the lie of the eight around it.
    fn see_close(&self, i: usize, p: &mut [[f32; PLACE]; PLACES], here: usize) {
        let (x, y) = self.map.grid.place(here);
        let level = self.map.level[here] as i32;
        for (a, place) in p.iter_mut().enumerate() {
            let Some(t) = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else {
                place[P_BLOCKED] = 1.0;
                continue;
            };
            let climb = self.map.level[t] as i32 - level;
            let ground = self.ground_at(t);
            place[P_SLOPE] = 0.5 * climb.clamp(-2, 2) as f32;
            place[P_BLOCKED] = (climb.abs() > MAX_STEP) as u8 as f32;
            place[P_SLOW] = (1.0 - SPEED[ground as usize] / 1.05) as f32;
            place[P_COVER] = self.in_cover(t) as u8 as f32;
            place[P_STONE] = self.stones_at(t) as u8 as f32;
        }
        let spot = &mut p[0];
        if let Some((_, food)) = self.within_reach(i, here) {
            spot[P_PLANT + food.look as usize] = (0.5 + 0.5 * food.amount.min(1.0)) as f32;
        }
        spot[P_WATER] = self.can_drink(here) as u8 as f32;
        spot[P_FIRE] = (self.tiles.fire[here] > 0) as u8 as f32;
        spot[P_UNDERFOOT] = 1.0;
        spot[P_HOME] = self.things[here].home;
        if self.home_on(here).is_some() {
            spot[P_STORE] = self.tiles.pile[here].min(1.0) as f32;
        }
        self.know_home(i, p, here);
    }

    /// Everyone knows the way home.
    fn know_home(&self, i: usize, p: &mut [[f32; PLACE]; PLACES], here: usize) {
        let Some(home) = usize::try_from(self.agents.home[i]).ok().filter(|&t| self.roof(t) > 0.0)
        else {
            return;
        };
        let ((x, y), (hx, hy)) = (self.map.grid.place(here), self.map.grid.place(home));
        let (dx, dy) = ((hx - x) as f64, (hy - y) as f64);
        let far = (dx * dx + dy * dy).sqrt();
        let way = if far == 0.0 { 0 } else { direction(dx, dy) };
        p[way][P_MINE] = 1.0 / (1.0 + 0.1 * far) as f32;
    }

    fn see_foragers(&self, i: usize, out: &mut Senses, reach: f64) {
        let a = &self.agents;
        let mut closest = [f64::MAX; PLACES];
        self.crowd.each(a.x[i], a.y[i], reach, |j| {
            if j == i || a.energy[j] <= 0.0 {
                return;
            }
            let Some(d2) = self.sees(i, a.x[j], a.y[j], reach) else { return };
            let near = nearness(d2);
            let beside = d2 <= REACH * REACH;
            for q in [direction(a.x[j] - a.x[i], a.y[j] - a.y[i]), 0]
                .into_iter()
                .take(1 + beside as usize)
            {
                let place = &mut out.places[q];
                raise(place, P_FORAGER, near);
                if d2 < closest[q] || (d2 == closest[q] && (j as i32) < out.who[q]) {
                    (closest[q], out.who[q]) = (d2, j as i32);
                }
                let marks = [
                    (P_MOTHER, a.mother[i] >= 0 && a.mother[i] == a.uid[j]),
                    (P_CHILD, a.mother[j] == a.uid[i] || a.father[j] == a.uid[i]),
                    (P_KIN, a.line[j] == a.line[i]),
                    (P_HUNGRY, a.energy[j] < 0.4 * a.cap[j]),
                    (P_LADEN, a.held[j] > 0.0),
                    (P_SICK, a.sick[j] > 0),
                ];
                for (k, _) in marks.into_iter().filter(|m| m.1) {
                    raise(place, k, near);
                }
            }
        });
        // A partner is noticed from further than one can see.
        if a.mate[i] >= 0 {
            let j = a.mate[i] as usize;
            let far = self.apart2(i, j).sqrt();
            let near = (1.0 - far / (COURTING + 1.0)) as f32;
            raise(&mut out.places[direction(a.x[j] - a.x[i], a.y[j] - a.y[i])], P_MATE, near);
            if far <= MATE_REACH {
                raise(&mut out.places[0], P_MATE, near);
            }
        }
    }

    fn see_animals(&self, i: usize, p: &mut [[f32; PLACE]; PLACES], reach: f64) {
        for a in 0..self.animals.len() {
            if self.animals.food[a] <= 0.0 {
                continue;
            }
            let (x, y) = (self.animals.x[a], self.animals.y[a]);
            let Some(d2) = self.sees(i, x, y, reach) else { continue };
            let lurks = self.animals.kind[a] == STALKER && self.animals.mode[a] != CHASING;
            if lurks && d2 > COVER_SIGHT * COVER_SIGHT && self.in_cover(self.animal_tile(a)) {
                continue;
            }
            let k = P_ANIMAL + self.animals.kind[a] as usize;
            raise(&mut p[direction(x - self.agents.x[i], y - self.agents.y[i])], k, nearness(d2));
            if d2 <= REACH * REACH {
                raise(&mut p[0], k, nearness(d2));
            }
        }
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
        o[S_LIGHT] = lit as f32;
        o[S_SEASON] = self.season() as f32;
        o[S_STORM] = flag(self.weather[0] > 0);
        o[S_BLOCKED] = flag(a.blocked[i]);
        o[S_MOVED] = (a.moved[i] / BASE_SPEED) as f32;
        o[S_SWIMS] = flag(self.map.kind[here] == SEA || self.tiles.wet[here]);
        o[S_HOLDS] = (a.held[i] / (HANDS * mass)) as f32;
        o[S_TOOL] = a.tool[i] as f32;
        o[S_HELPED] = flag(a.helped[i] >= 0);
        o[S_STRUCK] = flag(a.harmed[i] >= 0);
        o[S_ATE] = flag(a.ate[i] >= 0);
        o[S_WORKED] = flag(a.worked[i]);
        o[S_ONE] = 1.0;
    }
}
