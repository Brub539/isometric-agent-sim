//! Several teachers of one brain, each on a core of its own and with islands of its own. Nobody waits
//! for an island to end: all of them live on for a while, then everyone learns from what was decided
//! in that time, one step together, and life goes on where it was.
//!
//! What a teacher finds in a step is added to what the others found before anyone takes it, so many
//! teachers learn exactly what one would from all their islands. How much each has lived may differ,
//! and so a slow core holds nobody up.

use std::collections::BTreeMap;
use std::sync::Arc;

use rayon::prelude::*;

use super::critic;
use super::island::{Island, Moment, Stage, Terms, LASTS, ROOM_FOR_ONE, SIZES};
use super::lesson::{self, relive, Path};
use super::ppo::*;
use crate::brain::genome::{Genome, GENES};
use crate::brain::math::Turned;
use crate::evolution::moments::{put, MOMENTS};
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::simulation::World;

/// Numbers in what a teacher finds in one step: for the brain, for the critic, how different choices
/// have become, and from how many decisions.
pub const FOUND: usize = GENES + critic::SIZE + 2;
/// Of the islands that land, the share that has the seasons which all will have in the end.
const GOALS: f64 = 0.25;
/// An island counts for so much in what `kept` says, and moves the seasons by so much of a whole
/// step.
const NEWS: f64 = 0.1;

/// Ticks between two moments of an island that are saved, and how many are kept until it ends. So a
/// moment to begin from again lies 400 to 600 ticks before the last one died.
const SAVE: i32 = 200;
const SAVED: usize = 3;
/// How many such moments a teacher keeps.
const BANK: usize = 6;

/// Something that was done to an island from outside, and the tick after which it was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// They got the brain of this round.
    Taught(u32),
    /// Chance went another way from here on, because it is lived again.
    Stirred(u64),
}

/// All it takes to live the same story again, to the last bit.
#[derive(Clone)]
pub struct Story {
    pub set: Settings,
    pub swing: f64,
    pub stage: Stage,
    pub seed: u64,
    /// The round of the brain that they landed with.
    pub round: u32,
    pub turns: Vec<(i32, Turn)>,
}

/// A moment in the life of an island.
#[derive(Clone)]
struct Saved {
    people: Population,
    story: Story,
}

pub struct Ground {
    /// Counts up with every island that a teacher has.
    pub number: u32,
    island: Island,
    pub story: Story,
    saved: Vec<Saved>,
    /// Whether it began from a saved moment.
    pub again: bool,
    /// How many people were left when the island before it ended, or -1 for the first.
    pub before: i32,
}

impl Ground {
    pub fn world(&self) -> &World {
        &self.island.people.world
    }

    pub fn landed(&self) -> f64 {
        self.island.landed
    }
}

/// Some decisions in a row out of one life: which life, where they begin, and their facts turned around
/// for the brain and for the critic. All of it is looked at several times, and the facts stay as they
/// are.
struct Stretch {
    row: usize,
    at: usize,
    told: Turned,
    viewed: Turned,
}

impl Stretch {
    fn of(row: usize, at: usize, some: &[Moment]) -> Self {
        let views: Vec<_> = some.iter().map(|m| &m.scene.view[..]).collect();
        Stretch { row, at, told: lesson::turn(some), viewed: critic::turn(&views) }
    }
}

pub struct Teacher {
    pub trainer: Trainer,
    /// Share of the islands that begin from a moment some time before everyone died on another one.
    pub again: f64,
    grounds: Vec<Ground>,
    bank: Vec<Saved>,
    count: u32,
    /// The brains of the rounds that some story still needs.
    pub brains: BTreeMap<u32, Genome>,
    pub rounds: u32,
    /// Whose turn it is to live on.
    turn: usize,
    /// What was decided in this round, a row for each life, and where the stretches of them begin.
    rows: Vec<Vec<Moment>>,
    stretches: Vec<Stretch>,
    /// Share of people left on islands that ended lately.
    pub kept: f64,
    /// People over two years with full winters, as a share of those who landed, on each such island
    /// that ended since somebody asked.
    pub fared: Vec<f64>,
    pub round: Round,
}

/// What came of a round, for one teacher or for all together.
#[derive(Clone, Copy, Default, Debug)]
pub struct Round {
    /// Decisions, the sum of their advantages, and of the squares of those.
    pub decided: f64,
    pub sum: f64,
    pub squares: f64,
    pub lived: f64,
    pub deaths: f64,
    /// Islands that ended, how many of those were empty, and what became of their people: how many
    /// landed and how many were left.
    pub ended: f64,
    pub empty: f64,
    pub landed: f64,
    pub left: f64,
}

impl Round {
    pub const TOLD: usize = 9;

    pub fn told(&self) -> [f64; Round::TOLD] {
        let r = self;
        [r.decided, r.sum, r.squares, r.lived, r.deaths, r.ended, r.empty, r.landed, r.left]
    }

    pub fn from_told(t: [f64; Round::TOLD]) -> Self {
        let [decided, sum, squares, lived, deaths, ended, empty, landed, left] = t;
        Round { decided, sum, squares, lived, deaths, ended, empty, landed, left }
    }
}

impl Teacher {
    pub fn new(trainer: Trainer, islands: usize, again: f64) -> Self {
        let mut t = Teacher {
            brains: BTreeMap::from([(0, trainer.genome.clone())]),
            rounds: 0,
            trainer,
            again,
            grounds: vec![],
            bank: vec![],
            count: 0,
            turn: 0,
            rows: vec![],
            stretches: vec![],
            kept: (ENOUGH + FEW) / 2.0,
            fared: vec![],
            round: Round::default(),
        };
        for k in 0..islands {
            let mut ground = t.land();
            // The first ones end early, one after the other. From then on it is never the same time
            // of the year everywhere.
            let (now, end) = (ground.world().tick, ground.island.until);
            ground.island.until = (now + (end - now) * (k as i32 + 1) / islands as i32).max(1);
            t.grounds.push(ground);
        }
        t
    }

    fn terms(&self) -> Terms {
        let (t, r) = (&self.trainer, &self.trainer.recipe);
        Terms {
            parts: t.parts,
            mind: t.mind,
            credit: r.credit,
            truth: r.truth,
            swing: t.swing,
            stages: r.stages,
        }
    }

    /// Others land on an island that nobody has seen, or a story goes on from a moment before it ended
    /// badly.
    fn land(&mut self) -> Ground {
        let terms = self.terms();
        let t = &mut self.trainer;
        self.count += 1;
        let number = self.count;
        if !self.bank.is_empty() && t.dice.unit() < self.again {
            let Saved { mut people, mut story } = self.bank[t.dice.below(self.bank.len())].clone();
            let (tick, seed) = (people.world.tick, (t.dice.unit() * 9e15) as u64);
            people.teach(&t.genome);
            people.stir(seed);
            story.turns.extend([(tick, Turn::Taught(self.rounds)), (tick, Turn::Stirred(seed))]);
            let island = Island::of(people);
            return Ground { number, island, story, saved: vec![], again: true, before: -1 };
        }
        let size = SIZES[t.dice.below(SIZES.len())];
        let set =
            Settings { w: size, h: size, founders: size * size / ROOM_FOR_ONE, parts: t.parts };
        let story = Story {
            set,
            swing: if t.dice.unit() < GOALS { 1.0 } else { t.swing },
            stage: terms.stages[t.dice.below(terms.stages.len())],
            seed: (t.dice.unit() * 9e15) as u64,
            round: self.rounds,
            turns: vec![],
        };
        let kind = (story.swing, story.stage);
        let mut island = Island::like(set, kind, story.seed, &t.genome, terms);
        island.people.customs.whims = t.recipe.whims;
        Ground { number, island, story, saved: vec![], again: false, before: -1 }
    }

    /// Lets one island live on for so many ticks. Returns how much was decided in this round so far.
    pub fn live(&mut self, ticks: usize) -> usize {
        let terms = self.terms();
        let k = self.turn;
        self.turn = (k + 1) % self.grounds.len();
        for _ in 0..ticks {
            let Ground { island, story, saved, .. } = &mut self.grounds[k];
            let before = (island.lived, island.deaths);
            island.tick(&self.trainer.critic, terms);
            self.round.lived += island.lived - before.0;
            self.round.deaths += island.deaths - before.1;
            self.round.decided += island.people.thought.iter().filter(|t| **t).count() as f64;
            if island.over {
                self.end(k, terms);
            } else if self.again > 0.0 && island.people.world.tick % SAVE == 0 {
                if saved.len() == SAVED {
                    saved.remove(0);
                }
                saved.push(Saved { people: island.people.clone(), story: story.clone() });
            }
        }
        self.round.decided as usize
    }

    /// Everyone is dead on island k, or the time is up.
    fn end(&mut self, k: usize, terms: Terms) {
        let next = self.land();
        let mut ground = std::mem::replace(&mut self.grounds[k], next);
        let island = &mut ground.island;
        self.rows.extend(island.weigh(&self.trainer.critic, &terms.credit, terms.truth));
        let left = island.people.world.alive() as f64;
        self.grounds[k].before = left as i32;
        self.round.ended += 1.0;
        self.round.empty += (left == 0.0) as u8 as f64;
        self.round.landed += island.landed;
        self.round.left += left;
        // The first ones end before their time and say nothing, unless they are empty. Those that
        // began again were chosen because it was hard there.
        if !ground.again
            && ground.story.stage == Stage::Landing
            && (left == 0.0 || island.until == LASTS)
        {
            self.kept += NEWS * (left / island.landed - self.kept);
        }
        if !ground.again
            && (ground.story.stage, ground.story.swing) == (Stage::Landing, 1.0)
            && island.until == LASTS
        {
            self.fared.push(island.lived / island.landed / LASTS as f64);
        }
        if left == 0.0 && !ground.saved.is_empty() {
            if self.bank.len() == BANK {
                self.bank.remove(0);
            }
            self.bank.push(ground.saved.swap_remove(0));
        }
    }

    /// Ends the round: weighs all that was decided in it.
    pub fn weigh(&mut self) -> Round {
        let terms = self.terms();
        for Ground { island, .. } in &mut self.grounds {
            self.rows.extend(island.weigh(&self.trainer.critic, &terms.credit, terms.truth));
        }
        if self.trainer.recipe.blind {
            self.deal_out();
        }
        self.stretches.clear();
        for (r, row) in self.rows.iter().enumerate() {
            let all = row.chunks(STRETCH).enumerate();
            self.stretches.extend(all.map(|(k, some)| Stretch::of(r, k * STRETCH, some)));
        }
        let all = || self.rows.iter().flatten().map(|m| m.advantage as f64);
        self.round.decided = all().count() as f64;
        self.round.sum = all().sum();
        self.round.squares = all().map(|a| a * a).sum();
        self.round
    }

    /// Praise and blame go to whoever gets them by lot.
    fn deal_out(&mut self) {
        let mut all: Vec<f32> = self.rows.iter().flatten().map(|m| m.advantage).collect();
        for k in (1..all.len()).rev() {
            all.swap(k, self.trainer.dice.below(k + 1));
        }
        self.rows.iter_mut().flatten().zip(all).for_each(|(m, a)| m.advantage = a);
    }

    /// Everything is looked at once more, in a new order.
    pub fn shuffle(&mut self) {
        for k in (1..self.stretches.len()).rev() {
            self.stretches.swap(k, self.trainer.dice.below(k + 1));
        }
    }

    /// What this teacher finds in the k-th of `of` parts of what was decided. `all` is the round of
    /// everyone together.
    pub fn find(&self, k: usize, of: usize, all: &Round) -> Vec<f32> {
        let mean = all.sum / all.decided;
        let spread = (all.squares / all.decided - mean * mean).max(0.0).sqrt() + 1e-6;
        let mut found = vec![0.0; FOUND];
        let (g, rest) = found.split_at_mut(GENES);
        let (c, about) = rest.split_at_mut(critic::SIZE);
        let t = &self.trainer;
        let n = self.stretches.len();
        let mut path = Path::default();
        for Stretch { row, at, told, viewed } in &self.stretches[k * n / of..(k + 1) * n / of] {
            let row = &self.rows[*row];
            let stretch = &row[*at..(at + STRETCH).min(row.len())];
            about[0] += relive(
                &t.genome,
                (stretch, told),
                &t.recipe,
                (mean as f32, spread as f32, 1.0),
                &mut path,
                g,
            );
            judge(&t.critic, (stretch, viewed), &t.recipe, 1.0, c);
            about[1] += stretch.len() as f32;
        }
        found
    }

    /// Takes the step that everyone found together.
    pub fn take(&mut self, found: &mut [f32]) {
        let n = found[FOUND - 1].max(1.0);
        found[..FOUND - 2].iter_mut().for_each(|v| *v /= n);
        let (g, rest) = found.split_at_mut(GENES);
        let t = &mut self.trainer;
        if t.listening == 0 && t.recipe.even > 0.0 {
            t.even.slope(g);
            let mut step = vec![0.0; GENES];
            t.policy_steps.step(&mut step, g, t.recipe.rate);
            t.even.step(&mut step);
            Arc::make_mut(&mut t.genome).iter_mut().zip(step).for_each(|(w, s)| *w += s);
        } else if t.listening == 0 {
            t.policy_steps.step(&mut Arc::make_mut(&mut t.genome)[..], g, t.recipe.rate);
        }
        t.critic_steps.step(&mut t.critic, &rest[..critic::SIZE], 2.0 * t.recipe.rate);
    }

    /// Everyone goes on living, with what has been learned. `all` is the round of everyone together,
    /// and `kept` what the teachers say on average.
    pub fn go_on(&mut self, all: &Round, kept: f64) {
        let t = &mut self.trainer;
        t.steps += all.lived as u64;
        t.listening = t.listening.saturating_sub(1);
        if t.recipe.mild < 1.0 {
            // One whole step for every twelve islands that ended.
            let step = if kept > ENOUGH { HARDER } else { -HARDER * (kept < FEW) as u8 as f64 };
            t.swing = (t.swing + step * all.ended / 12.0).clamp(t.recipe.mild, 1.0);
        }
        self.kept = kept;
        self.rows.clear();
        self.round = Round::default();
        self.teach();
    }

    /// Goes on from what another teacher has learned so far, on its own islands.
    pub fn follow(&mut self, state: &[f32], recipe: Recipe) {
        self.trainer.resume(state);
        self.trainer.recipe = recipe;
        self.teach();
    }

    /// Everyone on the islands gets the brain as it is now.
    fn teach(&mut self) {
        let t = &self.trainer;
        self.rounds += 1;
        self.brains.insert(self.rounds, t.genome.clone());
        for Ground { island, story, .. } in &mut self.grounds {
            island.people.teach(&t.genome);
            island.people.customs.whims = t.recipe.whims;
            story.turns.push((island.people.world.tick, Turn::Taught(self.rounds)));
        }
        let taught = |story: &Story, round| {
            story.round == round || story.turns.iter().any(|t| t.1 == Turn::Taught(round))
        };
        let grounds = self.grounds.iter();
        let stories: Vec<&Story> = grounds
            .flat_map(|g| std::iter::once(&g.story).chain(g.saved.iter().map(|s| &s.story)))
            .chain(self.bank.iter().map(|s| &s.story))
            .collect();
        self.brains.retain(|&round, _| stories.iter().any(|s| taught(s, round)));
    }

    /// For tests: what was decided in this round, weighed.
    pub fn rows(&self) -> &[Vec<Moment>] {
        &self.rows
    }
    pub fn listen(&mut self, rounds: u32) {
        self.trainer.listening = rounds;
    }

    pub fn grounds(&self) -> &[Ground] {
        &self.grounds
    }

    /// What people on these islands would do in each of `MOMENTS`, with each of two brains: the sums of
    /// the odds before and after the change with the first, the same with the second, and how many
    /// were asked.
    pub fn answers(&self, brains: &[Genome; 2]) -> Vec<[f64; 5]> {
        let ask = |moment| {
            let mut sums = [[0.0; 4]; 2];
            let [a, b] = &mut sums;
            for g in &self.grounds {
                put(&g.island.people, moment, brains, &mut [&mut *a, &mut *b]);
            }
            let [[a0, a1, _, n], [b0, b1, ..]] = sums;
            [a0, a1, b0, b1, n]
        };
        MOMENTS.iter().map(ask).collect()
    }
}

/// A whole round of several teachers, each on a thread of its own. Each decides as much as the others,
/// so the same seeds give the same training. `enough`: decisions of all together, after which they
/// learn.
pub fn round(teachers: &mut [Teacher], enough: usize, slice: usize) -> Round {
    let each = enough.div_ceil(teachers.len());
    let live = |t: &mut Teacher| {
        while t.live(slice) < each {}
        t.weigh()
    };
    let rounds: Vec<Round> = teachers.par_iter_mut().with_max_len(1).map(live).collect();
    let mut told = [0.0; Round::TOLD];
    rounds.iter().for_each(|r| told.iter_mut().zip(r.told()).for_each(|(sum, v)| *sum += v));
    let all = Round::from_told(told);
    study(teachers, &all);
    let kept = teachers.iter().map(|t| t.kept).sum::<f64>() / teachers.len() as f64;
    teachers.iter_mut().for_each(|t| t.go_on(&all, kept));
    all
}

/// The same, and somebody looks at what was decided before it is learned from.
pub fn round_seen(
    teachers: &mut [Teacher],
    enough: usize,
    slice: usize,
    mut see: impl FnMut(&[Teacher], &Round),
) -> Round {
    let each = enough.div_ceil(teachers.len());
    let live = |t: &mut Teacher| {
        while t.live(slice) < each {}
        t.weigh()
    };
    let rounds: Vec<Round> = teachers.par_iter_mut().with_max_len(1).map(live).collect();
    let mut told = [0.0; Round::TOLD];
    rounds.iter().for_each(|r| told.iter_mut().zip(r.told()).for_each(|(sum, v)| *sum += v));
    let all = Round::from_told(told);
    see(teachers, &all);
    study(teachers, &all);
    let kept = teachers.iter().map(|t| t.kept).sum::<f64>() / teachers.len() as f64;
    teachers.iter_mut().for_each(|t| t.go_on(&all, kept));
    all
}

/// Learns together from what was decided in this round.
fn study(teachers: &mut [Teacher], all: &Round) {
    let recipe = teachers[0].trainer.recipe;
    if recipe.unusual > 1.0 {
        let mut usual = teachers[0].trainer.usual.clone();
        usual.note(teachers.iter().flat_map(|t| t.rows.iter().flatten()));
        teachers.par_iter_mut().for_each(|t| {
            t.rows.iter_mut().flatten().for_each(|m| m.weight = usual.weight(m, recipe.unusual));
            t.trainer.usual = usual.clone();
        });
    }
    if recipe.even > 0.0 {
        let mut even = teachers[0].trainer.even.clone();
        even.note(teachers.iter().flat_map(|t| t.rows.iter().flatten()));
        teachers.iter_mut().for_each(|t| t.trainer.even = even.clone());
    }
    let steps = (all.decided as usize / recipe.look).max(1);
    for _ in 0..recipe.epochs {
        teachers.iter_mut().for_each(Teacher::shuffle);
        let mut drift = 0.0;
        for k in 0..steps {
            let found = teachers.par_iter_mut().with_max_len(1).map(|t| t.find(k, steps, all));
            let add = |mut a: Vec<f32>, b: Vec<f32>| {
                a.iter_mut().zip(&b).for_each(|(x, y)| *x += y);
                a
            };
            // In their order, so that the sum is the same to the last bit every time.
            let found = found.collect::<Vec<_>>().into_iter().reduce(add).unwrap();
            drift += found[FOUND - 2] / found[FOUND - 1].max(1.0) / steps as f32;
            teachers.par_iter_mut().for_each(|t| t.take(&mut found.clone()));
        }
        if drift > recipe.drift {
            break;
        }
    }
}

impl Story {
    /// All rounds whose brains it needs, each once.
    pub fn rounds(&self) -> Vec<u32> {
        let mut all = vec![self.round];
        all.extend(self.turns.iter().filter_map(|t| match t.1 {
            Turn::Taught(round) => Some(round),
            _ => None,
        }));
        all.sort();
        all.dedup();
        all
    }

    /// As plain numbers, with the tick at which it has arrived.
    pub fn write(&self, now: i32) -> Vec<f64> {
        let s = &self.set;
        let mut all = vec![now as f64, s.w as f64, s.founders as f64, s.parts as f64, self.swing];
        all.extend([self.stage as u8 as f64, self.seed as f64, self.round as f64]);
        for &(tick, turn) in &self.turns {
            let (kind, what) = match turn {
                Turn::Taught(round) => (1.0, round as f64),
                Turn::Stirred(seed) => (2.0, seed as f64),
            };
            all.extend([tick as f64, kind, what]);
        }
        all
    }

    pub fn read(all: &[f64]) -> Option<(Self, i32)> {
        let (&[now, w, founders, parts, swing, stage, seed, round], turns) =
            all.split_first_chunk()?;
        let turn = |t: &[f64]| {
            let turn = match t[1] as u8 {
                1 => Turn::Taught(t[2] as u32),
                _ => Turn::Stirred(t[2] as u64),
            };
            (t[0] as i32, turn)
        };
        let size = w as usize;
        let story = Story {
            set: Settings { w: size, h: size, founders: founders as usize, parts: parts as u32 },
            swing,
            stage: *Stage::ALL.get(stage as usize)?,
            seed: seed as u64,
            round: round as u32,
            turns: turns.chunks_exact(3).map(turn).collect(),
        };
        Some((story, now as i32))
    }
}

/// A story that is being told again.
pub struct Tale {
    story: Story,
    brains: BTreeMap<u32, Genome>,
    /// How many of its turns have been taken.
    taken: usize,
}

impl Tale {
    pub fn new(story: Story, brains: BTreeMap<u32, Genome>) -> Self {
        Tale { story, brains, taken: 0 }
    }

    pub fn begin(&mut self, mind: u32) -> Population {
        let s = &self.story;
        let customs = Customs { mind, frozen: true, whims: RECIPE.whims, ..Customs::default() };
        let landed = vec![stock::one(&self.brains[&s.round])];
        let mut people = Population::new(s.set, s.seed, landed, customs);
        people.world.swing = s.swing;
        s.stage.set(&mut people.world);
        self.go_on(&mut people);
        people
    }

    /// After every tick: does to the island what the teacher did then.
    pub fn go_on(&mut self, people: &mut Population) {
        while let Some(&(tick, turn)) = self.story.turns.get(self.taken) {
            if tick > people.world.tick {
                return;
            }
            self.taken += 1;
            match turn {
                Turn::Taught(round) => people.teach(&self.brains[&round]),
                Turn::Stirred(seed) => people.stir(seed),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::WHOLE;

    /// Everything about an island that can be told in numbers.
    fn all(p: &Population) -> Vec<u64> {
        let a = &p.world.agents;
        let mut all: Vec<u64> =
            a.x.iter().chain(&a.y).chain(&a.energy).map(|v| v.to_bits()).collect();
        let minds = p.brains.iter().flatten().flat_map(|b| b.memory);
        all.extend(minds.map(|m| m.to_bits() as u64));
        all.extend([p.world.rng.0 as u64, p.world.rng.1 as u64]);
        all
    }

    /// Some of those who know nothing are still alive then.
    const END: i32 = 175;

    #[test]
    fn a_teacher_steps_the_same_world_as_anyone_else() {
        let recipe = Recipe { epochs: 0, mild: 1.0, ..RECIPE };
        let parts = (1 << PARTS.len()) - 1;
        let mut ends = vec![];
        for (enough, slice) in [(300, 1), (2_000, 25), (900, 7)] {
            // With nothing learned the brain stays, and only how ticks and rounds are cut differs.
            let mut t = Teacher::new(Trainer::untrained(4, recipe, parts, WHOLE), 1, 0.0);
            let tick = |t: &Teacher| t.grounds[0].island.people.world.tick;
            t.grounds[0].island.until = LASTS;
            while tick(&t) < END {
                let left = |t: &Teacher| (END - tick(t)) as usize;
                while left(&t) > 0 && t.live(slice.min(left(&t))) < enough {}
                let all = t.weigh();
                t.go_on(&all, 0.0);
            }
            ends.push(all(&t.grounds[0].island.people));
        }
        assert!(ends[0].len() > 100 && ends.iter().all(|end| *end == ends[0]));
    }

    #[test]
    fn a_story_can_be_told_again_to_the_last_bit() {
        let recipe = Recipe { look: 1000, epochs: 1, ..RECIPE };
        let parts = (1 << PARTS.len()) - 1;
        let mut t = Teacher::new(Trainer::untrained(4, recipe, parts, WHOLE), 2, 0.6);
        let mut again = 0;
        for _ in 0..24 {
            round(std::slice::from_mut(&mut t), 2_000, 25);
            for g in &t.grounds {
                let tick = g.island.people.world.tick;
                let (story, until) = Story::read(&g.story.write(tick)).unwrap();
                let brains = story.rounds().iter().map(|r| (*r, t.brains[r].clone())).collect();
                let mut tale = Tale::new(story, brains);
                let mut told = tale.begin(WHOLE);
                while told.world.tick < until {
                    told.tick();
                    tale.go_on(&mut told);
                }
                assert!(
                    all(&told) == all(&g.island.people),
                    "round {}: {:?}",
                    t.rounds,
                    g.story.turns
                );
                again += g.again as u32;
            }
        }
        assert!(again > 0, "nobody began again");
    }
}
