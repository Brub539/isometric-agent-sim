//! Several teachers of one brain, each on a core of its own and with islands of its own. Nobody waits
//! for an island to end: all of them live on for a while, then everyone learns from what was decided
//! in that time, one step together, and life goes on where it was.
//!
//! What a teacher finds in a step is added to what the others found before anyone takes it, so many
//! teachers learn exactly what one would from all their islands. How much each has lived may differ,
//! and so a slow core holds nobody up.

use std::collections::BTreeMap;

use super::batch::{Island, Moment, Terms, LASTS, ROOM_FOR_ONE, SIZES};
use super::critic;
use super::lesson::relive;
use super::ppo::*;
use crate::brain::genome::{Genome, GENES};
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::simulation::World;

/// Numbers in what a teacher finds in one step: for the brain, for the critic, how different choices
/// have become, and from how many decisions.
pub const FOUND: usize = GENES + critic::SIZE + 2;
/// Times that everything decided in a round is looked at.
pub const EPOCHS: usize = 4;
/// Of the islands that land, the share that has the seasons which all will have in the end.
const GOALS: f64 = 0.25;
/// And the share that people have lived on for a while, if any.
const LIVED_IN: f64 = 0.25;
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
    /// What people had decided was weighed. For that they look around, which they may remember.
    Weighed,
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
    pub lived_in: bool,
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

struct Ground {
    island: Island,
    story: Story,
    saved: Vec<Saved>,
    /// Whether it began from a saved moment.
    again: bool,
}

pub struct Teacher {
    pub trainer: Trainer,
    /// Share of the islands that begin from a moment some time before everyone died on another one.
    pub again: f64,
    grounds: Vec<Ground>,
    bank: Vec<Saved>,
    /// The brains of the rounds that some story still needs.
    pub brains: BTreeMap<u32, Genome>,
    pub rounds: u32,
    /// Whose turn it is to live on.
    turn: usize,
    /// What was decided in this round, a row for each life, and where the stretches of them begin.
    rows: Vec<Vec<Moment>>,
    stretches: Vec<(u32, u32)>,
    /// Share of people left on islands that ended lately.
    pub kept: f64,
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
            turn: 0,
            rows: vec![],
            stretches: vec![],
            kept: (ENOUGH + FEW) / 2.0,
            round: Round::default(),
        };
        for k in 0..islands {
            let mut ground = t.land();
            // The first ones end early, one after the other. From then on it is never the same time
            // of the year everywhere.
            ground.island.until = (LASTS * (k as i32 + 1) / islands as i32).max(1);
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
            years: 0,
            swing: t.swing,
            lived_in: r.lived_in,
            share: 1.0,
        }
    }

    /// Others land on an island that nobody has seen, or a story goes on from a moment before it ended
    /// badly.
    fn land(&mut self) -> Ground {
        let terms = self.terms();
        let t = &mut self.trainer;
        if !self.bank.is_empty() && t.dice.unit() < self.again {
            let Saved { mut people, mut story } = self.bank[t.dice.below(self.bank.len())].clone();
            let (tick, seed) = (people.world.tick, (t.dice.unit() * 9e15) as u64);
            people.teach(&t.genome);
            people.stir(seed);
            story.turns.extend([(tick, Turn::Taught(self.rounds)), (tick, Turn::Stirred(seed))]);
            return Ground { island: Island::of(people, seed), story, saved: vec![], again: true };
        }
        let size = SIZES[t.dice.below(SIZES.len())];
        let set =
            Settings { w: size, h: size, founders: size * size / ROOM_FOR_ONE, parts: t.parts };
        let story = Story {
            set,
            swing: if t.dice.unit() < GOALS { 1.0 } else { t.swing },
            lived_in: terms.lived_in && t.dice.unit() < LIVED_IN,
            seed: (t.dice.unit() * 9e15) as u64,
            round: self.rounds,
            turns: vec![],
        };
        let kind = (story.swing, story.lived_in);
        let island = Island::like(set, kind, story.seed, &t.genome, terms);
        Ground { island, story, saved: vec![], again: false }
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
        self.round.ended += 1.0;
        self.round.empty += (left == 0.0) as u8 as f64;
        self.round.landed += island.landed;
        self.round.left += left;
        // The first ones end before their time and say nothing, unless they are empty. Those that
        // began again were chosen because it was hard there.
        if !ground.again && (left == 0.0 || island.until == LASTS) {
            self.kept += NEWS * (left / island.landed - self.kept);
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
        for Ground { island, story, .. } in &mut self.grounds {
            self.rows.extend(island.weigh(&self.trainer.critic, &terms.credit, terms.truth));
            story.turns.push((island.people.world.tick, Turn::Weighed));
        }
        self.stretches.clear();
        for (r, row) in self.rows.iter().enumerate() {
            self.stretches.extend((0..row.len()).step_by(STRETCH).map(|at| (r as u32, at as u32)));
        }
        let all = || self.rows.iter().flatten().map(|m| m.advantage as f64);
        self.round.decided = all().count() as f64;
        self.round.sum = all().sum();
        self.round.squares = all().map(|a| a * a).sum();
        self.round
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
        let mut path = vec![];
        for &(row, at) in &self.stretches[k * n / of..(k + 1) * n / of] {
            let row = &self.rows[row as usize];
            let stretch = &row[at as usize..(at as usize + STRETCH).min(row.len())];
            about[0] += relive(
                &t.genome,
                stretch,
                &t.recipe,
                (mean as f32, spread as f32, 1.0),
                &mut path,
                g,
            );
            judge(&t.critic, stretch, &t.recipe, 1.0, c);
            about[1] += stretch.len() as f32;
        }
        found
    }

    /// Takes the step that everyone found together.
    pub fn take(&mut self, found: &mut [f32]) {
        let n = found[FOUND - 1].max(1.0);
        found[..FOUND - 2].iter_mut().for_each(|v| *v /= n);
        let (g, rest) = found.split_at(GENES);
        let t = &mut self.trainer;
        if t.listening == 0 {
            t.policy_steps.step(&mut t.genome[..], g, t.recipe.rate);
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
            // As much for 12 islands as for the 12 of a batch that are not yet as they will be.
            let step = if kept > ENOUGH { HARDER } else { -HARDER * (kept < FEW) as u8 as f64 };
            t.swing = (t.swing + step * all.ended / 12.0).clamp(t.recipe.mild, 1.0);
        }
        self.kept = kept;
        self.rows.clear();
        self.round = Round::default();
        self.rounds += 1;
        self.brains.insert(self.rounds, t.genome.clone());
        for Ground { island, story, .. } in &mut self.grounds {
            island.people.teach(&t.genome);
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

    /// The story of island k so far, the tick it is at, and how many are alive.
    pub fn story(&self, k: usize) -> (&Story, i32, usize) {
        let Ground { island, story, .. } = &self.grounds[k];
        (story, island.people.world.tick, island.people.world.alive())
    }

    pub fn islands(&self) -> impl Iterator<Item = &World> {
        self.grounds.iter().map(|g| &g.island.people.world)
    }

    /// A whole round of one teacher alone. `enough`: decisions after which it learns.
    pub fn round(&mut self, enough: usize, slice: usize) -> Round {
        while self.live(slice) < enough {}
        let all = self.weigh();
        let looks = (all.decided as usize / self.trainer.recipe.look).max(1);
        for _ in 0..self.trainer.recipe.epochs {
            self.shuffle();
            let mut drift = 0.0;
            for k in 0..looks {
                let mut found = self.find(k, looks, &all);
                drift += found[FOUND - 2] / found[FOUND - 1].max(1.0) / looks as f32;
                self.take(&mut found);
            }
            if drift > self.trainer.recipe.drift {
                break;
            }
        }
        self.go_on(&all, self.kept);
        all
    }
}

impl Story {
    /// The island as it was at a tick, with everything that was done to it until then. `brain` knows
    /// those of the rounds.
    pub fn tell(&self, until: i32, mind: u32, brain: impl Fn(u32) -> Genome) -> Population {
        let customs = Customs { mind, frozen: true, ..Customs::default() };
        let landed = vec![stock::one(&brain(self.round))];
        let mut people = Population::new(self.set, self.seed, landed, customs);
        people.world.swing = self.swing;
        if self.lived_in {
            people.world.begin_lived_in();
        }
        let mut turns = self.turns.iter().peekable();
        loop {
            while let Some((_, turn)) = turns.next_if(|t| t.0 <= people.world.tick) {
                people.turn(*turn, &brain);
            }
            if people.world.tick >= until {
                return people;
            }
            people.tick();
        }
    }
}

impl Population {
    /// Does to an island what a teacher did.
    pub fn turn(&mut self, turn: Turn, brain: impl Fn(u32) -> Genome) {
        match turn {
            Turn::Weighed => (0..self.brains.len()).for_each(|i| {
                self.senses(i);
            }),
            Turn::Taught(round) => self.teach(&brain(round)),
            Turn::Stirred(seed) => self.stir(seed),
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

    #[test]
    fn a_story_can_be_told_again_to_the_last_bit() {
        let recipe = Recipe { look: 1000, epochs: 1, ..RECIPE };
        let parts = (1 << PARTS.len()) - 1;
        let mut t = Teacher::new(Trainer::untrained(4, recipe, parts, WHOLE), 2, 0.6);
        let mut again = 0;
        for _ in 0..24 {
            t.round(2_000, 25);
            for g in &t.grounds {
                let tick = g.island.people.world.tick;
                let told = g.story.tell(tick, WHOLE, |round| t.brains[&round].clone());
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
