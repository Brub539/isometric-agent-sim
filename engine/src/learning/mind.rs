//! One brain per forager: grown from genes at birth, learning after every step until death.
//! Nobody learns from their own death. Only evolution does.
//!
//! What it sees is nine places described alike (underfoot and the eight directions), so the brain has one
//! set of weights for all nine: what it finds out about a plant underfoot holds for that plant anywhere.
//!
//! ```text
//! place p ---+                         +--> a step towards p        (8 of them)
//! self  -----+--> 32 hidden units (p) -+--> what to do right here   (16 of them, from the place underfoot)
//! memory ----+                         +--> memory
//! underfoot, best of the rest, self, memory --> 16 hidden units --> how good is life?
//! ```
//!
//! The parts, each with its own switch, so that each can be tested by its absence:
//!
//! - LEARNS     streaming actor-critic with eligibility traces and a bounded step (after Elsayed et al. 2024)
//! - WANTS      reward is relief of the body's needs, weighted by genes (after Keramati & Gutkin 2014)
//! - CHEMISTRY  pain, taste, surprise and youth decide, by genes, which units learn and when
//! - CURIOUS    predicts what will happen next; its mistakes are a signal and a reward
//! - WATCHES    copies what a trusted elder does in the same place
//! - COSTS      each hidden unit burns energy, and how many there are is a gene
//! - REMEMBERS  leaky memory units, trained through their own traces
//! - PLACES_    remembers where food, water and harm were
//! - PEOPLE     remembers who helped and who hurt
//! - TASTES     one meal is enough to like or loathe a plant, one wound to fear an animal, and so is seeing it
//!   happen to someone trusted (after Garcia & Koelling 1966, Galef & Wigmore 1983, Mineka et al. 1984)

use super::simd::{self, dot, times, Units};
use super::genome::{Genome, Temper, CHEM, HIDDEN, MEMORY, OUT, VALUE_HIDDEN};
use crate::agent::senses::{wedge, Senses};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

pub const LEARNS: u32 = 1;
pub const WANTS: u32 = 2;
pub const CHEMISTRY: u32 = 4;
pub const CURIOUS: u32 = 8;
pub const WATCHES: u32 = 16;
pub const COSTS: u32 = 32;
pub const REMEMBERS: u32 = 64;
pub const KNOWS_PLACES: u32 = 128;
pub const KNOWS_PEOPLE: u32 = 256;
pub const KNOWS_TASTES: u32 = 512;

pub const ROWS: usize = PLACE + SELF + MEMORY;
pub const VALUE_ROWS: usize = 2 * PLACE + SELF + MEMORY;
pub const FORECAST: usize = 8;
const SPOTS: usize = 16;
/// What is seen at a place, padded to a whole number of registers.
pub const PULL: usize = 48;
/// The drives: always on, hunger, thirst, cold, hurt, tiredness, loneliness, nausea.
pub const DRIVES: usize = 8;
const PEOPLE: usize = 8;
/// Tiles over which a remembered place fades from full to faint.
const FAR: f64 = 40.0;

/// A layer of weights with an eligibility trace for each. Rows are inputs.
#[derive(Clone)]
pub struct Layer<const C: usize> {
    pub w: Vec<[f32; C]>,
    z: Vec<[f32; C]>,
    /// Whether anything is left of a row's trace. Most inputs are silent most of the time.
    live: Vec<bool>,
}

impl<const C: usize> Layer<C> {
    fn new(w: Vec<[f32; C]>) -> Self {
        let n = w.len();
        Layer { w, z: vec![[0.0; C]; n], live: vec![false; n] }
    }

    /// Everything that happens to one row in a tick, in a single pass over memory: learn from the last
    /// step's trace, let the trace fade, add the new gradient. Returns the squared length of the new trace.
    #[inline(always)]
    fn sweep(&mut self, row: usize, step: &[f32; C], fade: f32, x: f32, grad: &[f32; C]) -> f32 {
        if x == 0.0 && !self.live[row] {
            return 0.0;
        }
        let total = simd::sweep(&mut self.w[row], &mut self.z[row], step, fade, x, grad);
        self.live[row] = total > 1e-12;
        if !self.live[row] {
            self.z[row] = [0.0; C];
        }
        total
    }

    /// The same for a row whose gradient is a sum over several places.
    #[inline(always)]
    fn sweep_sum(&mut self, row: usize, step: &[f32; C], fade: f32, grad: Option<&[f32; C]>) -> f32 {
        match grad {
            Some(g) => self.sweep(row, step, fade, 1.0, g),
            None => self.sweep(row, step, fade, 0.0, &[0.0; C]),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    /// 0 food, 1 water, 2 harm.
    pub kind: u8,
    pub value: f32,
}

/// What a forager carries in its head from one tick to the next.
#[derive(Clone)]
pub struct Mind {
    pub temper: Temper,
    pub units: usize,
    /// One for every hidden unit this brain has, zero for the rest.
    on: [f32; HIDDEN],
    pub actor: Layer<HIDDEN>,
    /// Hidden unit to what can be done right here: rest, then the fifteen things after the steps.
    pub act: Layer<OUT>,
    act_bias: Layer<OUT>,
    /// Straight from what is seen here, and from the drives, to what to do here, with no hidden units between.
    habit: Layer<OUT>,
    /// Hidden units to a step towards the place, one row for all directions.
    pub stride: Layer<HIDDEN>,
    /// A single weight and its trace.
    stride_bias: [f32; 2],
    /// Straight from what is seen there to a step towards it, once for every drive: how much water draws
    /// a forager depends on how thirsty it is (after Berridge's incentive salience).
    lure: Layer<PULL>,
    pub critic: Layer<VALUE_HIDDEN>,
    /// Its hidden units, and a constant, to how good life is.
    worth: Layer<VALUE_HIDDEN>,
    worth_bias: [f32; 2],
    recall: Layer<MEMORY>,
    /// How each memory unit's value depends on its weights: the exact derivative along time.
    trail: Vec<[f32; MEMORY]>,
    pub memory: [f32; MEMORY],
    gate_genes: [[f32; HIDDEN]; CHEM],
    forecast: [[[f32; FORECAST]; HIDDEN]; 2],
    forecast_bias: [[f32; FORECAST]; N_ACTIONS],
    expected: [f32; FORECAST],
    usual_error: f32,
    pub surprise: f32,

    sizes: [f32; 2],
    places: [Units<HIDDEN>; PLACES],
    input: Box<Senses>,
    memory_in: [f32; MEMORY],
    /// What the critic's hidden units made of the last look.
    judged: [f32; VALUE_HIDDEN],
    pub probs: [f32; N_ACTIONS],
    pub action: usize,
    pub value: f32,
    pub error: f32,
    pub reward: f32,
    pub needs: [f32; NEEDS],
    need: f32,
    energy: f32,
    water: f32,
    started: bool,
    returns: [f32; 4],
    pub gates: [f32; HIDDEN],

    pub spots: [Spot; SPOTS],
    pub people: [(i32, f32); PEOPLE],
    /// How good each look of plant was, from -1 to 1, and how much each look of animal is feared.
    pub liked: [f32; LOOKS],
    pub feared: [f32; 4],
    poison: f64,
    /// Whom it copied this tick, by slot, or -1, and how often it copied anyone.
    pub teacher: i32,
    pub lessons: u32,
}

/// One tick of a brain. `said` is the act, the value, the error, the surprise and the reward.
pub struct Thought {
    pub said: [f32; 5],
    pub probs: [f32; N_ACTIONS],
    pub places: [f32; PLACES * PLACE],
    pub me: [f32; SELF],
    pub hidden: [f32; PLACES * HIDDEN],
    pub judged: [f32; VALUE_HIDDEN],
    pub memory_in: [f32; MEMORY],
    pub memory: [f32; MEMORY],
}
pub const AGAIN: usize = N_ACTIONS + 1 + MEMORY;

pub const OPINIONS: usize = LOOKS + 4;
pub const NEEDS: usize = 7; // hunger, thirst, cold, hurt, tiredness, loneliness, nausea

/// Which place an action belongs to: a step to the one it leads to, everything else to the one underfoot.
#[inline(always)]
fn place_of(a: usize) -> usize {
    if (1..=8).contains(&a) { a } else { 0 }
}

/// The same as a sweep, for a single weight and its trace.
#[inline(always)]
fn sweep_one([w, z]: &mut [f32; 2], step: f32, fade: f32, grad: f32) -> f32 {
    *w += step * *z;
    *z = fade * *z + grad;
    *z * *z
}

#[inline(always)]
fn wide(place: &[f32; PLACE]) -> [f32; PULL] {
    let mut out = [0.0; PULL];
    out[..PLACE].copy_from_slice(place);
    out
}

/// How strong each drive is, from what the body tells.
#[inline(always)]
fn drives(me: &[f32; SELF]) -> [f32; DRIVES] {
    [1.0, 1.0 - me[S_ENERGY], 1.0 - me[S_WATER], me[S_COLD], me[S_HURT], me[S_TIRED], 1.0 - me[S_COMPANY], me[S_POISON]]
}

fn squash(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

impl Mind {
    pub fn grow(genome: &Genome, parts: u32) -> Self {
        let b = genome.express(parts);
        Mind {
            units: b.temper.units,
            on: std::array::from_fn(|k| (k < b.temper.units) as u8 as f32),
            temper: b.temper,
            actor: Layer::new(b.actor),
            act: Layer::new(b.act),
            act_bias: Layer::new(vec![b.act_bias]),
            habit: Layer::new(b.habit),
            stride: Layer::new(vec![b.stride]),
            stride_bias: [b.stride_bias, 0.0],
            lure: Layer::new(b.lure),
            critic: Layer::new(b.critic),
            worth: Layer::new(vec![b.worth]),
            worth_bias: [b.worth_bias, 0.0],
            recall: Layer::new(b.recall),
            trail: vec![[0.0; MEMORY]; HIDDEN],
            memory: [0.0; MEMORY],
            gate_genes: b.gates,
            forecast: [[[0.0; FORECAST]; HIDDEN]; 2],
            forecast_bias: [[0.0; FORECAST]; N_ACTIONS],
            expected: [0.0; FORECAST],
            usual_error: 0.2,
            surprise: 0.0,
            sizes: [0.0; 2],
            places: [Units::SILENT; PLACES],
            input: Box::default(),
            memory_in: [0.0; MEMORY],
            judged: [0.0; VALUE_HIDDEN],
            probs: [0.0; N_ACTIONS],
            action: 0,
            value: 0.0,
            error: 0.0,
            reward: 0.0,
            needs: [0.0; NEEDS],
            need: 0.0,
            energy: 1.0,
            water: 1.0,
            started: false,
            returns: [0.0, 0.0, 1.0, 1.0],
            gates: [1.0; HIDDEN],
            spots: [Spot::default(); SPOTS],
            people: [(-1, 0.0); PEOPLE],
            liked: [0.0; LOOKS],
            feared: [0.0; 4],
            poison: 0.0,
            teacher: -1,
            lessons: 0,
        }
    }

    /// The things only a memory can add to the senses: who is a friend, and where things were.
    pub fn remember(&mut self, w: &World, i: usize, s: &mut Senses, parts: u32) {
        if parts & KNOWS_PEOPLE != 0 {
            for (uid, change) in [(w.agents.helped[i], 0.5), (w.agents.harmed[i], -0.7)] {
                if uid >= 0 {
                    self.judge(uid, change);
                }
            }
            for q in 0..PLACES {
                if s.who[q] >= 0 {
                    let uid = w.agents.uid[s.who[q] as usize];
                    if let Some(p) = self.people.iter().find(|p| p.0 == uid) {
                        s.places[q][P_TRUST] = p.1;
                    }
                }
            }
        }
        if parts & KNOWS_TASTES != 0 {
            if w.agents.ate[i] >= 0 && (w.agents.ate[i] as usize) < LOOKS {
                let sick = (w.agents.poison[i] - self.poison).clamp(0.0, 0.1) as f32;
                self.taste(w.agents.ate[i] as usize, w.agents.sweet[i] as f32 - w.agents.bitter[i] as f32 - 20.0 * sick, 0.5);
            }
            self.poison = w.agents.poison[i];
            if w.agents.hurt[i] - w.agents.felt[i] > 0.05 {
                self.fear(&s.places);
            }
            self.recognise(&mut s.places);
        }
        if parts & KNOWS_PLACES == 0 {
            return;
        }
        let (px, py) = (w.agents.x[i], w.agents.y[i]);
        let fade = 1.0 - self.temper.forget;
        for spot in &mut self.spots {
            spot.value *= fade;
        }
        if w.agents.last_action[i] == EAT && w.agents.sweet[i] > 0.0 && w.agents.bitter[i] == 0.0 {
            self.note(px, py, 0, w.agents.sweet[i] as f32);
        }
        if w.agents.last_action[i] == DRINK_UP && s.places[0][P_WATER] > 0.0 {
            self.note(px, py, 1, 1.0);
        }
        if w.agents.hurt[i] - w.agents.felt[i] > 0.05 {
            self.note(px, py, 2, 1.0);
        }
        for spot in &mut self.spots {
            if spot.value < 0.02 {
                spot.value = 0.0;
                continue;
            }
            let (ex, ey) = (spot.x as f64 - px, spot.y as f64 - py);
            let d = (ex * ex + ey * ey).sqrt();
            let k = P_FOOD_WAS + spot.kind as usize;
            if d < 1.0 {
                s.places[0][k] = s.places[0][k].max(spot.value);
                // Back where the food was, and it is gone: believe one's eyes.
                let empty = s.places[0][P_PLANT..P_PLANT + LOOKS].iter().all(|&v| v == 0.0);
                if (spot.kind == 0 && empty) || (spot.kind == 1 && s.places[0][P_WATER] == 0.0) {
                    spot.value *= 0.9;
                }
            } else {
                let near = (1.0 - d / FAR).max(0.1) as f32;
                let v = &mut s.places[wedge(ex, ey)][k];
                *v = v.max(spot.value * near);
            }
        }
    }

    fn taste(&mut self, look: usize, outcome: f32, trust: f32) {
        self.liked[look] += trust * (outcome.clamp(-1.0, 1.0) - self.liked[look]);
    }

    /// Whichever animals are right here must have done it.
    fn fear(&mut self, places: &[[f32; PLACE]; PLACES]) {
        for place in places {
            for k in 0..4 {
                if place[P_ANIMAL + k] > 0.8 {
                    self.feared[k] += 0.5 * (1.0 - self.feared[k]);
                }
            }
        }
    }

    /// Adds to every place what is known of the plant and the animal that stand out most there.
    #[inline(always)]
    fn recognise(&self, places: &mut [[f32; PLACE]; PLACES]) {
        for place in places {
            let (mut liked, mut feared) = (0.0f32, 0.0f32);
            for k in 0..LOOKS {
                let v = place[P_PLANT + k] * self.liked[k];
                liked = if v.abs() > liked.abs() { v } else { liked };
            }
            for k in 0..4 {
                feared = feared.max(place[P_ANIMAL + k] * self.feared[k]);
            }
            (place[P_LIKED], place[P_FEARED]) = (liked, feared);
        }
    }

    fn judge(&mut self, uid: i32, change: f32) {
        let at = self.people.iter().position(|p| p.0 == uid).unwrap_or_else(|| {
            let weakest = (0..PEOPLE).min_by(|&a, &b| self.people[a].1.abs().total_cmp(&self.people[b].1.abs())).unwrap();
            self.people[weakest] = (uid, 0.0);
            weakest
        });
        self.people[at].1 = (self.people[at].1 + change).clamp(-1.0, 1.0);
    }

    fn note(&mut self, px: f64, py: f64, kind: u8, value: f32) {
        let (x, y) = (px as f32, py as f32);
        let known = self.spots.iter().position(|s| s.value > 0.0 && s.kind == kind && (s.x - x).abs() < 3.0 && (s.y - y).abs() < 3.0);
        let at = known.unwrap_or_else(|| (0..SPOTS).min_by(|&a, &b| self.spots[a].value.total_cmp(&self.spots[b].value)).unwrap());
        self.spots[at] = Spot { x, y, kind, value };
    }

    /// How far the body is from where it wants to be.
    fn weigh_needs(&mut self, w: &World, i: usize) -> f32 {
        let hunger = (1.0 - w.agents.energy[i] / w.agents.cap[i]).max(0.0) as f32;
        let thirst = (1.0 - w.agents.water[i] / WATER_FULL) as f32;
        let cold = ((BODY_TEMPERATURE - w.agents.core[i]) / (BODY_TEMPERATURE - COLD_CORE)) as f32;
        self.needs = [hunger * hunger, thirst * thirst, cold, w.agents.hurt[i] as f32, w.agents.tired[i] as f32, 1.0 - w.agents.company[i] as f32, w.agents.poison[i].min(1.0) as f32];
        self.needs.iter().zip(&self.temper.wants).map(|(n, w)| n * w).sum()
    }

    /// One tick: look, learn from what the last action led to, choose the next.
    pub fn live(&mut self, w: &World, i: usize, parts: u32, dice: &mut Rng) -> u8 {
        let mut s = Senses::default();
        w.sense(i, &mut s);
        self.remember(w, i, &mut s, parts);
        self.teacher = -1;
        if parts & WATCHES != 0 && self.started {
            self.watch(w, i, parts);
        }

        // What did the last action lead to?
        let need = self.weigh_needs(w, i);
        let (energy, water) = ((w.agents.energy[i] / w.agents.cap[i]) as f32, (w.agents.water[i] / WATER_FULL) as f32);
        let pain = s.me[S_PAIN];
        let mut reward = self.need - need + self.temper.sweet * w.agents.sweet[i] as f32 - self.temper.bitter * w.agents.bitter[i] as f32;
        if w.mated(i) {
            reward += self.temper.love;
        }
        if parts & CURIOUS != 0 && self.started {
            let truth = [
                w.agents.sweet[i] as f32, w.agents.bitter[i] as f32, 20.0 * (energy - self.energy), 5.0 * (water - self.water), pain, s.me[S_MOVED],
                s.me[S_HELPED] - s.me[S_STRUCK], s.me[S_COMPANY],
            ];
            self.compare(&truth);
            reward += self.temper.curiosity * (self.surprise - self.usual_error).clamp(0.0, 1.0);
        }
        (self.energy, self.water) = (energy, water);

        // Think with the weights as they are.
        let memory = self.memory;
        let (value_x, judge, value) = self.judge_life(&s, &memory);
        let (places, probs) = self.choose(&s, &memory, &w.possible(i, &s));
        let mut u = dice.unit() as f32;
        let mut action = 0;
        for a in 0..N_ACTIONS {
            if probs[a] > 0.0 {
                action = a;
                u -= probs[a];
                if u < 0.0 {
                    break;
                }
            }
        }
        if parts & LEARNS != 0 {
            let mut step = ([0.0; HIDDEN], [0.0; VALUE_HIDDEN]);
            if self.started {
                let reward = self.scaled(reward - self.temper.explore * self.probs[self.action].max(1e-6).ln());
                self.reward = reward;
                self.error = reward + self.temper.gamma * value - self.value;
                step = self.steps(self.error, &s, parts);
            }
            self.learn(&step, &places, &probs, action, &s, &value_x, &judge, parts);
        }

        // Memory takes in what was just seen.
        if parts & REMEMBERS != 0 {
            let raw;
            (self.memory, raw) = self.keep(&places[0].act, &memory);
            if parts & LEARNS != 0 {
                for m in 0..MEMORY {
                    let keep = self.temper.keep[m];
                    let slope = (1.0 - keep) / ((1.0 + raw[m].abs()) * (1.0 + raw[m].abs()));
                    for k in 0..HIDDEN {
                        self.trail[k][m] = keep * self.trail[k][m] + slope * places[0].act[k];
                    }
                }
            }
        }

        if parts & CURIOUS != 0 {
            let side = (place_of(action) > 0) as usize;
            self.expected = self.forecast_bias[action];
            for k in 0..HIDDEN {
                let x = places[place_of(action)].act[k];
                for f in 0..FORECAST {
                    self.expected[f] += x * self.forecast[side][k][f];
                }
            }
        }

        self.places = places;
        self.memory_in = memory;
        self.judged = judge.act;
        *self.input = s;
        self.probs = probs;
        self.action = action;
        self.value = value;
        self.need = need;
        self.started = true;
        action as u8
    }

    /// What the critic is told, what that wakes in it, and how good it thinks life is.
    #[inline(always)]
    fn judge_life(&self, s: &Senses, memory: &[f32; MEMORY]) -> ([f32; VALUE_ROWS], Units<VALUE_HIDDEN>, f32) {
        let mut value_x = [0.0f32; VALUE_ROWS];
        let (here, rest) = value_x.split_at_mut(PLACE);
        here.copy_from_slice(&s.places[0]);
        for place in &s.places[1..] {
            for k in 0..PLACE {
                rest[k] = if place[k] > rest[k] { place[k] } else { rest[k] };
            }
        }
        rest[PLACE..PLACE + SELF].copy_from_slice(&s.me);
        rest[PLACE + SELF..].copy_from_slice(memory);
        let mut raw = [0.0f32; VALUE_HIDDEN];
        times(&value_x, &self.critic.w, &mut raw);
        let judge = Units::fire(&raw, &[1.0; VALUE_HIDDEN], VALUE_HIDDEN as f32);
        let value = self.worth_bias[0] + dot(&judge.act, &self.worth.w[0]);
        (value_x, judge, value)
    }

    /// How likely each action is, for a brain that senses and remembers this.
    #[inline(always)]
    fn choose(&self, s: &Senses, memory: &[f32; MEMORY], possible: &[bool; N_ACTIONS]) -> ([Units<HIDDEN>; PLACES], [f32; N_ACTIONS]) {
        let mut common = [0.0f32; HIDDEN];
        times(&s.me, &self.actor.w[PLACE..], &mut common);
        times(memory, &self.actor.w[PLACE + SELF..], &mut common);
        let mut places = [Units::SILENT; PLACES];
        for q in 0..PLACES {
            let mut raw = common;
            times(&s.places[q], &self.actor.w, &mut raw);
            places[q] = Units::fire(&raw, &self.on, self.units as f32);
        }
        let mut here = self.act_bias.w[0];
        times(&places[0].act, &self.act.w, &mut here);
        let drives = drives(&s.me);
        times(&s.places[0], &self.habit.w, &mut here);
        times(&drives, &self.habit.w[PLACE..], &mut here);
        let mut lure = [0.0f32; PULL];
        times(&drives, &self.lure.w, &mut lure);
        let mut z = [f32::NEG_INFINITY; N_ACTIONS];
        z[0] = here[0];
        for a in (1..=8).filter(|&a| possible[a]) {
            z[a] = self.stride_bias[0] + dot(&places[a].act, &self.stride.w[0]) + dot(&wide(&s.places[a]), &lure);
        }
        for a in 9..N_ACTIONS {
            if possible[a] {
                z[a] = here[a - 8];
            }
        }
        let top = z.iter().cloned().fold(f32::MIN, f32::max);
        let mut probs = [0.0f32; N_ACTIONS];
        let mut total = 0.0;
        for a in 0..N_ACTIONS {
            probs[a] = (z[a] - top).exp();
            total += probs[a];
        }
        probs.iter_mut().for_each(|p| *p /= total);
        (places, probs)
    }

    /// What this brain makes of each kind of plant and animal, asked the same way of everyone: an adult at
    /// noon on open ground, half fed, with nothing else in sight and nothing on its mind. For the eight
    /// looks of plant, the chance that it eats one at its feet. For the four looks of animal, the chance
    /// that it steps away from one four tiles off, minus the chance that it steps towards it.
    pub fn opinions(&self, w: &World) -> [f32; OPINIONS] {
        let mut s = Senses::default();
        for place in &mut s.places {
            place[P_OPEN] = 1.0;
        }
        s.places[0][P_UNDERFOOT] = 1.0;
        for (k, v) in [(S_ENERGY, 0.5), (S_WATER, 0.8), (S_COMPANY, 1.0), (S_AGE, 0.3), (S_LIGHT, 1.0), (S_AIR, 0.2), (S_DID + 1, 1.0), (SELF - 1, 1.0)] {
            s.me[k] = v;
        }
        let mut possible: [bool; N_ACTIONS] = std::array::from_fn(|a| a <= 8 || (a >= CALL as usize && w.can(a as u8)));
        std::array::from_fn(|k| {
            possible[EAT as usize] = k < LOOKS;
            let (place, what, v) = if k < LOOKS { (0, P_PLANT + k, 1.0) } else { (1, P_ANIMAL + k - LOOKS, 0.6) };
            s.places[place][what] = v;
            self.recognise(&mut s.places);
            let p = self.choose(&s, &[0.0; MEMORY], &possible).1;
            s.places[place][what] = 0.0;
            if k < LOOKS { p[EAT as usize] } else { p[4] + p[5] + p[6] - p[1] - p[2] - p[8] }
        })
    }

    /// Learning rate of every hidden unit after an error, from the bounded step and the brain's chemistry.
    #[inline(always)]
    fn steps(&mut self, error: f32, s: &Senses, parts: u32) -> ([f32; HIDDEN], [f32; VALUE_HIDDEN]) {
        if parts & CHEMISTRY != 0 {
            let young = 1.0 - (s.me[S_AGE] * MAX_AGE as f32 / ADULT as f32).min(1.0);
            let signal = [1.0, s.me[S_PAIN], s.me[S_BITTER], s.me[S_SWEET], error.clamp(-1.0, 1.0), self.surprise.min(2.0), s.me[S_HURT], young];
            let mut x = [0.0f32; HIDDEN];
            for c in 0..CHEM {
                for k in 0..HIDDEN {
                    x[k] += signal[c] * self.gate_genes[c][k];
                }
            }
            for k in 0..HIDDEN {
                self.gates[k] = 1.0 + squash(x[k]);
            }
        }
        // Dividing by the squared length of the trace makes a step change the answer to what was just seen
        // by about `rate` times the error, whatever the inputs were; so no step can overshoot.
        let step = error.clamp(-3.0, 3.0) * self.temper.rate;
        let (a, c) = (step / (1.0 + self.sizes[0]), (step * self.temper.critic).clamp(-1.0, 1.0) / (1.0 + self.sizes[1]));
        let mut actor = self.gates;
        actor.iter_mut().for_each(|g| *g *= a);
        (actor, [c; VALUE_HIDDEN])
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn learn(
        &mut self, (actor, critic): &([f32; HIDDEN], [f32; VALUE_HIDDEN]), places: &[Units<HIDDEN>; PLACES], probs: &[f32; N_ACTIONS],
        action: usize, s: &Senses, value_x: &[f32; VALUE_ROWS], judge: &Units<VALUE_HIDDEN>, parts: u32,
    ) {
        // Gradient of the log-probability of the chosen action, from the outputs back to the inputs.
        let mut d = [0.0f32; N_ACTIONS];
        for a in 0..N_ACTIONS {
            d[a] = (a == action) as u8 as f32 - probs[a];
        }
        GRADIENT.with_borrow_mut(|g| self.learn_from(g, actor, critic, places, &d, s, value_x, judge, parts));
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn learn_from(
        &mut self, g: &mut Gradient, actor: &[f32; HIDDEN], critic: &[f32; VALUE_HIDDEN], places: &[Units<HIDDEN>; PLACES],
        d: &[f32; N_ACTIONS], s: &Senses, value_x: &[f32; VALUE_ROWS], judge: &Units<VALUE_HIDDEN>, parts: u32,
    ) {
        let fade = self.temper.gamma * self.temper.lambda;
        self.trace_back(places, d, s, g);
        let mean_step = self.temper.fast * actor.iter().sum::<f32>() / HIDDEN as f32;
        let drives = drives(&s.me);
        let mut size = 0.0;
        for k in 0..PLACE {
            size += self.actor.sweep_sum(k, actor, fade, g.touched[k].then_some(&g.rows[k]));
        }
        for k in 0..SELF {
            size += self.actor.sweep(PLACE + k, actor, fade, s.me[k], &g.common);
        }
        for m in 0..MEMORY {
            size += self.actor.sweep(PLACE + SELF + m, actor, fade, self.memory[m], &g.common);
        }
        for k in 0..self.units {
            size += self.act.sweep(k, &[actor[k]; OUT], fade, places[0].act[k], &g.here);
        }
        for (k, &x) in s.places[0].iter().enumerate() {
            size += self.habit.sweep(k, &[mean_step; OUT], fade, x, &g.here);
        }
        for (n, &x) in drives.iter().enumerate() {
            size += self.habit.sweep(PLACE + n, &[mean_step; OUT], fade, x, &g.here);
            size += self.lure.sweep(n, &[mean_step; PULL], fade, x, &g.lure);
        }
        size += self.act_bias.sweep(0, &[mean_step; OUT], fade, 1.0, &g.here);
        size += self.stride.sweep(0, actor, fade, 1.0, &g.stride);
        size += sweep_one(&mut self.stride_bias, mean_step, fade, g.stride_bias);
        if parts & REMEMBERS != 0 {
            let step = [mean_step; MEMORY];
            for k in 0..self.units {
                let mut grad = self.trail[k];
                for m in 0..MEMORY {
                    grad[m] *= g.memory[m];
                }
                size += self.recall.sweep(k, &step, fade, 1.0, &grad);
            }
        }
        self.sizes[0] = size;

        let back = judge.back(&self.worth.w[0], &[1.0; VALUE_HIDDEN], VALUE_HIDDEN as f32);
        let mut size = 0.0;
        for (k, &x) in value_x.iter().enumerate() {
            size += self.critic.sweep(k, critic, fade, x, &back);
        }
        size += self.worth.sweep(0, critic, fade, 1.0, &judge.act);
        size += sweep_one(&mut self.worth_bias, critic[0], fade, 1.0);
        self.sizes[1] = size;
    }

    /// The gradient of `sum(d * logits)` with respect to every weight of the actor.
    #[inline(always)]
    fn trace_back(&self, places: &[Units<HIDDEN>; PLACES], d: &[f32; N_ACTIONS], s: &Senses, g: &mut Gradient) {
        g.clear();
        g.here[0] = d[0];
        g.here[1..].copy_from_slice(&d[9..]);
        let mut backs = [[0.0f32; HIDDEN]; PLACES];
        for (q, unit) in places.iter().enumerate() {
            let mut back = [0.0f32; HIDDEN];
            if q == 0 {
                for k in 0..HIDDEN {
                    back[k] = dot(&self.act.w[k], &g.here);
                }
            } else {
                g.stride_bias += d[q];
                for k in 0..HIDDEN {
                    back[k] = d[q] * self.stride.w[0][k];
                    g.stride[k] += d[q] * unit.act[k];
                }
                for k in 0..PLACE {
                    g.lure[k] += d[q] * s.places[q][k];
                }
            }
            let back = unit.back(&back, &self.on, self.units as f32);
            for k in 0..HIDDEN {
                g.common[k] += back[k];
            }
            backs[q] = back;
        }
        for f in 0..PLACE {
            let x: [f32; PLACES] = std::array::from_fn(|q| s.places[q][f]);
            g.touched[f] = x.iter().any(|&v| v != 0.0);
            if g.touched[f] {
                g.rows[f] = [0.0; HIDDEN];
                times(&x, &backs, &mut g.rows[f]);
            }
        }
        for m in 0..MEMORY {
            g.memory[m] = dot(&self.actor.w[PLACE + SELF + m], &g.common);
        }
    }

    /// A child, or anyone near a trusted elder, nudges itself towards doing what the elder just did.
    fn watch(&mut self, w: &World, i: usize, parts: u32) {
        let eager = self.temper.imitate * if w.agents.age[i] < ADULT { 1.0 } else { 0.3 };
        let j = match w.mother_near(i) {
            Some(m) if w.apart2(i, m) < REACH * REACH => m,
            _ => {
                let j = self.input.who[0];
                let elder = j >= 0 && w.agents.energy[j as usize] > 0.0 && w.agents.age[j as usize] > w.agents.age[i] + ADULT / 2;
                if !elder || self.people.iter().any(|p| p.0 == w.agents.uid[j as usize] && p.1 < 0.0) {
                    return;
                }
                j as usize
            }
        };
        let shown = w.agents.last_action[j] as usize;
        if self.probs[shown] == 0.0 || eager < 1e-4 {
            return;
        }
        (self.teacher, self.lessons) = (j as i32, self.lessons + 1);
        if parts & KNOWS_TASTES != 0 {
            if w.agents.ate[j] >= 0 && (w.agents.ate[j] as usize) < LOOKS {
                self.taste(w.agents.ate[j] as usize, w.agents.sweet[j] as f32 - w.agents.bitter[j] as f32, 0.2);
            }
            if w.agents.hurt[j] - w.agents.felt[j] > 0.05 {
                let seen = self.input.places;
                self.fear(&seen);
            }
        }
        let mut d = [0.0f32; N_ACTIONS];
        for a in 0..N_ACTIONS {
            d[a] = eager * ((a == shown) as u8 as f32 - self.probs[a]);
        }
        let mut g = Gradient::default();
        self.trace_back(&self.places, &d, &self.input, &mut g);
        for k in 0..HIDDEN {
            for o in 0..OUT {
                self.act.w[k][o] += self.places[0].act[k] * g.here[o] / HIDDEN as f32;
            }
            self.stride.w[0][k] += g.stride[k] / HIDDEN as f32;
        }
        for o in 0..OUT {
            self.act_bias.w[0][o] += 0.2 * g.here[o];
        }
        self.stride_bias[0] += 0.2 * g.stride_bias;
        let seen = 1.0 / (2.0 + self.input.places[0].iter().map(|x| x * x).sum::<f32>());
        for (f, &x) in self.input.places[0].iter().enumerate().filter(|(_, &x)| x != 0.0) {
            for o in 0..OUT {
                self.habit.w[f][o] += seen * x * g.here[o];
            }
        }
        for k in 0..PLACE {
            self.lure.w[0][k] += seen * g.lure[k]; // whatever draws the elder, draws it always
        }
        let size = 1.0 / (4.0 + self.input.me.iter().map(|x| x * x).sum::<f32>());
        for f in (0..PLACE).filter(|&f| g.touched[f]) {
            for k in 0..HIDDEN {
                self.actor.w[f][k] += size * g.rows[f][k];
            }
        }
        for (f, &x) in self.input.me.iter().enumerate().filter(|(_, &x)| x != 0.0) {
            for k in 0..HIDDEN {
                self.actor.w[PLACE + f][k] += size * x * g.common[k];
            }
        }
    }

    /// Prediction meets fact. The mistake trains the forecast and is felt as surprise.
    #[inline(always)]
    fn compare(&mut self, truth: &[f32; FORECAST]) {
        let mut miss = [0.0f32; FORECAST];
        for f in 0..FORECAST {
            miss[f] = (truth[f] - self.expected[f]).clamp(-2.0, 2.0);
        }
        self.surprise = miss.iter().map(|m| m * m).sum::<f32>().sqrt();
        self.usual_error += 0.01 * (self.surprise - self.usual_error);
        let place = place_of(self.action);
        let unit = &self.places[place];
        let rate = 0.1 / (1.0 + dot(&unit.act, &unit.act));
        let table = &mut self.forecast[(place > 0) as usize];
        for k in 0..HIDDEN {
            for f in 0..FORECAST {
                table[k][f] += rate * unit.act[k] * miss[f];
            }
        }
        for f in 0..FORECAST {
            self.forecast_bias[self.action][f] += 0.05 * miss[f];
        }
    }

    /// Rewards in units of how much returns usually vary, so that no gene has to know their size.
    fn scaled(&mut self, r: f32) -> f32 {
        let [ret, mean, var, n] = &mut self.returns;
        *ret = self.temper.gamma * *ret + r;
        *n += 1.0;
        let d = *ret - *mean;
        *mean += d / *n;
        *var += d * (*ret - *mean);
        r / (*var / *n + 1e-6).sqrt()
    }

    /// Size of the whole brain in numbers it can change.
    pub const WEIGHTS: usize =
        ROWS * HIDDEN + (HIDDEN + 1 + PLACE + DRIVES) * OUT + HIDDEN + 1 + DRIVES * PULL + VALUE_ROWS * VALUE_HIDDEN + VALUE_HIDDEN + 1 + HIDDEN * MEMORY;

    /// What goes on in this head right now, in the order of `INSIDE` in web/engine.js.
    #[cfg(target_arch = "wasm32")]
    pub fn describe(&self, out: &mut Vec<f32>) {
        let s = &self.input;
        out.extend([self.value, self.error, self.surprise, self.usual_error, self.reward, self.action as f32, self.units as f32]);
        out.extend(self.probs);
        out.extend(s.places.as_flattened());
        out.extend(s.me);
        self.places.iter().for_each(|u| out.extend(u.act));
        out.extend(self.memory);
        out.extend(self.gates);
        out.extend(self.needs);
        out.extend(self.expected);
        out.extend(self.spots.iter().flat_map(|p| [p.x, p.y, p.kind as f32, p.value]));
        out.extend(self.people.iter().flat_map(|p| [p.0 as f32, p.1]));
        out.extend(self.liked);
        out.extend(self.feared);
    }

    /// Everything that went through this head in the last tick, layer by layer.
    pub fn thought(&self) -> Thought {
        let s = &self.input;
        Thought {
            said: [self.action as f32, self.value, self.error, self.surprise, self.reward], probs: self.probs, places: s.places.as_flattened().try_into().unwrap(),
            me: s.me, hidden: self.places.map(|u| u.act).as_flattened().try_into().unwrap(), judged: self.judged, memory_in: self.memory_in, memory: self.memory,
        }
    }

    /// The last look answered once more with the connections as they are now: how likely each act is, how good life
    /// seems, and what memory would hold next. Whoever draws this brain can check the drawing against it.
    pub fn rethink(&self, remembers: bool) -> [f32; AGAIN] {
        let memory = if remembers { self.memory_in } else { [0.0; MEMORY] };
        let (places, probs) = self.choose(&self.input, &memory, &self.probs.map(|p| p > 0.0));
        let mut out = [0.0; AGAIN];
        out[..N_ACTIONS].copy_from_slice(&probs);
        out[N_ACTIONS] = self.judge_life(&self.input, &memory).2;
        out[N_ACTIONS + 1..].copy_from_slice(&self.keep(&places[0].act, &memory).0);
        out
    }

    /// Every connection, in one row, for looking inside.
    pub fn weights(&self) -> [f32; Self::WEIGHTS] {
        let mut out = [0.0; Self::WEIGHTS];
        let mut rest = &mut out[..];
        for part in [
            self.actor.w.as_flattened(), self.act.w.as_flattened(), self.act_bias.w.as_flattened(), self.stride.w.as_flattened(),
            &self.stride_bias[..1], self.habit.w.as_flattened(), self.lure.w.as_flattened(), self.critic.w.as_flattened(), self.worth.w.as_flattened(), &self.worth_bias[..1],
            self.recall.w.as_flattened(),
        ] {
            let (here, after) = rest.split_at_mut(part.len());
            here.copy_from_slice(part);
            rest = after;
        }
        out
    }

    /// The same row for a brain that has yet to be born.
    #[cfg(feature = "gradients")]
    pub fn born_with(b: &super::genome::Blueprint) -> Vec<f32> {
        [
            b.actor.as_flattened(), b.act.as_flattened(), &b.act_bias, &b.stride, &[b.stride_bias], b.habit.as_flattened(), b.lure.as_flattened(),
            b.critic.as_flattened(), &b.worth, &[b.worth_bias], b.recall.as_flattened(),
        ]
        .concat()
    }

    /// How likely each act is, how good life seems, and what the working memory will hold next.
    #[cfg(feature = "gradients")]
    pub fn answer(&self, s: &Senses, memory: &[f32; MEMORY], possible: &[bool; N_ACTIONS]) -> ([f32; N_ACTIONS], f32, [f32; MEMORY]) {
        let (places, probs) = self.choose(s, memory, possible);
        (probs, self.judge_life(s, memory).2, self.keep(&places[0].act, memory).0)
    }

    /// Adds to `grad`, laid out like `weights`, the slope of a loss that wants `d` of the acts and `dv` of the value.
    #[cfg(feature = "gradients")]
    pub fn slopes(
        &self, s: &Senses, memory: &[f32; MEMORY], possible: &[bool; N_ACTIONS], grad: &mut [f32], wants: impl Fn(&[f32; N_ACTIONS], f32) -> ([f32; N_ACTIONS], f32),
    ) {
        let (places, probs) = self.choose(s, memory, possible);
        let (value_x, judge, value) = self.judge_life(s, memory);
        let (d, dv) = wants(&probs, value);
        let drives = drives(&s.me);
        let mut rest = grad;
        fn add<const C: usize>(rest: &mut &mut [f32], x: f32, row: &[f32; C]) {
            let (here, after) = std::mem::take(rest).split_at_mut(C);
            if x != 0.0 {
                here.iter_mut().zip(row).for_each(|(g, r)| *g += x * r);
            }
            *rest = after;
        }
        GRADIENT.with_borrow_mut(|g| {
            self.trace_back(&places, &d, s, g);
            (0..PLACE).for_each(|f| add(&mut rest, g.touched[f] as u8 as f32, &g.rows[f]));
            s.me.iter().chain(memory).for_each(|&x| add(&mut rest, x, &g.common));
            places[0].act.iter().for_each(|&x| add(&mut rest, x, &g.here));
            add(&mut rest, 1.0, &g.here);
            add(&mut rest, 1.0, &g.stride);
            add(&mut rest, 1.0, &[g.stride_bias]);
            s.places[0].iter().chain(&drives).for_each(|&x| add(&mut rest, x, &g.here));
            drives.iter().for_each(|&x| add(&mut rest, x, &g.lure));
        });
        let back = judge.back(&self.worth.w[0], &[1.0; VALUE_HIDDEN], VALUE_HIDDEN as f32);
        value_x.iter().for_each(|&x| add(&mut rest, x * dv, &back));
        add(&mut rest, dv, &judge.act);
        add(&mut rest, dv, &[1.0]);
    }

    /// Working memory takes in what was just seen here. Also returns what each unit of it was told.
    #[inline(always)]
    fn keep(&self, act: &[f32; HIDDEN], memory: &[f32; MEMORY]) -> ([f32; MEMORY], [f32; MEMORY]) {
        let mut raw = [0.0f32; MEMORY];
        times(act, &self.recall.w, &mut raw);
        let keep = &self.temper.keep;
        (std::array::from_fn(|m| keep[m] * memory[m] + (1.0 - keep[m]) * squash(raw[m])), raw)
    }

    /// How far all connections have moved since birth, relative to their size at birth.
    pub fn change_since(&self, genome: &Genome, parts: u32) -> f32 {
        let (now, then) = (self.weights(), Mind::grow(genome, parts).weights());
        let moved: f32 = now.iter().zip(&then).map(|(a, b)| (a - b) * (a - b)).sum();
        let size: f32 = then.iter().map(|b| b * b).sum();
        (moved / size.max(1e-9)).sqrt()
    }
}

thread_local! {
    static GRADIENT: std::cell::RefCell<Gradient> = std::cell::RefCell::default();
}

struct Gradient {
    rows: [[f32; HIDDEN]; PLACE],
    touched: [bool; PLACE],
    common: [f32; HIDDEN],
    here: [f32; OUT],
    stride: [f32; HIDDEN],
    stride_bias: f32,
    lure: [f32; PULL],
    memory: [f32; MEMORY],
}

impl Default for Gradient {
    fn default() -> Self {
        Gradient {
            rows: [[0.0; HIDDEN]; PLACE],
            touched: [false; PLACE],
            common: [0.0; HIDDEN],
            here: [0.0; OUT],
            stride: [0.0; HIDDEN],
            stride_bias: 0.0,
            lure: [0.0; PULL],
            memory: [0.0; MEMORY],
        }
    }
}

impl Gradient {
    #[inline(always)]
    fn clear(&mut self) {
        self.common = [0.0; HIDDEN];
        self.stride = [0.0; HIDDEN];
        self.stride_bias = 0.0;
        self.lure = [0.0; PULL];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(dice: &mut Rng) -> Senses {
        let mut s = Senses::default();
        s.places.as_flattened_mut().iter_mut().chain(&mut s.me).for_each(|v| *v = if dice.unit() < 0.3 { dice.unit() as f32 } else { 0.0 });
        s
    }

    /// A brain with nothing left at zero, a scene, and memories.
    fn begin(seed: u64) -> (Mind, Senses) {
        let mut dice = Rng::from_seed(seed);
        let mut m = Mind::grow(&Genome::founder(&mut dice), u32::MAX);
        m.worth.w[0].iter_mut().chain(&mut m.memory).for_each(|v| *v = dice.normal() as f32);
        (m, scene(&mut dice))
    }

    /// The gradient that learning uses must be the slope that one finds by nudging each connection.
    #[test]
    fn gradients_are_slopes() {
        for (seed, action) in [(1, EAT as usize), (2, 3), (3, 0), (4, 8)] {
            let (mut m, s) = begin(seed);
            let memory = m.memory;
            let (places, probs) = m.choose(&s, &memory, &[true; N_ACTIONS]);
            let (x, judge, _) = m.judge_life(&s, &memory);
            let still = ([0.0; HIDDEN], [0.0; VALUE_HIDDEN]);
            m.learn(&still, &places, &probs, action, &s, &x, &judge, LEARNS);
            let odds = |m: &Mind| m.choose(&s, &memory, &[true; N_ACTIONS]).1[action].ln();
            let worth = |m: &Mind| m.judge_life(&s, &memory).2;
            let mut checked = 0;
            macro_rules! check {
                ($what:ident, $layer:ident) => {
                    for row in 0..m.$layer.w.len() {
                        for col in (row % 5..m.$layer.w[row].len()).step_by(5) {
                            let (old, found) = (m.$layer.w[row][col], m.$layer.z[row][col]);
                            // A nudge can carry a unit across its kink; the slope from the best of three sizes counts.
                            let slopes = [0.002, 0.0004, 0.00005].map(|h: f32| {
                                m.$layer.w[row][col] = old + h;
                                let up = $what(&m);
                                m.$layer.w[row][col] = old - h;
                                let down = $what(&m);
                                m.$layer.w[row][col] = old;
                                (up - down) / (2.0 * h)
                            });
                            let slope = slopes.into_iter().min_by(|a, b| (a - found).abs().total_cmp(&(b - found).abs())).unwrap();
                            assert!((slope - found).abs() < 0.02 + 0.05 * slope.abs(), "{} {row} {col}: {found}, not {slope}", stringify!($layer));
                            checked += (slope.abs() > 0.02) as u32;
                        }
                    }
                };
            }
            check!(odds, actor);
            check!(odds, act);
            check!(odds, act_bias);
            check!(odds, habit);
            check!(odds, stride);
            check!(odds, lure);
            check!(worth, critic);
            check!(worth, worth);
            assert!(checked > 20, "only {checked} slopes worth checking");
        }
    }
}
