//! One island and the brains of everyone on it.

use std::sync::Arc;

use super::doing::{carry_on, set_out};
use super::kin::Kin;
use crate::agent::comfort::KINSHIP;
use crate::brain::genome::{cross, mutate, random, Genome, Mutation, MEMORY};
use crate::brain::network;
use crate::brain::notebook::Notebook;
use crate::brain::packed::Packed;
use crate::brain::{Brain, PLACES_KNOWN, TASTES};
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

/// A whole creature: the genes of its brain and those of its body.
#[derive(Clone)]
pub struct Creature {
    pub brain: Genome,
    /// None takes whatever body the world gives.
    pub body: Option<[f64; N_GENES]>,
    pub generation: i32,
}

/// Only for tests: relatives count by being alive alone, not by how well they are.
static LIVES: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| crate::world::pits::knob("LIVES", 0.0) > 0.0);
static FAMILY: std::sync::LazyLock<f32> =
    std::sync::LazyLock::new(|| crate::world::pits::knob("FAMILY", 0.0) as f32);

#[derive(Clone, Copy, Default)]
pub struct Customs {
    /// The parts of a mind that are switched on.
    pub mind: u32,
    pub mutation: Mutation,
    /// Children get a brain from the stock instead of their parents': evolution stands still.
    pub frozen: bool,
    /// A control: children get the genes of two of the living drawn by lot, and not those of their
    /// parents. Whoever does well leaves no more behind than anyone else.
    pub lottery: bool,
    /// For tests: the row of one person plus one, and the choices it does not have.
    pub barred: (usize, u64),
    /// In training only: how strong whims are. What takes many steps in a row is never found if every
    /// step is a new throw of the dice, but it is by whoever happens to like doing it for a while.
    /// They are drawn evenly over all choices.
    pub whims: f32,
}

/// Share of the time in which somebody has a whim, and the least and the most ticks that it lasts.
const FANCIES: f64 = 0.3;
const WHIM_LASTS: (i32, usize) = (40, 120);

/// Draws a new whim when the last one is over.
fn fancy(brain: &mut Brain, now: i32, strength: f32, dice: &mut Rng) {
    if now >= brain.whim_until {
        let kinds = PLAIN + JOBS;
        let what = if dice.unit() < FANCIES { dice.below(kinds) } else { kinds };
        brain.whim = if what < kinds { (what as u8, strength) } else { (REST, 0.0) };
        brain.whim_until = now + WHIM_LASTS.0 + dice.below(WHIM_LASTS.1) as i32;
    }
}

/// What i senses, with what it remembers of places, plants and people.
fn sense(world: &World, i: usize, brain: &mut Brain, mind: u32, kin: &Kin) {
    let mut s = std::mem::take(&mut brain.senses);
    world.sense(i, &mut s);
    if mind & PLACES_KNOWN == 0 {
        world.sense_places(i, &Notebook::default(), &mut brain.heading, &mut s);
    } else {
        world.sense_places(i, &brain.notebook, &mut brain.heading, &mut s);
        brain.notebook.spot_food(world, &s);
        if world.set.has(GROUPS) {
            brain.notebook.spot_strangers(world, &s);
        }
    }
    brain.notebook.read(world, &mut s, mind & TASTES != 0, mind & PLACES_KNOWN != 0);
    if *FAMILY > 0.0 {
        kin.feel(world, i, &mut s);
    }
    brain.senses = s;
}

/// For tests: choices that nobody has, a bit for each.
pub static SHUT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Which of all choices i has, going by what it senses.
fn offered(world: &World, i: usize, brain: &Brain) -> [bool; CHOICES] {
    let hands = world.possible(i);
    let shut = SHUT.load(std::sync::atomic::Ordering::Relaxed);
    std::array::from_fn(|c| match chosen(c) {
        _ if shut >> c & 1 == 1 => false,
        Choose::Plain(0) => true,
        Choose::Plain(c @ 1..=WAYS) => brain.senses.goals[c] >= 0,
        Choose::Plain(c) => hands[c + 8 - WAYS],
        Choose::Job(job, k) => {
            brain.senses.near.get(k).is_some_and(|n| n.can[(job - LAY) as usize])
        }
    })
}

#[derive(Clone)]
pub struct Population {
    pub world: World,
    pub brains: Vec<Option<Box<Brain>>>,
    pub customs: Customs,
    stock: Arc<Vec<Creature>>,
    /// What each does this tick. Set by `think`, carried out by `act`.
    pub actions: Vec<u8>,
    comfort: Vec<f64>,
    /// What the last tick brought each.
    pub rewards: Vec<f32>,
    /// Who decided on something in the last tick, instead of walking on.
    pub thought: Vec<bool>,
    /// Genes of children not yet born, by the row of the mother.
    unborn: Vec<Option<Genome>>,
    kin: Kin,
    /// Only for tests: what the last tick brought each one's own body, and the rows of the living.
    own: Vec<f32>,
    rows: std::collections::HashMap<i32, usize>,
    dice: Rng,
}

/// The rows of those parents of j who are alive.
fn parents(w: &World, j: usize) -> impl Iterator<Item = usize> + '_ {
    let a = &w.agents;
    let both = [(a.mother_row[j], a.mother[j]), (a.father_row[j], a.father[j])];
    let rows = both.into_iter().filter_map(|(row, uid)| Some((usize::try_from(row).ok()?, uid)));
    rows.filter(|&(p, uid)| a.uid[p] == uid && a.energy[p] > 0.0).map(|(p, _)| p)
}

impl Population {
    /// Founders are drawn from the stock. Without one they have random brains.
    pub fn new(set: Settings, seed: u64, stock: Vec<Creature>, customs: Customs) -> Self {
        let mut p = Population {
            world: World::new(set, seed),
            brains: vec![],
            customs,
            stock: Arc::new(stock),
            actions: vec![],
            comfort: vec![],
            rewards: vec![],
            thought: vec![],
            unborn: vec![],
            kin: Kin::default(),
            own: vec![],
            rows: Default::default(),
            dice: Rng::from_seed(seed ^ 0xB4A1_4D1C_E000),
        };
        p.make_room();
        p.land(0);
        p
    }

    /// About so many more people land, all in one place, with brains and bodies from this stock.
    /// They know each other and nobody else.
    pub fn more_land(&mut self, people: usize, from: Vec<Creature>) {
        let first = self.world.agents.len();
        self.world.land_families(people);
        self.world.introduce_from(first);
        self.make_room();
        let stock = std::mem::replace(&mut self.stock, Arc::new(from));
        self.land(first);
        self.stock = stock;
    }

    /// Gives everyone who has just landed, from this row on, a brain and the body that goes with it
    /// if there is one: from the stock, or from their parents if those came along.
    fn land(&mut self, first: usize) {
        self.kin.land(&self.world, first);
        let has_mother = |w: &World, i: usize| w.agents.mother_row[i] >= 0;
        for i in first..self.brains.len() {
            if self.customs.frozen || !has_mother(&self.world, i) {
                let brain = self.drawn_brain(i);
                self.begin(i, brain);
            }
        }
        for i in first..self.brains.len() {
            if self.brains[i].is_some() {
                continue;
            }
            let mother = self.world.agents.mother_row[i] as usize;
            let father = usize::try_from(self.world.agents.father_row[i]).unwrap_or(mother);
            let brain = self.child_of(mother, father).unwrap();
            let (hers, his) = (self.world.agents.genes[mother], self.world.agents.genes[father]);
            let genes = self.world.mix(&hers, &his);
            self.world.reshape(i, genes);
            self.begin(i, brain);
        }
    }

    fn drawn_brain(&mut self, i: usize) -> Genome {
        if self.stock.is_empty() {
            return random(&mut self.dice);
        }
        let c = self.stock[self.dice.below(self.stock.len())].clone();
        if let Some(body) = c.body {
            self.world.reshape(i, body);
        }
        self.world.agents.generation[i] += c.generation;
        c.brain
    }

    fn make_room(&mut self) {
        let n = self.world.agents.len();
        self.brains.resize_with(n, || None);
        self.unborn.resize_with(n, || None);
        self.actions.resize(n, REST);
        self.comfort.resize(n, 0.0);
        self.rewards.resize(n, 0.0);
        self.thought.resize(n, false);
    }

    fn begin(&mut self, i: usize, genome: Genome) {
        self.brains[i] = Some(Box::new(Brain::new(genome)));
        self.comfort[i] = self.world.comfort(i);
        self.rewards[i] = 0.0;
    }

    /// Everyone, and whoever is born from now on, goes on with this brain. What they remember and
    /// what they are doing stays.
    pub fn teach(&mut self, genome: &Genome) {
        self.stock = Arc::new(vec![Creature { brain: genome.clone(), body: None, generation: 0 }]);
        for brain in self.brains.iter_mut().flatten() {
            brain.genome.copy_from_slice(&genome[..]);
        }
    }

    /// From here on chance goes another way.
    pub fn stir(&mut self, seed: u64) {
        self.world.rng = Rng::from_seed(seed);
        self.dice = Rng::from_seed(seed ^ 0xB4A1_4D1C_E000);
    }

    fn child_of(&mut self, a: usize, b: usize) -> Option<Genome> {
        let (mother, father) = (self.brains[a].as_ref()?, self.brains[b].as_ref()?);
        let mut genome = cross(&mother.genome, &father.genome, &mut self.dice);
        mutate(&mut genome, self.customs.mutation, &mut self.dice);
        Some(genome)
    }

    /// Newborn i gets the genes of two of the living, whoever they are. Those who died in this tick
    /// may still have a brain, and don't count. False if nobody is left.
    fn draw_genes(&mut self, i: usize) -> bool {
        let lives =
            |&j: &usize| j != i && self.brains[j].is_some() && self.world.agents.energy[j] > 0.0;
        let living: Vec<usize> = (0..self.brains.len()).filter(lives).collect();
        if living.is_empty() {
            return false;
        }
        let (a, b) = (living[self.dice.below(living.len())], living[self.dice.below(living.len())]);
        let genes = self
            .world
            .mix(&self.world.agents.genes[a].clone(), &self.world.agents.genes[b].clone());
        self.world.reshape(i, genes);
        let genome = self.child_of(a, b).unwrap();
        self.begin(i, genome);
        true
    }

    pub fn tick(&mut self) {
        self.think();
        self.act();
    }

    /// Everyone does what they chose, and finds out what came of it.
    pub fn act(&mut self) {
        // Whoever dies this tick may be replaced in it by a child of two others, so keep their
        // brains until then.
        self.world.step(&self.actions);
        self.make_room();
        for i in (0..self.brains.len()).filter(|&i| self.brains[i].is_some()) {
            self.rewards[i] = self.world.reward(i, self.comfort[i]) as f32;
            self.comfort[i] = self.world.comfort(i);
        }
        if *FAMILY > 0.0 {
            // Conceiving is paid ahead to the parents alone.
            let ahead = |i: usize| if self.world.agents.conceived[i] > 0 && self.world.agents.died[i] == LIVING { KINSHIP as f32 } else { 0.0 };
            self.own = (0..self.brains.len()).map(|i| if self.brains[i].is_some() { self.rewards[i] - ahead(i) } else { 0.0 }).collect();
            self.rows.clear();
            let a = &self.world.agents;
            self.rows.extend((0..a.len()).filter(|&i| a.energy[i] > 0.0).map(|i| (a.uid[i], i)));
        }
        self.care();
        self.kinsfolk();
        self.births();
        for i in (0..self.brains.len()).filter(|&i| self.world.agents.born[i] > 0) {
            self.kin.descend(&self.world, i);
        }
        self.kin.forget_the_dead(&self.world);
        self.welcome();
        self.greet();
        self.look_back();
    }

    /// What happens to children matters to their parents.
    fn care(&mut self) {
        let a = &self.world.agents;
        for j in (0..a.len()).filter(|&j| self.brains[j].is_some() && a.age[j] < ADULT) {
            for p in parents(&self.world, j) {
                self.rewards[p] += KINSHIP as f32 * self.rewards[j];
            }
        }
    }

    /// Only for tests: how much the life of everyone related counts, next to one's own, on top of the
    /// share of genes in common. 0 is today: only children, until they are grown.
    fn kinsfolk(&mut self) {
        if *FAMILY <= 0.0 {
            return;
        }
        let a = &self.world.agents;
        // What each one's own body went through in this tick, without what befell its children.
        let own = |j: usize| match *LIVES {
            true => (a.died[j] != LIVING).then_some(-1.0),
            false => (self.own[j] != 0.0).then_some(self.own[j]),
        };
        let mut add = vec![0.0f32; self.rewards.len()];
        for j in (0..a.len()).filter(|&j| self.brains[j].is_some()) {
            let Some(r) = own(j) else { continue };
            for (i, weight) in self.kin.who_care(&self.world, j, &self.rows, *FAMILY) {
                // Children not yet grown count already.
                let child = a.mother[j] == a.uid[i] || a.father[j] == a.uid[i];
                if !(child && a.age[j] < ADULT) {
                    add[i] += weight * r;
                }
            }
        }
        self.rewards.iter_mut().zip(add).for_each(|(r, a)| *r += a);
    }

    /// A newborn's life is a gain for all its relatives, just as its death will be a loss.
    fn greet(&mut self) {
        if *FAMILY <= 0.0 {
            return;
        }
        let a = &self.world.agents;
        for j in (0..self.brains.len()).filter(|&j| a.born[j] > 0) {
            for (i, weight) in self.kin.who_care(&self.world, j, &self.rows, *FAMILY) {
                if a.mother[j] != a.uid[i] && a.father[j] != a.uid[i] {
                    let well = if *LIVES { 0.0 } else { self.comfort[j] };
                    self.rewards[i] += weight * (1.0 + well) as f32;
                }
            }
        }
    }

    /// For the judge of a training: how many relatives everyone has, by how much they count, how well
    /// they are together, and how badly off the worst is.
    pub fn family(&self) -> Vec<[f32; 3]> {
        let mut all = vec![[0.0f32; 3]; self.brains.len()];
        if *FAMILY <= 0.0 {
            return all;
        }
        let a = &self.world.agents;
        for j in (0..a.len()).filter(|&j| a.energy[j] > 0.0) {
            let well = self.world.comfort(j) as f32;
            for (i, weight) in self.kin.who_care(&self.world, j, &self.rows, *FAMILY) {
                let t = &mut all[i];
                *t = [t[0] + weight / 2.0, t[1] + weight * well / 2.0, t[2].max(1.0 - well)];
            }
        }
        all
    }

    /// Whoever is born brings its parents all the wellbeing it has, just as it takes that away when
    /// it dies. Otherwise a child that dies young would leave them worse off than if it had never
    /// lived, and in hard times nobody would want any.
    fn welcome(&mut self) {
        for i in (0..self.brains.len()).filter(|&i| self.world.agents.born[i] > 0) {
            for p in parents(&self.world, i) {
                self.rewards[p] += (KINSHIP * self.comfort[i]) as f32;
            }
        }
    }

    /// Senses for a brain that does not act on them. Looking makes nobody remember anything, so an
    /// island goes on as if nobody had asked.
    pub fn senses(&mut self, i: usize) -> Option<&Brain> {
        let Population { world, brains, customs, kin, .. } = self;
        let brain = brains[i].as_mut()?;
        let was = (brain.heading, brain.notebook.clone());
        sense(world, i, brain, customs.mind, kin);
        (brain.heading, brain.notebook) = was;
        Some(brain)
    }

    /// The odds of each choice if i had to decide in a world that differs from its own, with its own
    /// brain or with that of somebody who remembers nothing. Nothing comes of it.
    pub fn leaning(&self, world: &World, i: usize, other: Option<&Genome>) -> [f32; CHOICES] {
        let Some(mut brain) = self.brains[i].clone() else { return [0.0; CHOICES] };
        if let Some(genome) = other {
            (brain.genome, brain.memory) = (genome.clone(), [0.0; MEMORY]);
        }
        sense(world, i, &mut brain, self.customs.mind, &self.kin);
        network::think(
            &brain.genome,
            &Packed::new(&brain.senses),
            &brain.memory,
            &mut brain.thought,
        );
        network::odds(&brain.thought.logits, &offered(world, i, &brain))
    }

    /// For tests: whatever was done to i from outside is not a reward. Its children's bodies as well.
    pub fn settle_comfort(&mut self, i: usize) {
        self.comfort[i] = self.world.comfort(i);
        let uid = self.world.agents.uid[i];
        for j in 0..self.brains.len() { if self.brains[j].is_some() && (self.world.agents.mother[j] == uid || self.world.agents.father[j] == uid) { self.comfort[j] = self.world.comfort(j); } }
    }

    /// What i would be told, remember and could choose from in a world that differs from its own.
    pub fn posed(&self, world: &World, i: usize) -> Option<(Packed, [f32; MEMORY], [bool; CHOICES])> {
        let mut brain = self.brains[i].clone()?;
        sense(world, i, &mut brain, self.customs.mind, &self.kin);
        Some((Packed::new(&brain.senses), brain.memory, offered(world, i, &brain)))
    }

    /// What a judge would be told of i in a world that differs from its own.
    pub fn viewed(&self, world: &World, i: usize) -> Option<Vec<(u16, f32)>> {
        let mut brain = self.brains[i].clone()?;
        sense(world, i, &mut brain, self.customs.mind, &self.kin);
        let truth = crate::training::truth::tell(world)[i];
        Some(crate::training::critic::view(&brain.senses, &brain.memory, &truth))
    }

    /// Everyone who is not in the middle of something decides what to do. `thought` says who did.
    pub fn think(&mut self) {
        let Population { world, brains, actions, customs, dice, thought, kin, .. } = self;
        for (i, slot) in brains.iter_mut().enumerate() {
            thought[i] = false;
            let Some(brain) = slot else { continue };
            if world.agents.energy[i] <= 0.0 {
                continue;
            }
            if world.agents.asleep[i] > 0 {
                (actions[i], brain.busy) = (SLEEP, 0);
                continue;
            }
            if let Some(act) = carry_on(world, i, brain, actions[i]) {
                actions[i] = act;
                continue;
            }
            sense(world, i, brain, customs.mind, kin);
            let mut can = offered(world, i, brain);
            if customs.barred.0 == i + 1 {
                can.iter_mut().enumerate().for_each(|(c, v)| *v &= customs.barred.1 >> c & 1 == 0);
            }
            if customs.whims > 0.0 {
                fancy(brain, world.tick, customs.whims, dice);
            }
            let choice = brain.decide(&can, customs.mind, dice) as usize;
            actions[i] = set_out(world, i, brain, choice);
            thought[i] = true;
        }
    }

    fn births(&mut self) {
        for i in 0..self.brains.len() {
            let (born, conceived) = (self.world.agents.born[i], self.world.agents.conceived[i]);
            if born == 0 && conceived > 0 {
                self.unborn[i] = self.child_of(i, conceived as usize - 1);
            }
        }
        for i in 0..self.brains.len() {
            let born = self.world.agents.born[i];
            if born == 0 {
                if self.world.agents.energy[i] <= 0.0 {
                    self.brains[i] = None;
                }
                continue;
            }
            if self.customs.frozen {
                let brain = self.stock[self.dice.below(self.stock.len())].brain.clone();
                self.begin(i, brain);
                continue;
            }
            if self.customs.lottery && self.draw_genes(i) {
                continue;
            }
            let genome = self.unborn[born as usize - 1].take();
            let genome = genome.unwrap_or_else(|| random(&mut self.dice));
            self.begin(i, genome);
        }
    }

    /// Everyone notes what happened to them.
    fn look_back(&mut self) {
        for i in 0..self.brains.len() {
            if let Some(brain) = &mut self.brains[i] {
                brain.notebook.write(&self.world, i);
            }
        }
    }

    pub fn creatures(&self) -> Vec<Creature> {
        let creature = |(i, b): (usize, &Option<Box<Brain>>)| {
            let a = &self.world.agents;
            b.as_ref().map(|b| Creature {
                brain: b.genome.clone(),
                body: Some(a.genes[i]),
                generation: a.generation[i],
            })
        };
        self.brains.iter().enumerate().filter_map(creature).collect()
    }
}
