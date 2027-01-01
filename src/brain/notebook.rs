//! What a mind writes down: how each plant agreed with it, where food, water and danger were, and
//! who was good or bad to it. One look is enough, which no slow change of connections can match.

use crate::agent::senses::Senses;
use crate::agent::views::NOTHING;
use crate::constants::*;
use crate::simulation::World;

/// Places it can remember, and the tiles within which two count as one.
const SPOTS: usize = 6;
const SAME: f64 = 3.0;
const PEOPLE: usize = 8;
/// Food in a store that counts as full.
const LARDER: f32 = 5.0;

#[derive(Clone, Copy, Default)]
struct Spot {
    x: f64,
    y: f64,
    /// How much was there when it last looked, from 0 to 1, and when that was.
    much: f32,
    when: i32,
}

/// A place as it is remembered: how much was there, and how long ago that was, from 0 to 1.
#[derive(Clone, Copy)]
pub struct Recollection {
    pub tile: usize,
    pub much: f32,
    pub ago: f32,
}

/// Ticks after which a memory is about two thirds of the way from fresh to old.
const LONG_AGO: f32 = 400.0;

fn ago(w: &World, when: i32) -> f32 {
    1.0 - (-((w.tick - when) as f32) / LONG_AGO).exp()
}

#[derive(Clone)]
pub struct Notebook {
    /// How each look of plant has agreed with it, from -1 to 1; 0 when it knows nothing.
    pub tastes: [f32; LOOKS],
    food: [Spot; SPOTS],
    water: [Spot; SPOTS],
    harm: [Spot; SPOTS],
    /// Where there were strangers, or fresh signs of them.
    strangers: [Spot; SPOTS],
    /// The store at home.
    store: Spot,
    /// Who they are, and what it thinks of them, from -1 to 1.
    people: [(i32, f32); PEOPLE],
    poison: f64,
}

impl Default for Notebook {
    fn default() -> Self {
        let empty = [Spot::default(); SPOTS];
        Notebook {
            tastes: [0.0; LOOKS],
            food: empty,
            water: empty,
            harm: empty,
            strangers: empty,
            store: Spot::default(),
            people: [(-1, 0.0); PEOPLE],
            poison: 0.0,
        }
    }
}

/// Notes a place, over the one nearby or else over the oldest or poorest of the others.
fn note(spots: &mut [Spot; SPOTS], new: Spot) {
    let near = |s: &Spot| s.much > 0.0 && (s.x - new.x).abs() + (s.y - new.y).abs() < SAME;
    let value = |s: &Spot| s.much * (-((new.when - s.when) as f32) / LONG_AGO).exp();
    let least = |a: &usize, b: &usize| value(&spots[*a]).total_cmp(&value(&spots[*b]));
    let known = (0..SPOTS).find(|&k| near(&spots[k]));
    let k = known.or_else(|| (0..SPOTS).min_by(least)).unwrap();
    if known.is_some() || new.much > value(&spots[k]) {
        spots[k] = new;
    }
}

/// What somebody can tell another in a moment: where there was food, and where it was hurt.
#[derive(Clone, Copy, Default)]
pub struct News {
    food: Spot,
    harm: Spot,
}

impl Notebook {
    /// The best food and the last danger that it remembers.
    pub fn news(&self, now: i32) -> News {
        let fresh = |s: &Spot| s.much * (-((now - s.when) as f32) / LONG_AGO).exp();
        let best = |spots: &[Spot; SPOTS]| *spots.iter().max_by(|a, b| fresh(a).total_cmp(&fresh(b))).unwrap();
        News { food: best(&self.food), harm: best(&self.harm) }
    }

    /// Writes down what it is told, unless it has seen that for itself since.
    pub fn hear(&mut self, told: News) {
        let News { food, harm } = told;
        let newer = |spots: &[Spot; SPOTS], s: &Spot| {
            let near = |o: &&Spot| o.much > 0.0 && (o.x - s.x).abs() + (o.y - s.y).abs() < SAME;
            s.much > 0.0 && spots.iter().find(near).is_none_or(|o| o.when < s.when)
        };
        if newer(&self.food, &food) {
            note(&mut self.food, food);
        }
        if newer(&self.harm, &harm) {
            note(&mut self.harm, harm);
        }
    }

    /// Writes down what happened to forager i in the last tick.
    pub fn write(&mut self, w: &World, i: usize) {
        let a = &w.agents;
        let look = a.ate[i];
        if (0..LOOKS as i8).contains(&look) {
            let worse = (a.poison[i] - self.poison).max(0.0) as f32;
            let verdict = (1.0 - 5.0 * worse).max(-1.0);
            self.lean(look as usize, verdict, 0.4);
        }
        self.poison = a.poison[i];
        let (x, y, when) = (a.x[i], a.y[i], w.tick);
        self.look_again(w, x, y);
        if a.home[i] == w.tile(i) as i32 {
            let much = (w.tiles.pile[w.tile(i)] as f32 / LARDER).min(1.0);
            self.store = Spot { x, y, much, when };
        }
        if a.last_action[i] == DRINK_UP && a.worked[i] {
            note(&mut self.water, Spot { x, y, much: 1.0, when });
        }
        if a.hurt[i] > a.felt[i] + 0.02 {
            note(&mut self.harm, Spot { x, y, much: 1.0, when });
        }
        for (uid, verdict) in [(a.helped[i], 1.0), (a.harmed[i], -1.0), (a.robbed_by[i], -a.robbed_of[i])] {
            if uid >= 0 {
                self.judge(uid, verdict);
            }
        }
    }

    /// Notes the food that i sees and does not dislike.
    pub fn spot_food(&mut self, w: &World, senses: &Senses) {
        for (goal, place) in senses.goals.iter().zip(&senses.places) {
            let Ok(t) = usize::try_from(*goal) else { continue };
            let thing = &w.things[t];
            let liked = |look: u8| look != NOTHING && self.taste(look) >= 0.0;
            let leaves = if liked(thing.plant) { thing.leaves } else { 0.0 };
            let much = leaves.max(if liked(thing.pile) { thing.heap } else { 0.0 }).min(1.0);
            if place[P_RECALLED] == 0.0 && much > 0.2 {
                let (x, y) = w.map.grid.centre(t);
                note(&mut self.food, Spot { x, y, much, when: w.tick });
            }
        }
    }

    /// Notes where i sees strangers, or what they left.
    pub fn spot_strangers(&mut self, w: &World, senses: &Senses) {
        for (q, place) in senses.places.iter().enumerate().filter(|(q, _)| *q > 0) {
            let Ok(t) = usize::try_from(senses.goals[q]) else { continue };
            let near = place[P_NEAR].max(0.05);
            let unknown = place[P_FORAGER] > 0.0 && place[P_KNOWN] < KNOWN * place[P_FORAGER];
            let much = (place[P_THEIRS] / near).max(unknown as u8 as f32).min(1.0);
            if place[P_RECALLED] == 0.0 && much > 0.3 {
                let (x, y) = w.map.grid.centre(t);
                note(&mut self.strangers, Spot { x, y, much, when: w.tick });
            }
        }
    }

    /// Whoever stands at a place it remembers sees what is there now.
    fn look_again(&mut self, w: &World, x: f64, y: f64) {
        let here = |s: &&mut Spot| s.much > 0.0 && (s.x - x).abs() + (s.y - y).abs() < 1.5;
        let most = |s: &Spot, of: &dyn Fn(usize) -> f32| {
            let t = s.y as usize * w.set.w + s.x as usize;
            let mut most = of(t);
            w.map.grid.sides(t, |n| most = most.max(of(n)));
            most.min(1.0)
        };
        for s in self.food.iter_mut().filter(here) {
            (s.much, s.when) = (most(s, &|t| w.things[t].leaves.max(w.things[t].heap)), w.tick);
        }
        for s in self.water.iter_mut().filter(here) {
            (s.much, s.when) = (most(s, &|t| w.things[t].water), w.tick);
        }
    }

    fn lean(&mut self, look: usize, verdict: f32, share: f32) {
        self.tastes[look] += share * (verdict - self.tastes[look]);
    }

    fn judge(&mut self, uid: i32, verdict: f32) {
        let weakest = |k: &usize| self.people[*k].1.abs();
        let known = (0..PEOPLE).find(|&k| self.people[k].0 == uid);
        let k = known.unwrap_or_else(|| {
            (0..PEOPLE).min_by(|a, b| weakest(a).total_cmp(&weakest(b))).unwrap()
        });
        let before = if known.is_some() { self.people[k].1 } else { 0.0 };
        self.people[k] = (uid, before + 0.5 * (verdict - before));
    }

    /// Adds what it remembers to what it senses.
    pub fn read(&self, w: &World, s: &mut Senses, tastes: bool, places: bool) {
        if tastes {
            for place in &mut s.places {
                let seen = (0..LOOKS).filter(|&k| place[P_PLANT + k] > 0.0);
                place[P_LIKED] =
                    seen.map(|k| place[P_PLANT + k] * self.tastes[k]).fold(0.0, |a: f32, v| {
                        if v.abs() > a.abs() {
                            v
                        } else {
                            a
                        }
                    });
            }
        }
        if !places {
            return;
        }
        let trust = |who: i32| {
            let known = |(uid, _): &&(i32, f32)| who >= 0 && *uid == w.agents.uid[who as usize];
            self.people.iter().find(known).map_or(0.0, |(_, trust)| *trust)
        };
        for (place, &who) in s.places.iter_mut().zip(&s.who) {
            place[P_TRUST] = trust(who);
        }
        (s.me[S_FEEDS_TRUST], s.me[S_FACES_TRUST]) = (trust(s.feeds), trust(s.faces));
    }

    /// What it thinks of a look of plant, from -1 to 1.
    pub fn taste(&self, look: u8) -> f32 {
        self.tastes.get(look as usize).copied().unwrap_or(0.0)
    }

    pub fn food<'a>(&'a self, w: &'a World) -> impl Iterator<Item = Recollection> + 'a {
        recall(&self.food, w)
    }

    pub fn water<'a>(&'a self, w: &'a World) -> impl Iterator<Item = Recollection> + 'a {
        recall(&self.water, w)
    }

    /// What was in the store at tile t, if it has been there.
    pub fn store(&self, w: &World, t: usize) -> Option<Recollection> {
        recall(std::slice::from_ref(&self.store), w).find(|store| store.tile == t)
    }

    /// How badly it was hurt around a tile.
    pub fn harm_near(&self, w: &World, t: usize) -> f32 {
        around(&self.harm, w, t)
    }

    /// How much there was of strangers around a tile.
    pub fn strangers_near(&self, w: &World, t: usize) -> f32 {
        around(&self.strangers, w, t)
    }
}

/// The strongest memory near a tile, less the older it is.
fn around(spots: &[Spot], w: &World, t: usize) -> f32 {
    let (x, y) = w.map.grid.centre(t);
    let close = |s: &&Spot| (s.x - x).abs() + (s.y - y).abs() < 2.0 * SAME;
    spots.iter().filter(close).map(|s| s.much * (1.0 - ago(w, s.when))).fold(0.0, f32::max)
}

fn recall<'a>(spots: &'a [Spot], w: &'a World) -> impl Iterator<Item = Recollection> + 'a {
    spots.iter().filter(|s| s.much > 0.0).map(|s| Recollection {
        tile: s.y as usize * w.set.w + s.x as usize,
        much: s.much,
        ago: ago(w, s.when),
    })
}
