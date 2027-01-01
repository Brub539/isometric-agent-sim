//! An island where everyone has the same brain and every decision is written down, from the day the
//! first families land until everyone is dead or the time is up. Nobody is added on the way.

use super::critic;
use super::truth::{self, Truth, TRUTH};
use crate::brain::genome::Genome;
use crate::brain::packed::Packed;
use crate::brain::Choice;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::simulation::World;

/// How many tiles an island may measure across, and tiles of map for each person who lands.
pub const SIZES: [usize; 4] = [64, 32, 48, 40];
pub const ROOM_FOR_ONE: usize = 90;
/// Ticks after which a people that still lives is left alone: two years.
pub const LASTS: i32 = 3 * YEAR / 2;
/// Ticks of the new year that are still lived where only a winter is.
const SPRING: i32 = DAY / 4;
/// Of the children whose milk has ended, the share that begins hungry beside a parent who has eaten.
const HUNGRY: f64 = 0.3;

/// What a decision was made from.
#[derive(Clone)]
pub struct Scene {
    pub told: Packed,
    pub choice: Choice,
    /// The same as the critic saw it.
    pub view: Vec<(u16, f32)>,
}

/// One decision, and what came of it until the next.
#[derive(Clone)]
pub struct Moment {
    pub scene: Box<Scene>,
    /// What the critic expected, and what it brought, as each view counts it.
    pub value: [f32; critic::VIEWS],
    pub rewards: [f32; critic::VIEWS],
    /// Ticks until the next decision.
    pub ticks: i32,
    /// The life ended with it.
    pub last: bool,
    pub advantage: f32,
    pub aim: [f32; critic::VIEWS],
    /// How much the brain learns from it next to a usual one: more where something unusual is told.
    pub weight: f32,
}

impl Moment {
    pub fn new(scene: Scene, value: [f32; critic::VIEWS]) -> Self {
        Moment {
            scene: Box::new(scene),
            value,
            rewards: [0.0; critic::VIEWS],
            ticks: 0,
            last: false,
            advantage: 0.0,
            aim: [0.0; critic::VIEWS],
            weight: 1.0,
        }
    }
}

/// An island, and everything that was decided on it, a row for each row of people.
pub(super) struct Island {
    pub people: Population,
    pub rows: Vec<Vec<Moment>>,
    pub landed: f64,
    pub deaths: f64,
    pub lived: f64,
    pub over: bool,
    /// The tick at which the time is up here.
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

/// How far people are when an island begins. Exams and the page only know landings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Landing,
    /// Homes and stores by lot, some time between high summer and the first weeks of winter.
    Settled,
    /// The same in late summer, and lived only until the next spring.
    Autumn,
    /// Lived in, in the first half of winter, and nobody is full.
    Lean,
    /// Lived in, with everyone in the middle of some work, for a day. What one does with a lump of ore
    /// beside a fire comes up once in thousands of choices elsewhere, which is too rare to learn from.
    Midst,
}

impl Stage {
    pub const ALL: [Stage; 5] =
        [Stage::Landing, Stage::Settled, Stage::Autumn, Stage::Lean, Stage::Midst];

    /// Brings a landing to this stage.
    pub fn set(self, world: &mut World) {
        match self {
            Stage::Landing => {}
            Stage::Settled => {
                world.begin_lived_in(YEAR / 4, YEAR * 11 / 20);
                world.begin_with_teams();
            }
            Stage::Autumn => world.begin_lived_in(YEAR * 2 / 5, YEAR / 2),
            Stage::Lean => {
                world.begin_lived_in(YEAR * 3 / 5, YEAR * 4 / 5);
                world.go_hungry();
            }
            Stage::Midst => {
                world.begin_lived_in(YEAR / 4, YEAR * 3 / 5);
                world.begin_with_teams();
                world.begin_busy(1.0);
                world.begin_at_mines(0.5);
                world.begin_among_the_hungry(HUNGRY);
            }
        }
    }
}

/// How people live on the islands that they learn from.
#[derive(Clone, Copy)]
pub struct Terms {
    pub parts: u32,
    pub mind: u32,
    pub credit: Credit,
    pub truth: bool,
    /// How far summer and winter lie apart, but on some islands they are as they will be.
    pub swing: f64,
    /// The stages of life in which islands begin. Each is drawn as often as it stands here.
    pub stages: [Stage; 4],
}

impl Island {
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
        // For lessons: FLEET=n, on every second island a boat for every n grown people.
        if let Some(n) = std::env::var("FLEET").ok().and_then(|v| v.parse().ok()).filter(|_| seed % 2 == 0) {
            people.world.begin_with_boats(n);
        }
        let until = match stage {
            Stage::Autumn => YEAR + SPRING,
            Stage::Midst => people.world.tick + DAY,
            _ => LASTS,
        };
        Island { until, ..Island::of(people) }
    }

    /// An island where people live already.
    pub fn of(people: Population) -> Self {
        Island {
            landed: people.world.alive() as f64,
            people,
            rows: vec![],
            deaths: 0.0,
            lived: 0.0,
            over: false,
            until: LASTS,
        }
    }

    /// Everything that was decided since this was last asked, with what each decision was worth.
    pub fn weigh(&mut self, critic: &[f32], credit: &Credit, truth: bool) -> Vec<Vec<Moment>> {
        let truths = truths(&self.people, truth, |i| self.people.brains[i].is_some());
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
        let truths = truths(&self.people, terms.truth, |i| self.people.thought[i]);
        let n = self.people.brains.len();
        self.rows.resize_with(n, Vec::new);
        for i in (0..n).filter(|&i| self.people.thought[i]) {
            let brain = self.people.brains[i].as_ref().unwrap();
            let view = critic::view(&brain.senses, &brain.choice.memory, &truths[i]);
            let value = critic::value(critic, &view);
            let scene = Scene { told: brain.told.clone(), choice: brain.choice.clone(), view };
            self.rows[i].push(Moment::new(scene, value));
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

/// What the critic is told about those who are asked for.
fn truths(p: &Population, told: bool, asked: impl Fn(usize) -> bool) -> Vec<Truth> {
    let w = &p.world;
    if !told {
        return vec![[0.0; TRUTH]; w.agents.len()];
    }
    let (mut all, mut them) = (truth::tell(w, &asked), vec![]);
    for (i, t) in all.iter_mut().enumerate().filter(|(i, _)| asked(*i)) {
        t[truth::FAMILY..truth::FAMILY + 3].copy_from_slice(&p.family_of(i, &mut them));
    }
    all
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
