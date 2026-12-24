//! The record of a run: enough of it that any chart can be drawn later without running it again.
//!
//! Tables of columns, each number in its smallest honest type. `file` writes them as one block: eight bytes
//! `ISOSIM01`, the length of a JSON description as a u32, the description, then the columns, each starting
//! at a multiple of eight bytes. isosim/recording.py and web/recording.js read it.

use crate::columns::{AsColumn, Column};
use crate::learning::colony::{Colony, Inherit};
use crate::learning::genome::{Temper, HIDDEN, MEMORY, VALUE_HIDDEN};
use crate::learning::mind::{Mind, Thought, AGAIN, OPINIONS};
use crate::settings::*;
use crate::simulation::World;

trait Many {
    fn many(v: &[Self]) -> Column<'_>
    where
        Self: Sized;
}
macro_rules! one { ($($t:ty)*) => { $(impl Many for $t {
    fn many(v: &[Self]) -> Column<'_> { v.column() }
})* }; }
one!(i8 u8 u16 i32 u32 f32);
impl<T, const N: usize> Many for [T; N]
where
    [T]: AsColumn,
{
    fn many(v: &[Self]) -> Column<'_> {
        v.as_flattened().column()
    }
}

macro_rules! table {
    ($(#[$doc:meta])* $table:ident, $row:ident { $($(#[$d:meta])* $field:ident: $t:ty,)* }) => {
        $(#[$doc])*
        #[derive(Clone)]
        pub struct $row { $($(#[$d])* pub $field: $t,)* }
        #[derive(Clone, Default)]
        pub struct $table { rows: usize, $($field: Vec<$t>,)* }
        impl $table {
            pub fn push(&mut self, row: $row) {
                self.rows += 1;
                $(self.$field.push(row.$field);)*
            }
            fn columns(&self) -> Vec<(&'static str, Column<'_>)> {
                vec![$((stringify!($field), Many::many(&self.$field)),)*]
            }
        }
    };
}

/// Positions are kept in 64ths of a tile.
const FINE: f64 = 64.0;

table! {
    /// One life, from birth to death or to the end of the record.
    Lives, Life {
        uid: i32, mother: i32, father: i32, line: i32, generation: i32, female: u8,
        born: i32,
        /// -1 while it lives.
        died: i32,
        cause: u8, age_at_start: i32,
        x: u16, y: u16, last_x: u16, last_y: u16,
        children: i32, eaten: f32,
        genes: [f32; N_GENES],
        temper: [f32; TEMPERS],
        /// What its brain made of plants and animals at birth, and at the end. See `Mind::opinions`.
        instinct: [f32; OPINIONS],
        opinion: [f32; OPINIONS],
        /// How often it copied an elder, and how much of each look of plant it ate.
        lessons: u32,
        bites: [f32; LOOKS],
        /// Change of all connections since birth, relative to their size at birth.
        rewired: f32,
    }
}

table! {
    /// One forager at one moment.
    Moments, Moment {
        tick: i32, uid: i32, x: u16, y: u16,
        energy: u8, water: u8, hurt: u8, action: u8,
        value: f32, error: f32, surprise: f32, reward: f32,
        teacher: i32,
    }
}

table! {
    /// What a brain thinks of plants and animals at one moment.
    Beliefs, Belief { tick: i32, uid: i32, opinion: [f32; OPINIONS], }
}

table! {
    /// The state of the island and its people.
    Days, Day {
        tick: i32, population: i32, births: i32, deaths: [i32; 10], generation: f32,
        plants: f32, animals: [i32; 4], light: f32, season: f32, storm: u8, drought: u8, moisture: f32, fires: i32,
        actions: [i32; N_ACTIONS], meals: [f32; 9],
        genes: [f32; N_GENES], temper: [f32; TEMPERS],
        value: f32, error: f32, surprise: f32, reward: f32, lessons: i32,
    }
}

table! {
    /// Something that happened between two foragers, or to one. For a birth, b is the mother and detail the father; for
    /// a death, detail is the cause; for a meal, detail is the look of the food, amount the biomass, and b the ticks it took.
    Events, Event { tick: i32, kind: u8, a: i32, b: i32, x: u16, y: u16, detail: i32, amount: f32, }
}
pub const EVENTS: [&str; 5] = ["birth", "death", "meal", "hit", "gift"];

table! {
    /// The hidden facts, each time one of them changed.
    Truths, Truth { tick: i32, nature: [u8; LOOKS], rhythm: [u8; LOOKS], animal_look: [u8; 4], animal_cry: [u8; 4], }
}

table! {
    /// The brain of the one who was followed closely, whole. The first row is how it was born. `keep` is how much of
    /// itself each unit of memory keeps a tick, `again` the answers of `Mind::rethink` with memory and without.
    Brains, Brain { tick: i32, uid: i32, weights: [f32; Mind::WEIGHTS], keep: [f32; MEMORY], again: [f32; AGAIN], unaided: [f32; AGAIN], }
}

table! {
    /// Every tick of that brain, layer by layer. See `Thought` in learning/mind.rs.
    Thoughts, Tick {
        tick: i32, uid: i32, said: [f32; 5], probs: [f32; N_ACTIONS], places: [f32; PLACES * PLACE], me: [f32; SELF], hidden: [f32; PLACES * HIDDEN],
        judged: [f32; VALUE_HIDDEN], memory_in: [f32; MEMORY], memory: [f32; MEMORY],
    }
}

pub const TEMPERS: usize = 20;
pub const TEMPER_NAMES: [&str; TEMPERS] = [
    "hunger", "thirst", "cold", "hurt", "tiredness", "loneliness", "nausea", "sweet", "bitter", "curiosity", "explore", "imitate", "rate",
    "gamma", "lambda", "units", "fast", "critic", "sharp", "love",
];

pub fn temper_row(t: &Temper) -> [f32; TEMPERS] {
    let [a, b, c, d, e, f, g] = t.wants;
    [a, b, c, d, e, f, g, t.sweet, t.bitter, t.curiosity, t.explore, t.imitate, t.rate, t.gamma, t.lambda, t.units as f32, t.fast, t.critic, t.sharp, t.love]
}

/// How often to write things down, in ticks. Zero means never.
#[derive(Clone, Copy)]
pub struct Rhythm {
    pub moments: i32,
    pub beliefs: i32,
    pub days: i32,
    /// Whom to follow closely, by uid, and from which tick to which; and how often to keep its whole brain meanwhile.
    pub follow: i32,
    pub from: i32,
    pub until: i32,
    pub brains: i32,
}

/// A meal that may still be going on.
#[derive(Clone, Copy)]
struct Meal {
    uid: i32,
    tile: usize,
    tick: i32,
    event: usize,
}
/// Ticks between two bites of one meal.
const PAUSE: i32 = 5;

pub struct Recorder {
    pub rhythm: Rhythm,
    eating: Vec<Option<Meal>>,
    seed: u64,
    began: i32,
    open: Vec<Option<Box<Life>>>,
    pub lives: Lives,
    pub moments: Moments,
    pub beliefs: Beliefs,
    pub days: Days,
    pub events: Events,
    pub truths: Truths,
    pub brains: Brains,
    pub thoughts: Thoughts,
    known: [u8; 2 * LOOKS + 8],
    births: i32,
    deaths: [i32; 10],
    actions: [i32; N_ACTIONS],
    meals: [f32; 9],
    lessons: i32,
}

fn fine(v: f64) -> u16 {
    (v * FINE) as u16
}

fn share(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0) as u8
}

impl Recorder {
    /// Starts a record of a colony as it stands.
    pub fn new(c: &Colony, seed: u64, rhythm: Rhythm) -> Self {
        let mut r = Recorder {
            rhythm,
            eating: vec![None; c.world.agents.x.len()],
            seed,
            began: c.world.tick,
            open: (0..c.world.agents.x.len()).map(|_| None).collect(),
            lives: Lives::default(),
            moments: Moments::default(),
            beliefs: Beliefs::default(),
            days: Days::default(),
            events: Events::default(),
            truths: Truths::default(),
            brains: Brains::default(),
            thoughts: Thoughts::default(),
            known: [u8::MAX; 2 * LOOKS + 8],
            births: 0,
            deaths: [0; 10],
            actions: [0; N_ACTIONS],
            meals: [0.0; 9],
            lessons: 0,
        };
        for i in 0..r.open.len() {
            r.welcome(c, i);
        }
        r.sample(c);
        r
    }

    fn welcome(&mut self, c: &Colony, i: usize) {
        let (w, Some(f)) = (&c.world, &c.foragers[i]) else { return };
        let opinion = f.mind.opinions(w);
        let born = w.tick;
        self.open[i] = Some(Box::new(Life {
            uid: w.agents.uid[i], mother: w.agents.mother[i], father: w.agents.father[i], line: w.agents.line[i], generation: w.agents.generation[i],
            female: w.agents.female[i] as u8, born, died: -1, cause: 0, age_at_start: w.agents.age[i],
            x: fine(w.agents.x[i]), y: fine(w.agents.y[i]), last_x: fine(w.agents.x[i]), last_y: fine(w.agents.y[i]),
            children: 0, eaten: 0.0, genes: w.agents.genes[i].map(|g| g as f32), temper: temper_row(&f.mind.temper),
            instinct: opinion, opinion, lessons: 0, bites: [0.0; LOOKS], rewired: 0.0,
        }));
        let life = self.open[i].as_ref().unwrap();
        if born > self.began {
            self.births += 1;
            let event = Event { tick: born, kind: 0, a: life.uid, b: life.mother, x: life.x, y: life.y, detail: life.father, amount: 0.0 };
            self.events.push(event);
        }
    }

    /// The life of slot i as it stands.
    fn sum_up(&self, c: &Colony, i: usize) -> Option<Life> {
        let (mut life, f) = (self.open[i].as_deref()?.clone(), c.foragers[i].as_ref()?);
        life.opinion = f.mind.opinions(&c.world);
        life.lessons = f.mind.lessons;
        life.rewired = f.mind.change_since(&f.genome, c.customs.parts);
        Some(life)
    }

    fn close(&mut self, c: &Colony, i: usize, cause: u8) {
        let Some(mut life) = self.sum_up(c, i) else { return };
        self.open[i] = None;
        (life.died, life.cause) = (c.world.tick, cause);
        self.deaths[cause as usize] += 1;
        let event = Event { tick: life.died, kind: 1, a: life.uid, b: -1, x: life.last_x, y: life.last_y, detail: cause as i32, amount: 0.0 };
        self.events.push(event);
        self.lives.push(life);
    }

    /// Called after the world has moved on by one tick and before brains change hands: the dead are still here.
    pub fn after_step(&mut self, c: &Colony) {
        let w = &c.world;
        for &(slot, look, bite) in &w.meals {
            let nature = w.nature_of(look) as usize;
            self.meals[nature] += bite;
            let Some(life) = &mut self.open[slot as usize] else { continue };
            life.eaten += bite * NATURES[nature][0] as f32;
            if (look as usize) < LOOKS {
                life.bites[look as usize] += bite;
            }
            // Bites from one plant within a few ticks are one meal.
            let (tile, meal) = (w.tile(slot as usize), &mut self.eating[slot as usize]);
            match meal {
                Some(m) if m.uid == life.uid && m.tile == tile && w.tick - m.tick <= PAUSE => {
                    m.tick = w.tick;
                    self.events.amount[m.event] += bite;
                    self.events.b[m.event] = w.tick - self.events.tick[m.event];
                }
                _ => {
                    *meal = Some(Meal { uid: life.uid, tile, tick: w.tick, event: self.events.rows });
                    self.events.push(Event { tick: w.tick, kind: 2, a: life.uid, b: 0, x: life.last_x, y: life.last_y, detail: look as i32, amount: bite });
                }
            }
        }
        for i in 0..self.open.len() {
            if w.agents.died[i] != LIVING {
                self.close(c, i, w.agents.died[i]);
                continue;
            }
            let Some(life) = &mut self.open[i] else { continue };
            (life.last_x, life.last_y, life.children) = (fine(w.agents.x[i]), fine(w.agents.y[i]), w.agents.children[i]);
            self.actions[c.actions[i] as usize] += 1;
            self.lessons += (c.foragers[i].as_ref().unwrap().mind.teacher >= 0) as i32;
            let mut note = |kind: u8, b: i32, detail: i32| {
                self.events.push(Event { tick: w.tick, kind, a: life.uid, b, x: life.last_x, y: life.last_y, detail, amount: 0.0 })
            };
            if w.agents.harmed[i] >= 0 {
                note(3, w.agents.harmed[i], 0);
            }
            if w.agents.helped[i] >= 0 {
                note(4, w.agents.helped[i], 0);
            }
        }
    }

    /// Called once the newborn have their brains.
    pub fn after_births(&mut self, c: &Colony) {
        for i in 0..self.open.len() {
            if self.open[i].is_none() && c.world.agents.energy[i] > 0.0 {
                self.welcome(c, i);
            }
        }
        self.sample(c);
    }

    fn sample(&mut self, c: &Colony) {
        let (w, r) = (&c.world, self.rhythm);
        let began = self.began;
        let due = |every: i32| every > 0 && (w.tick - began) % every == 0;
        let truth = Truth {
            tick: w.tick,
            nature: w.facts.nature[..].try_into().unwrap(),
            rhythm: w.facts.rhythm[..].try_into().unwrap(),
            animal_look: w.facts.animal_look[..].try_into().unwrap(),
            animal_cry: w.facts.animal_cry[..].try_into().unwrap(),
        };
        let mut now = [0; 2 * LOOKS + 8];
        now[..LOOKS].copy_from_slice(&truth.nature);
        now[LOOKS..2 * LOOKS].copy_from_slice(&truth.rhythm);
        now[2 * LOOKS..][..4].copy_from_slice(&truth.animal_look);
        now[2 * LOOKS + 4..].copy_from_slice(&truth.animal_cry);
        if now != self.known {
            self.known = now;
            self.truths.push(truth);
        }
        if r.brains > 0 && (r.from..=r.until).contains(&w.tick) {
            self.follow(c);
        }
        let (moments, beliefs) = (due(r.moments), due(r.beliefs));
        if moments || beliefs {
            for i in 0..self.open.len() {
                let (Some(life), Some(f)) = (&self.open[i], &c.foragers[i]) else { continue };
                let m = &f.mind;
                if moments {
                    self.moments.push(Moment {
                        tick: w.tick, uid: life.uid, x: fine(w.agents.x[i]), y: fine(w.agents.y[i]),
                        energy: share(w.agents.energy[i] / w.agents.cap[i]), water: share(w.agents.water[i] / WATER_FULL), hurt: share(w.agents.hurt[i]),
                        action: w.agents.last_action[i], value: m.value, error: m.error, surprise: m.surprise, reward: m.reward,
                        teacher: if m.teacher >= 0 { w.agents.uid[m.teacher as usize] } else { -1 },
                    });
                }
                if beliefs {
                    self.beliefs.push(Belief { tick: w.tick, uid: life.uid, opinion: m.opinions(w) });
                }
            }
        }
        if due(r.days) {
            self.write_day(c);
        }
    }

    /// Writes down everything in the head of the one who is followed.
    fn follow(&mut self, c: &Colony) {
        let (w, r) = (&c.world, self.rhythm);
        let Some(i) = (0..self.open.len()).find(|&i| w.agents.uid[i] == r.follow && self.open[i].is_some()) else { return };
        let (f, life) = (c.foragers[i].as_ref().unwrap(), self.open[i].as_ref().unwrap());
        let uid = life.uid;
        if self.brains.rows == 0 {
            let born = Mind::grow(&f.genome, c.customs.parts);
            self.brains.push(Brain { tick: life.born, uid, weights: born.weights(), keep: born.temper.keep, again: [0.0; AGAIN], unaided: [0.0; AGAIN] });
        }
        let Thought { said, probs, places, me, hidden, judged, memory_in, memory } = f.mind.thought();
        self.thoughts.push(Tick { tick: w.tick, uid, said, probs, places, me, hidden, judged, memory_in, memory });
        if (w.tick - r.from) % r.brains == 0 {
            self.brains.push(Brain { tick: w.tick, uid, weights: f.mind.weights(), keep: f.mind.temper.keep, again: f.mind.rethink(true), unaided: f.mind.rethink(false) });
        }
    }

    fn write_day(&mut self, c: &Colony) {
        let w = &c.world;
        let mut day = Day {
            tick: w.tick, population: 0, births: std::mem::take(&mut self.births), deaths: std::mem::take(&mut self.deaths), generation: 0.0,
            plants: w.plants.biomass.iter().sum::<f64>() as f32, animals: [0; 4], light: w.light() as f32, season: w.season() as f32,
            storm: (w.weather[0] > 0) as u8, drought: (w.weather[1] > 0) as u8,
            moisture: (w.map.land.iter().map(|&t| w.tiles.moist[t as usize]).sum::<f64>() / w.map.land.len() as f64) as f32, fires: w.fires,
            actions: std::mem::take(&mut self.actions), meals: std::mem::take(&mut self.meals), genes: [0.0; N_GENES], temper: [0.0; TEMPERS],
            value: 0.0, error: 0.0, surprise: 0.0, reward: 0.0, lessons: std::mem::take(&mut self.lessons),
        };
        for a in 0..w.animals.kind.len() {
            day.animals[w.animals.kind[a] as usize] += (w.animals.food[a] > 0.0) as i32;
        }
        for i in 0..self.open.len() {
            let (Some(life), Some(f)) = (&self.open[i], &c.foragers[i]) else { continue };
            day.population += 1;
            day.generation += life.generation as f32;
            day.genes.iter_mut().zip(&life.genes).for_each(|(a, g)| *a += g);
            day.temper.iter_mut().zip(&life.temper).for_each(|(a, g)| *a += g);
            day.value += f.mind.value;
            day.error += f.mind.error.abs();
            day.surprise += f.mind.surprise;
            day.reward += f.mind.reward;
        }
        let n = day.population.max(1) as f32;
        for v in [&mut day.generation, &mut day.value, &mut day.error, &mut day.surprise, &mut day.reward] {
            *v /= n;
        }
        day.genes.iter_mut().chain(&mut day.temper).for_each(|v| *v /= n);
        self.days.push(day);
    }

    /// The whole record so far, with the island it happened on. Lives still going are written as they stand.
    pub fn file(&self, c: &Colony) -> Vec<u8> {
        let mut lives = self.lives.clone();
        (0..self.open.len()).filter_map(|i| self.sum_up(c, i)).for_each(|life| lives.push(life));
        let w: &World = &c.world;
        let land: Vec<(&'static str, Column)> =
            ["level", "kind", "body", "fertile", "warmth", "rain", "flowx", "flowy", "lasting"].iter().map(|&n| (n, w.column(n).unwrap())).collect();
        let tables = [
            ("land", w.set.w * w.set.h, land),
            ("lives", lives.rows, lives.columns()),
            ("moments", self.moments.rows, self.moments.columns()),
            ("beliefs", self.beliefs.rows, self.beliefs.columns()),
            ("days", self.days.rows, self.days.columns()),
            ("events", self.events.rows, self.events.columns()),
            ("truths", self.truths.rows, self.truths.columns()),
            ("brains", self.brains.rows, self.brains.columns()),
            ("thoughts", self.thoughts.rows, self.thoughts.columns()),
        ];
        let (mut body, mut text) = (Vec::<u8>::new(), String::new());
        for (name, rows, columns) in &tables {
            let mut parts = vec![];
            for (field, column) in columns {
                let (kind, at, n, size) = column.raw();
                parts.push(format!("\"{field}\":[\"{kind}\",{},{n}]", body.len()));
                // SAFETY: a column is a live slice of plain numbers.
                body.extend_from_slice(unsafe { std::slice::from_raw_parts(at, n * size) });
                body.resize(body.len().next_multiple_of(8), 0);
            }
            text += &format!(",\"{name}\":{{\"rows\":{rows},\"columns\":{{{}}}}}", parts.join(","));
        }
        let (s, r) = (&w.set, &self.rhythm);
        let names = |v: &[&str]| v.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(",");
        let mut head = format!(
            "{{\"seed\":{},\"began\":{},\"ended\":{},\"width\":{},\"height\":{},\"shape\":{},\"slots\":{},\"food\":{},\"animals\":{},\"parts\":{},\"brain\":{},\
             \"inherit\":{},\"rhythm\":{{\"moments\":{},\"beliefs\":{},\"days\":{},\"follow\":{},\"brains\":{}}},\"events\":[{}],\"temper\":[{}],\"tables\":{{{}}}}}",
            self.seed, self.began, w.tick, s.w, s.h, s.shape, s.slots, s.food, s.animals, s.parts, c.customs.parts, c.customs.inherit == Inherit::Parents,
            r.moments, r.beliefs, r.days, r.follow, r.brains, names(&EVENTS), names(&TEMPER_NAMES), &text[1..],
        );
        while (12 + head.len()) % 8 != 0 {
            head.push(' ');
        }
        let mut out = b"ISOSIM01".to_vec();
        out.extend_from_slice(&(head.len() as u32).to_le_bytes());
        out.extend_from_slice(head.as_bytes());
        out.extend_from_slice(&body);
        out
    }
}
