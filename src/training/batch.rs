//! One batch: some islands where everyone has the same brain, from the day the first families land
//! until everyone is dead or the time is up. Nobody is added and no brain changes on the way.

use rayon::prelude::*;

use super::critic;
use super::ppo::STRETCH;
use super::truth::{self, Truth, TRUTH};
use crate::brain::genome::Genome;
use crate::brain::packed::Packed;
use crate::brain::Choice;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// Tiles across the islands of a batch, repeating, and tiles of map for each person who lands.
pub const SIZES: [usize; 4] = [64, 32, 48, 40];
pub const ROOM_FOR_ONE: usize = 90;
/// One island in so many has the seasons that all will have in the end.
const GOALS: usize = 4;
/// Ticks after which a people that still lives is left alone: two years.
pub const LASTS: i32 = 2 * YEAR;
/// Ticks of the new year that are still lived where only a winter is.
const SPRING: i32 = DAY / 4;

/// What a decision was made from. Kept for some of them only, because it is large.
#[derive(Clone)]
pub struct Scene {
    pub told: Packed,
    pub choice: Choice,
    /// The same as the critic saw it.
    pub view: Vec<(u16, f32)>,
}

/// One decision, and what came of it until the next.
#[derive(Clone, Default)]
pub struct Moment {
    pub scene: Option<Box<Scene>>,
    /// What the critic expected, and what it brought, as each view counts it.
    pub value: [f32; critic::VIEWS],
    pub rewards: [f32; critic::VIEWS],
    /// Ticks until the next decision.
    pub ticks: i32,
    /// The life ended with it.
    pub last: bool,
    pub advantage: f32,
    pub aim: [f32; critic::VIEWS],
}

/// One island of a batch, and everything that was decided on it, a row for each row of people.
pub(super) struct Island {
    pub people: Population,
    pub rows: Vec<Vec<Moment>>,
    /// Whether the stretch that each row is in is kept.
    keeps: Vec<bool>,
    dice: Rng,
    pub landed: f64,
    pub deaths: f64,
    pub lived: f64,
    pub over: bool,
    /// The tick at which this batch ends here.
    pub until: i32,
}

/// How far ahead one looks, and how praise and blame are handed back to earlier decisions.
#[derive(Clone, Copy, Debug)]
pub struct Horizon {
    /// What a tick later counts next to now.
    pub gamma: f32,
    /// What one decision earlier gets of what a later one brought beyond what the critic expected.
    pub lambda: f32,
    /// The same for what the critic itself learns to expect: the nearer to 1, the more it goes by
    /// what really came and the less by its own guesses.
    pub aim: f32,
}

/// A near and a far view. Each has its own critic, and both judge every decision.
#[derive(Clone, Copy, Debug)]
pub struct Credit {
    pub views: [Horizon; critic::VIEWS],
    /// Weight of the far view; the near one has the rest. At 0 there is only the near one.
    pub far: f32,
}

/// How a batch is lived.
/// How far people are when an island of a batch begins. Exams and the page only know landings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Landing,
    /// Homes and stores by lot, some time between high summer and the first weeks of winter.
    Settled,
    /// The same in late summer, and lived only until the next spring.
    Autumn,
}

impl Stage {
    pub const ALL: [Stage; 3] = [Stage::Landing, Stage::Settled, Stage::Autumn];

    /// Brings a landing to this stage.
    pub fn set(self, world: &mut World) {
        match self {
            Stage::Landing => {}
            Stage::Settled => world.begin_lived_in(YEAR / 4, YEAR * 11 / 20),
            Stage::Autumn => world.begin_lived_in(YEAR * 2 / 5, YEAR / 2),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Terms {
    pub parts: u32,
    pub mind: u32,
    pub credit: Credit,
    pub truth: bool,
    /// 0: an island is lived from the landing for two years at most. Otherwise a batch is one year
    /// of it, the next batch goes on from there, and it is given up after so many years.
    pub years: i32,
    /// How far summer and winter lie apart, but on every fourth island they are as they will be.
    pub swing: f64,
    /// The stage of life in which the islands begin, for each four of them in turn.
    pub stages: [Stage; 4],
    /// Share of all stretches that is kept to learn from.
    pub share: f64,
}

pub struct Batch {
    islands: Vec<Island>,
    terms: Terms,
}

/// What an island of a batch is like: its place in the batch says how large it is.
pub fn island(k: usize, parts: u32) -> Settings {
    let size = SIZES[k % SIZES.len()];
    Settings { w: size, h: size, founders: size * size / ROOM_FOR_ONE, parts }
}

fn stage(k: usize, stages: &[Stage; 4]) -> Stage {
    stages[k / GOALS % stages.len()]
}

impl Batch {
    pub fn new(islands: usize, seed: u64, genome: &Genome, terms: Terms) -> Self {
        let begin = |k: usize| Island::new(k, seed + k as u64, genome, terms);
        Batch { islands: (0..islands).into_par_iter().map(begin).collect(), terms }
    }

    /// The next batch on the same islands, with what has been learned since. Where nobody is left,
    /// or the time is up, others land on a new island.
    pub fn go_on(mut self, seed: u64, genome: &Genome, terms: Terms) -> Self {
        self.islands.par_iter_mut().enumerate().for_each(|(k, island)| {
            let tick = island.people.world.tick;
            if island.people.world.alive() == 0 || tick >= terms.years * YEAR {
                *island = Island::new(k, seed + k as u64, genome, terms);
                return;
            }
            island.people.teach(genome);
            island.rows.iter_mut().for_each(Vec::clear);
            (island.deaths, island.lived, island.over) = (0.0, 0.0, false);
            island.until = tick + YEAR;
        });
        self.terms = terms;
        self
    }

    /// Lives on for so many ticks. Says whether it is over everywhere.
    pub fn live(&mut self, ticks: usize, critic: &[f32]) -> bool {
        let terms = self.terms;
        self.islands.par_iter_mut().with_max_len(1).for_each(|island| {
            for _ in 0..ticks {
                if !island.over {
                    island.tick(critic, terms);
                }
            }
        });
        self.islands.iter().all(|i| i.over)
    }

    /// Everything that happened, ready to learn from, and what became of the islands.
    pub fn close(&mut self, critic: &[f32]) -> (Vec<Vec<Moment>>, Outcome) {
        let credit = self.terms.credit;
        let mut outcome = Outcome::default();
        let n = self.islands.len() as f64;
        for i in &self.islands {
            outcome.deaths += i.deaths;
            outcome.lived += i.lived;
            outcome.lasted += i.people.world.tick as f64 / n;
            outcome.left += i.people.world.alive() as f64 / n;
        }
        let stages = self.terms.stages;
        let landings = stages.contains(&Stage::Landing);
        let mild = |k: usize| k % GOALS != 0 && (!landings || stage(k, &stages) == Stage::Landing);
        let some = || self.islands.iter().enumerate().filter(|(k, _)| mild(*k)).map(|(_, i)| i);
        let landed: f64 = some().map(|i| i.landed).sum();
        outcome.kept = some().map(|i| i.people.world.alive() as f64).sum::<f64>() / landed;
        let truth = self.terms.truth;
        let weighed = |island: &mut Island| island.weigh(critic, &credit, truth);
        let rows: Vec<Vec<Moment>> = self.islands.par_iter_mut().flat_map(weighed).collect();
        outcome.foresight = foresight(&rows, credit.views[0].gamma);
        (rows, outcome)
    }
}

/// What became of a batch.
#[derive(Clone, Copy, Default, Debug)]
pub struct Outcome {
    pub deaths: f64,
    /// Ticks lived by everyone together.
    pub lived: f64,
    /// Mean ticks until an island was empty or the time was up, and people left on it then.
    pub lasted: f64,
    pub left: f64,
    /// People left next to those who landed, on the islands with mild seasons.
    pub kept: f64,
    /// Share of the differences between lives, in what was still to come, that the critic foresaw.
    pub foresight: f64,
}

impl Island {
    fn new(k: usize, seed: u64, genome: &Genome, terms: Terms) -> Self {
        let swing = if k % GOALS == 0 { 1.0 } else { terms.swing };
        let stage = stage(k, &terms.stages);
        Island::like(island(k, terms.parts), (swing, stage), seed, genome, terms)
    }

    /// An island of any kind: how far summer and winter lie apart on it, and how far people are.
    pub fn like(
        set: Settings,
        (swing, stage): (f64, Stage),
        seed: u64,
        genome: &Genome,
        terms: Terms,
    ) -> Self {
        let customs = Customs { mind: terms.mind, frozen: true, ..Customs::default() };
        let mut people = Population::new(set, seed, vec![stock::one(genome)], customs);
        people.world.swing = swing;
        stage.set(&mut people.world);
        let until = match stage {
            Stage::Autumn => YEAR + SPRING,
            _ if terms.years > 0 => YEAR,
            _ => LASTS,
        };
        Island { until, ..Island::of(people, seed) }
    }

    /// An island where people live already.
    pub fn of(people: Population, seed: u64) -> Self {
        Island {
            landed: people.world.alive() as f64,
            people,
            rows: vec![],
            keeps: vec![],
            dice: Rng::from_seed(seed ^ 0xD1A2),
            deaths: 0.0,
            lived: 0.0,
            over: false,
            until: LASTS,
        }
    }

    /// Everything that was decided since this was last asked, with what each decision was worth.
    pub fn weigh(&mut self, critic: &[f32], credit: &Credit, truth: bool) -> Vec<Vec<Moment>> {
        let truths = truths(&self.people.world, truth);
        for (i, row) in self.rows.iter_mut().enumerate() {
            let brain = self.people.senses(i);
            let after = brain.map_or([0.0; critic::VIEWS], |b| {
                critic::value(critic, &critic::view(&b.senses, &b.memory, &truths[i]))
            });
            weigh(row, after, credit);
        }
        std::mem::take(&mut self.rows)
    }

    pub fn tick(&mut self, critic: &[f32], terms: Terms) {
        self.people.think();
        let truths = truths(&self.people.world, terms.truth);
        let n = self.people.brains.len();
        self.rows.resize_with(n, Vec::new);
        self.keeps.resize(n, false);
        for i in (0..n).filter(|&i| self.people.thought[i]) {
            let brain = self.people.brains[i].as_ref().unwrap();
            let view = critic::view(&brain.senses, &brain.choice.memory, &truths[i]);
            let value = critic::value(critic, &view);
            if self.rows[i].len() % STRETCH == 0 {
                self.keeps[i] = self.dice.unit() < terms.share;
            }
            let (told, choice) = (&brain.told, &brain.choice);
            let scene = || Scene { told: told.clone(), choice: choice.clone(), view: view.clone() };
            let scene = self.keeps[i].then(|| Box::new(scene()));
            self.rows[i].push(Moment { scene, value, ..Moment::default() });
        }
        let there: Vec<usize> =
            (0..n).filter(|&i| self.people.world.agents.energy[i] > 0.0).collect();
        self.people.act();
        for &i in &there {
            let died = self.people.world.agents.died[i] != LIVING;
            self.deaths += died as u8 as f64;
            let Some(m) = self.rows[i].last_mut().filter(|m| !m.last) else { continue };
            m.last = died;
            for (sum, view) in m.rewards.iter_mut().zip(terms.credit.views) {
                *sum += view.gamma.powi(m.ticks) * self.people.rewards[i];
            }
            m.ticks += 1;
        }
        self.lived += there.len() as f64;
        self.over = self.people.world.alive() == 0 || self.people.world.tick >= self.until;
    }
}

fn truths(w: &World, told: bool) -> Vec<Truth> {
    if told {
        truth::tell(w)
    } else {
        vec![[0.0; TRUTH]; w.agents.len()]
    }
}

/// Generalised advantage estimation (Schulman et al. 2016), backwards through one row, for each
/// view by itself.
pub fn weigh(row: &mut [Moment], after: [f32; critic::VIEWS], c: &Credit) {
    row.iter_mut().for_each(|m| m.advantage = 0.0);
    for (v, view) in c.views.iter().enumerate() {
        let weight = if v == 0 { 1.0 - c.far } else { c.far };
        if weight == 0.0 {
            continue;
        }
        let (mut next, mut sum, mut aim) = (after[v], 0.0, 0.0);
        for m in row.iter_mut().rev() {
            let gamma = if m.last { 0.0 } else { view.gamma.powi(m.ticks) };
            let reward = m.rewards[v];
            let surprise = reward + gamma * next - m.value[v];
            sum = surprise + gamma * view.lambda * sum;
            aim = surprise + gamma * view.aim * aim;
            m.advantage += weight * sum;
            (m.aim[v], next) = (aim + m.value[v], m.value[v]);
        }
    }
}

/// Compares the critic with what lives that ended really brought, not with its own guesses.
fn foresight(rows: &[Vec<Moment>], gamma: f32) -> f64 {
    let (mut n, mut sum, mut squares, mut misses) = (0.0, 0.0, 0.0, 0.0);
    for row in rows {
        let mut to_come = None;
        for m in row.iter().rev() {
            if m.last {
                to_come = Some(0.0);
            }
            let Some(later) = to_come else { continue };
            let real = m.rewards[0] as f64 + (gamma.powi(m.ticks) as f64) * later;
            to_come = Some(real);
            n += 1.0;
            sum += real;
            squares += real * real;
            misses += (real - m.value[0] as f64).powi(2);
        }
    }
    let spread = squares - sum * sum / f64::max(n, 1.0);
    1.0 - misses / spread.max(1e-9)
}
