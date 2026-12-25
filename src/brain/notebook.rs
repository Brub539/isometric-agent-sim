//! What a mind writes down: how each plant agreed with it, where food, water and danger were, and
//! who was good or bad to it. One look is enough, which no slow change of connections can match.

use crate::agent::senses::Senses;
use crate::constants::*;
use crate::simulation::World;

/// Places it can remember, and the tiles within which two count as one.
const SPOTS: usize = 6;
const SAME: f64 = 3.0;
const PEOPLE: usize = 8;

#[derive(Clone, Copy, Default)]
struct Spot {
    x: f64,
    y: f64,
    /// How much was there, fading with time.
    worth: f32,
}

#[derive(Clone)]
pub struct Notebook {
    /// How each look of plant has agreed with it, from -1 to 1; 0 when it knows nothing.
    pub tastes: [f32; LOOKS],
    food: [Spot; SPOTS],
    water: [Spot; SPOTS],
    harm: [Spot; SPOTS],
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
            people: [(-1, 0.0); PEOPLE],
            poison: 0.0,
        }
    }
}

/// Notes a place, over the one nearby or else over the least of the others.
fn note(spots: &mut [Spot; SPOTS], x: f64, y: f64, worth: f32) {
    let near = |s: &Spot| s.worth > 0.0 && (s.x - x).abs() + (s.y - y).abs() < SAME;
    let least = |a: &usize, b: &usize| spots[*a].worth.total_cmp(&spots[*b].worth);
    let k = (0..SPOTS).find(|&k| near(&spots[k])).or_else(|| (0..SPOTS).min_by(least)).unwrap();
    if near(&spots[k]) || worth > spots[k].worth {
        spots[k] = Spot { x, y, worth: worth.max(spots[k].worth) };
    }
}

impl Notebook {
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
        let (x, y) = (a.x[i], a.y[i]);
        for s in self.food.iter_mut().chain(&mut self.water).chain(&mut self.harm) {
            s.worth *= 0.9998;
        }
        if look >= 0 {
            note(&mut self.food, x, y, 1.0);
        }
        if a.last_action[i] == DRINK_UP && a.worked[i] {
            note(&mut self.water, x, y, 1.0);
        }
        if a.hurt[i] > a.felt[i] + 0.02 {
            note(&mut self.harm, x, y, 1.0);
        }
        for (uid, verdict) in [(a.helped[i], 1.0), (a.harmed[i], -1.0)] {
            if uid >= 0 {
                self.judge(uid, verdict);
            }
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

    /// Sees someone eat, and thinks a little more of that plant if they do.
    pub fn watch(&mut self, look: usize, theirs: &Notebook) {
        self.lean(look, theirs.tastes[look], 0.1);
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
        for (q, who) in s.who.iter().enumerate() {
            if let Some((_, trust)) =
                self.people.iter().find(|(uid, _)| *who >= 0 && *uid == w.agents.uid[*who as usize])
            {
                s.places[q][P_TRUST] = *trust;
            }
        }
    }

    /// What it thinks of a look of plant, from -1 to 1.
    pub fn taste(&self, look: u8) -> f32 {
        self.tastes.get(look as usize).copied().unwrap_or(0.0)
    }

    pub fn food<'a>(&'a self, w: &'a World) -> impl Iterator<Item = (usize, f32)> + 'a {
        recall(&self.food, w)
    }

    pub fn water<'a>(&'a self, w: &'a World) -> impl Iterator<Item = (usize, f32)> + 'a {
        recall(&self.water, w)
    }

    /// How badly it was hurt around a tile.
    pub fn harm_near(&self, w: &World, t: usize) -> f32 {
        let (x, y) = w.map.grid.centre(t);
        let close = |s: &&Spot| (s.x - x).abs() + (s.y - y).abs() < 2.0 * SAME;
        self.harm.iter().filter(close).map(|s| s.worth).fold(0.0, f32::max)
    }
}

/// The tiles of the places it still remembers, and how much was there.
fn recall<'a>(spots: &'a [Spot], w: &'a World) -> impl Iterator<Item = (usize, f32)> + 'a {
    let tile = |s: &Spot| (s.y as usize * w.set.w + s.x as usize, s.worth);
    spots.iter().filter(|s| s.worth > 0.05).map(tile)
}
