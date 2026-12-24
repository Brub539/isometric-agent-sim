//! What differs is only how the answers are found: which tiles can be
//! seen from which is worked out once per island, because hills never move, and tiles with anything on
//! them are marked in a bitmap, so a glance is a few ANDs of 21-bit rows.

use crate::settings::*;
use crate::simulation::World;
use crate::world::animals::CHASING;
use crate::world::sunlight::brightness;
use crate::world::terrain::Land;

const REACHES: usize = SIGHT as usize;
const SPAN: usize = 2 * REACHES + 1;
const EDGE: f64 = 0.41421356237309503;

#[inline(always)]
pub fn wedge(dx: f64, dy: f64) -> usize {
    let (ax, ay) = (dx.abs(), dy.abs());
    let (small, big) = if ax < ay { (ax, ay) } else { (ay, ax) };
    if small > EDGE * big {
        return if dy > 0.0 { if dx > 0.0 { 2 } else { 4 } } else if dx > 0.0 { 8 } else { 6 };
    }
    if ax >= ay {
        return if dx >= 0.0 { 1 } else { 5 };
    }
    if dy > 0.0 { 3 } else { 7 }
}

fn can_see(w: usize, level: &[i8], x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let n = dx.abs().max(dy.abs());
    let at = |x: i32, y: i32| level[y as usize * w + x as usize] as i32;
    let mine = at(x0, y0);
    let drop = 2 * (at(x1, y1) - mine) - 1;
    (1..n).all(|k| {
        let tx = x0 + (2 * dx * k + n).div_euclid(2 * n);
        let ty = y0 + (2 * dy * k + n).div_euclid(2 * n);
        2 * n * (at(tx, ty) - mine - 1) <= drop * k
    })
}

/// For every tile, the tiles in clear view: one row of bits for each of the 21 rows around it.
pub struct Views {
    rows: Vec<[u32; SPAN]>,
}

impl Views {
    pub fn new(w: usize, h: usize, level: &[i8]) -> Self {
        let far = SIGHT * SIGHT + 3 * SIGHT;
        let view = |t: usize| {
            let (x0, y0) = ((t % w) as i32, (t / w) as i32);
            let mut rows = [0u32; SPAN];
            for (r, row) in rows.iter_mut().enumerate() {
                for c in 0..SPAN {
                    let (dx, dy) = (c as i32 - SIGHT, r as i32 - SIGHT);
                    let (x, y) = (x0 + dx, y0 + dy);
                    if dx * dx + dy * dy <= far && x >= 0 && y >= 0 && x < w as i32 && y < h as i32 && can_see(w, level, x0, y0, x, y) {
                        *row |= 1 << c;
                    }
                }
            }
            rows
        };
        Views { rows: (0..w * h).map(view).collect() }
    }

    #[inline(always)]
    pub fn clear(&self, here: usize, dx: i32, dy: i32) -> bool {
        self.rows[here][(dy + SIGHT) as usize] >> (dx + SIGHT) & 1 == 1
    }
}

/// How far and in which direction each of the 21 x 21 tiles around one lies.
struct Bearing {
    d2: u32,
    wedge: u8,
    near: f32,
    exact: f64,
}

fn bearings() -> &'static [Bearing] {
    static TABLE: std::sync::OnceLock<Vec<Bearing>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let bearing = |c: usize| {
            let (dx, dy) = ((c % SPAN) as i32 - SIGHT, (c / SPAN) as i32 - SIGHT);
            let d2 = (dx * dx + dy * dy) as u32;
            let exact = near(d2 as f64, SIGHT as f64);
            Bearing { d2, wedge: wedge(dx as f64, dy as f64) as u8, near: exact as f32, exact }
        };
        (0..SPAN * SPAN).map(bearing).collect()
    })
}

pub const NOTHING: u8 = u8::MAX;

/// Everything on a tile that can be seen, close together in memory.
#[derive(Clone, Default)]
pub struct Thing {
    pub leaves: f64,
    pub shelter: f64,
    pub plant: u8,
    pub pile: u8,
    pub wet: bool,
    pub burning: bool,
    pub hearth: bool,
}

impl Thing {
    pub fn any(&self) -> bool {
        self.wet || self.burning || self.hearth || self.pile != NOTHING || self.shelter > 0.0
    }
}

/// The lie of the land around every tile, for its nine places: slope, blocked, slow, cover, open. Only
/// a river that dries or fills changes it.
pub struct Grounds(Vec<[[f32; 5]; PLACES]>);

fn slowness(kind: u8) -> f32 {
    (1.0 - SPEED[kind as usize] / 1.05) as f32
}

impl Grounds {
    pub fn new(w: usize, h: usize, map: &Land) -> Self {
        let (wi, hi) = (w as i32, h as i32);
        let level = |x: i32, y: i32| map.level[(y * wi + x) as usize] as i32;
        let around = |t: usize| {
            let (x0, y0) = (t as i32 % wi, t as i32 / wi);
            let mine = level(x0, y0);
            std::array::from_fn(|a| {
                let (mut x, mut y) = (x0 + STEP_X[a], y0 + STEP_Y[a]);
                let on_map = |x: i32, y: i32| x >= 0 && y >= 0 && x < wi && y < hi;
                if !on_map(x, y) {
                    return [0.0, 1.0, 0.0, 0.0, 0.0];
                }
                let d = level(x, y) - mine;
                let kind = map.kind[(y * wi + x) as usize];
                let mut n = 0;
                while a > 0 && n < SIGHT && on_map(x, y) && level(x, y) <= mine + 1 {
                    n += 1;
                    x += STEP_X[a];
                    y += STEP_Y[a];
                }
                [
                    d.clamp(-2, 2) as f32 * 0.5,
                    (d.abs() > MAX_STEP) as u8 as f32,
                    slowness(kind),
                    (kind == FOREST || kind == MARSH) as u8 as f32,
                    (n as f64 / SIGHT as f64) as f32,
                ]
            })
        };
        Grounds((0..w * h).map(around).collect())
    }

    /// Tile t of a river has filled or run dry.
    pub fn flood(&mut self, w: usize, h: usize, t: usize, wet: bool) {
        let slow = slowness(if wet { FRESH } else { SAND });
        for a in 0..PLACES {
            let (x, y) = ((t % w) as i32 - STEP_X[a], (t / w) as i32 - STEP_Y[a]);
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                self.0[y as usize * w + x as usize][a][2] = slow;
            }
        }
    }
}

/// One bit per tile, with a margin of SIGHT columns on the left so that windows never start before a row.
pub struct Marks {
    stride: usize,
    bits: Vec<u64>,
}

impl Marks {
    pub fn new(w: usize, h: usize) -> Self {
        let stride = (w + 2 * REACHES) / 64 + 2;
        Marks { stride, bits: vec![0; stride * h] }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, on: bool) {
        let k = x + REACHES;
        let word = &mut self.bits[y * self.stride + k / 64];
        *word = *word & !(1 << (k % 64)) | (on as u64) << (k % 64);
    }

    /// The 21 bits of row y centred on column x.
    #[inline(always)]
    fn window(&self, x: usize, y: usize) -> u32 {
        let (k, b) = (y * self.stride + x / 64, x % 64);
        let both = self.bits[k] as u128 | (self.bits[k + 1] as u128) << 64;
        (both >> b) as u32 & ((1 << SPAN) - 1)
    }
}

/// The numbers a mind receives, and the slot of the nearest forager in each place.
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

#[inline(always)]
fn put(place: &mut [f32; PLACE], k: usize, v: f64) {
    let v = v as f32;
    if v > place[k] {
        place[k] = v;
    }
}

#[inline(always)]
fn near(d2: f64, reach: f64) -> f64 {
    1.0 - d2.sqrt() / (reach + 1.0)
}

impl World {
    pub fn sight(&self) -> f64 {
        if !self.set.has(SUN) {
            return SIGHT as f64;
        }
        let b = 3.0 * brightness(self.tick);
        SIGHT as f64 * (0.5 + 0.5 * if b < 1.0 { b } else { 1.0 })
    }

    /// Squared distance to the point if i can see the tile it is on.
    #[inline(always)]
    pub fn sees_point(&self, i: usize, x: f64, y: f64, reach: f64) -> Option<f64> {
        let (ex, ey) = (x - self.agents.x[i], y - self.agents.y[i]);
        let d2 = ex * ex + ey * ey;
        if d2 > reach * reach {
            return None;
        }
        let (dx, dy) = (x as i32 - self.agents.x[i] as i32, y as i32 - self.agents.y[i] as i32);
        self.views.clear(self.tile(i), dx, dy).then_some(d2)
    }

    pub fn sees_animal(&self, i: usize, a: usize, reach: f64) -> Option<f64> {
        let d2 = self.sees_point(i, self.animals.x[a], self.animals.y[a], reach)?;
        let hidden = d2 > COVER_SIGHT * COVER_SIGHT
            && self.animals.kind[a] == STALKER
            && self.animals.mode[a] != CHASING
            && self.in_cover(self.animal_tile(a));
        (!hidden).then_some(d2)
    }

    /// Calls `f` with column, row and tile of everything marked that lies in clear view, row by row.
    #[inline(always)]
    pub fn each_in_view(&self, here: usize, mut f: impl FnMut(usize, usize, usize)) {
        let (w, h) = (self.set.w, self.set.h);
        let (x0, y0) = (here % w, here / w);
        let view = &self.views.rows[here];
        for y in y0.saturating_sub(REACHES)..(y0 + REACHES + 1).min(h) {
            let mut bits = view[y + REACHES - y0] & self.marks.window(x0, y);
            while bits != 0 {
                let x = x0 + bits.trailing_zeros() as usize - REACHES;
                bits &= bits - 1;
                f(x, y, y * w + x);
            }
        }
    }

    pub fn sense(&self, i: usize, out: &mut Senses) {
        *out = Senses::default();
        let here = self.tile(i);
        let reach = self.sight();
        self.see_surroundings(i, &mut out.places, here, reach);
        self.see_foragers(i, out, reach);
        self.see_animals(i, &mut out.places, reach);
        self.feel(i, &mut out.me, here);
    }

    fn see_surroundings(&self, i: usize, p: &mut [[f32; PLACE]; PLACES], here: usize, reach: f64) {
        let bearings = bearings();
        let far = (reach * reach) as u32;
        let (w, h) = (self.set.w, self.set.h);
        let (x0, y0) = (here % w, here / w);
        let view = &self.views.rows[here];
        let most = reach as usize;
        for y in y0.saturating_sub(most)..(y0 + most + 1).min(h) {
            let r = y + REACHES - y0;
            let mut bits = view[r] & self.marks.window(x0, y);
            while bits != 0 {
                let c = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let b = &bearings[r * SPAN + c];
                if b.d2 > far || b.d2 == 0 {
                    continue;
                }
                let thing = &self.things[y * w + x0 + c - REACHES];
                let place = &mut p[b.wedge as usize];
                let v = b.near;
                let mut put = |k: usize, v: f32| place[k] = if v > place[k] { v } else { place[k] };
                if thing.plant != NOTHING {
                    put(P_PLANT + thing.plant as usize, (b.exact * thing.leaves) as f32);
                }
                if thing.wet {
                    put(P_WATER, v);
                }
                if thing.pile != NOTHING {
                    put(P_PLANT + thing.pile as usize, v);
                }
                if thing.burning {
                    put(P_FIRE, v);
                }
                if thing.hearth {
                    put(P_HEARTH, v);
                }
                if thing.shelter > 0.0 {
                    put(P_SHELTER, (b.exact * thing.shelter) as f32);
                }
            }
        }

        for (o, g) in p.iter_mut().zip(&self.grounds.0[here]) {
            o[P_SLOPE] = g[0];
            o[P_BLOCKED] = g[1];
            o[P_SLOW] = g[2];
            o[P_COVER] = g[3];
            o[P_OPEN] = g[4];
        }
        let spot = &mut p[0];
        if let Some((_, look, b, _)) = self.within_reach(i, here) {
            spot[P_PLANT + look as usize] = (0.5 + 0.5 * if b < 1.0 { b } else { 1.0 }) as f32;
        }
        spot[P_WATER] = self.can_drink(here) as u8 as f32;
        spot[P_FIRE] = (self.tiles.burning[here] > 0) as u8 as f32;
        spot[P_HEARTH] = (self.tiles.hearth[here] > 0) as u8 as f32;
        spot[P_SHELTER] = self.tiles.shelter[here] as f32;
        spot[P_UNDERFOOT] = 1.0;
        for a in 0..PLACES {
            let (x, y) = (x0 as i32 + STEP_X[a], y0 as i32 + STEP_Y[a]);
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                let t = y as usize * w + x as usize;
                let old = self.tick - self.tiles.track_tick[t];
                if self.tiles.track_look[t] >= 0 && old < TRACKS_LAST {
                    p[a][P_TRACK + self.tiles.track_look[t] as usize] = (1.0 - old as f64 / TRACKS_LAST as f64) as f32;
                }
            }
        }
    }

    fn see_foragers(&self, i: usize, out: &mut Senses, reach: f64) {
        let mut closest = [1e18; PLACES];
        let (p, who) = (&mut out.places, &mut out.who);
        for &j in &self.speakers {
            let (ex, ey) = (self.agents.x[j] - self.agents.x[i], self.agents.y[j] - self.agents.y[i]);
            let d2 = ex * ex + ey * ey;
            if j != i && self.agents.energy[j] > 0.0 && d2 <= VOICE * VOICE {
                put(&mut p[wedge(ex, ey)], P_VOICE + self.agents.voice[j] as usize - 1, near(d2, VOICE));
            }
        }
        self.crowd.each(self.agents.x[i], self.agents.y[i], reach, |j| {
            if j == i || self.agents.energy[j] <= 0.0 {
                return;
            }
            let Some(d2) = self.sees_point(i, self.agents.x[j], self.agents.y[j], reach) else { return };
            let w = wedge(self.agents.x[j] - self.agents.x[i], self.agents.y[j] - self.agents.y[i]);
            let v = near(d2, SIGHT as f64);
            let family = self.agents.mother[i] == self.agents.uid[j] || (self.agents.mother[j] == self.agents.uid[i] && self.agents.age[j] < NURSING);
            let places = [w, 0];
            for &q in &places[..if d2 <= REACH * REACH { 2 } else { 1 }] {
                put(&mut p[q], P_FORAGER, v);
                if d2 < closest[q] || (d2 == closest[q] && (j as i32) < who[q]) {
                    closest[q] = d2;
                    who[q] = j as i32;
                }
                if self.agents.mate[i] == j as i32 {
                    put(&mut p[q], P_MATE, v);
                }
                if family {
                    put(&mut p[q], P_FAMILY, v);
                }
            }
        });
        if self.set.has(FACES) {
            for q in 0..PLACES {
                if who[q] >= 0 {
                    p[q][P_FACE] = (self.likeness(i, who[q] as usize) * near(closest[q], SIGHT as f64)) as f32;
                }
            }
        }
    }

    fn see_animals(&self, i: usize, p: &mut [[f32; PLACE]; PLACES], reach: f64) {
        for a in 0..self.animals.x.len() {
            let (ex, ey) = (self.animals.x[a] - self.agents.x[i], self.animals.y[a] - self.agents.y[i]);
            let d2 = ex * ex + ey * ey;
            if self.animals.food[a] <= 0.0 || d2 > HEARING * HEARING {
                continue;
            }
            let (w, kind) = (wedge(ex, ey), self.animals.kind[a] as usize);
            if self.animals.cry[a] {
                put(&mut p[w], P_CRY + self.facts.animal_cry[kind] as usize, near(d2, HEARING));
            }
            if self.sees_animal(i, a, reach).is_some() {
                let k = P_ANIMAL + self.facts.animal_look[kind] as usize;
                put(&mut p[w], k, near(d2, SIGHT as f64));
                if d2 <= REACH * REACH {
                    put(&mut p[0], k, near(d2, SIGHT as f64));
                }
            }
        }
    }

    fn feel(&self, i: usize, o: &mut [f32; SELF], here: usize) {
        let lit = self.light();
        let flag = |b: bool| b as u8 as f32;
        o[S_ENERGY] = (self.agents.energy[i] / self.agents.cap[i]) as f32;
        o[S_GUT] = (self.agents.gut[i] / (GUT * self.agents.mass[i])) as f32;
        o[S_WATER] = (self.agents.water[i] / WATER_FULL) as f32;
        o[S_COLD] = ((BODY_TEMPERATURE - self.agents.core[i]) / (BODY_TEMPERATURE - COLD_CORE)) as f32;
        let v = (self.feels(i, here, lit) - self.critical(i)) / 20.0;
        o[S_AIR] = v.clamp(-1.0, 1.0) as f32;
        o[S_HOT] = if v > 0.4 { (v - 0.4) as f32 } else { 0.0 };
        o[S_HURT] = self.agents.hurt[i] as f32;
        o[S_TIRED] = self.agents.tired[i] as f32;
        o[S_SICK] = flag(self.agents.sick[i] > 0);
        o[S_POISON] = if self.agents.poison[i] < 1.0 { self.agents.poison[i] as f32 } else { 1.0 };
        o[S_AGE] = (self.agents.age[i] as f64 / MAX_AGE as f64) as f32;
        o[S_LIGHT] = lit as f32;
        o[S_WARM_YEAR] = self.season() as f32;
        o[S_STORM] = flag(self.weather[0] > 0);
        o[S_BLOCKED] = flag(self.agents.blocked[i]);
        o[S_EFFORT] = (10.0 * self.agents.effort[i]) as f32;
        o[S_MOVED] = (self.agents.moved[i] / BASE_SPEED) as f32;
        o[S_BITTER] = self.agents.bitter[i] as f32;
        o[S_SWEET] = self.agents.sweet[i] as f32;
        o[S_HOLDS] = (self.agents.held[i] / (HANDS * self.agents.mass[i])) as f32;
        o[S_WORKED] = if self.agents.held[i] > 0.0 { self.agents.held_quality[i] as f32 } else { 0.0 };
        o[S_PREGNANT] = (self.agents.pregnant[i] as f64 / PREGNANCY as f64) as f32;
        o[S_READY] = flag(self.agents.ready[i]);
        o[S_FEMALE] = flag(self.agents.female[i]);
        o[S_INFANT] = flag(self.agents.age[i] < NURSING);
        o[S_SWIMS] = flag(self.map.kind[here] == SEA || self.tiles.wet[here]);
        let pain = self.agents.hurt[i] - self.agents.felt[i];
        o[S_PAIN] = if pain > 0.0 { (5.0 * pain) as f32 } else { 0.0 };
        o[S_HELPED] = flag(self.agents.helped[i] >= 0);
        o[S_STRUCK] = flag(self.agents.harmed[i] >= 0);
        o[S_COMPANY] = self.agents.company[i] as f32;
        if !self.set.has(HIDDEN_BODY) {
            for g in 0..BODY_GENES {
                o[S_BODY + g] = self.agents.genes[i][g] as f32;
            }
        }
        o[S_DID + DID[self.agents.last_action[i] as usize]] = 1.0;
        o[SELF - 1] = 1.0;
    }
}
