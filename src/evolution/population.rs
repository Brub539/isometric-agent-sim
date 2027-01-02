//! One island and the brains of everyone on it.

use std::sync::Arc;

use super::kin::{Kin, Rows};
use crate::agent::comfort::KINSHIP;
use crate::brain::genome::{cross, mutate, random, Genome, Mutation, MEMORY};
use crate::brain::network;
use crate::brain::notebook::Notebook;
use crate::brain::packed::Packed;
use crate::brain::{lean, Bent, Brain, HOURS, PLACES_KNOWN, TASTES, WHOLE};
use crate::goals::Do;
use crate::agent::senses::Senses;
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

#[derive(Clone, Copy)]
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
}

/// People with a whole mind, whose children take after them.
impl Default for Customs {
    fn default() -> Self {
        Customs { mind: WHOLE, mutation: Mutation::default(), frozen: false, lottery: false, barred: (0, 0) }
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
    world.sense_village(i, world.tile(i), &mut s);
    world.sense_boats(i, &brain.notebook, &mut s);
    world.sense_mines(i, world.tile(i), &mut s);
    if mind & HOURS == 0 {
        s.me[S_HOUR..=S_UNTIL_LIGHT].fill(0.0);
    }
    world.sense_goal(i, world.tile(i), world.agents.goal_why[i], &mut s);
    kin.feel(world, i, &mut s);
    brain.senses = s;
}

/// What i is given to by nature, and how much it minds the way.
fn bent(world: &World, i: usize) -> Bent {
    std::array::from_fn(|k| match k {
        SORTS => world.minds_way as f32,
        k if k > SORTS => (world.minds_way * world.way_for_wood(i)) as f32,
        k => (BENT * world.agents.bent[i][k]) as f32,
    })
}

/// Sets out for what i has chosen.
fn take_up(world: &mut World, i: usize, senses: &Senses, choice: usize) {
    let (goal, q) = match chosen(choice) {
        Choose::GoOn => return,
        Choose::Ground(goal, k) => return world.begin_goal(i, goal, senses.near[k].tile as usize, None),
        Choose::Offer(k) => {
            // Somebody else may have been quicker by a blink.
            if !world.take_job(i, senses.work[k].job as usize) {
                world.begin_goal(i, IDLE, world.tile(i), None);
            }
            return;
        }
        Choose::Goal(JOIN, q) => return world.join_in(i, senses.who[q] as usize),
        Choose::Goal(goal, q) => (goal, q),
    };
    let here = world.tile(i);
    let at = if q == 0 { here } else { senses.goals[q] as usize };
    let row = |r: i32| usize::try_from(r).ok();
    let who = match goal {
        FEED | VISIT => row(senses.who[q]),
        ATTACK if q == 0 => world.enemy(i).map(|e| e.0),
        ATTACK => row(senses.who[q]),
        COURT => row(world.agents.mate[i]),
        CHASE if q == 0 => world.wild_neighbour(i),
        CHASE | BRING_ANIMAL => row(senses.prey),
        _ => None,
    };
    world.begin_goal(i, goal, at, who);
    if goal == MINE {
        world.agents.seam[i] = senses.seam;
    }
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
    /// The row of everyone alive.
    rows: Rows,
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
            brain.genome = genome.clone();
        }
    }

    /// Lets go of what is worked out anew when it is needed: the ways that were looked up, and the last thoughts. An
    /// island is kept smaller that way, and lives on as it would have.
    pub fn tidy(&mut self) {
        self.world = self.world.clone(); // a copy knows no ways yet
        self.brains.iter_mut().flatten().for_each(|brain| brain.forget_thoughts());
    }

    /// Those of whom that is true have brains that never learned anything, each one of its own. For whoever wants to
    /// see beside each other how people live before and after a training.
    pub fn unlearn(&mut self, who: impl Fn(&World, usize) -> bool) {
        for i in 0..self.brains.len() {
            if self.brains[i].is_some() && who(&self.world, i) {
                self.brains[i] = Some(Box::new(Brain::new(random(&mut self.dice))));
            }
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
        self.rows.note(&self.world);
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

    /// The death of relatives is a loss, by how near of kin they are. How well they are doesn't count:
    /// then everybody would want few of them.
    fn kinsfolk(&mut self) {
        let a = &self.world.agents;
        let mut add = vec![0.0f32; self.rewards.len()];
        for j in (0..a.len()).filter(|&j| self.brains[j].is_some() && a.died[j] != LIVING) {
            for (i, weight) in self.kin.who_care(&self.world, j, &self.rows) {
                // Children not yet grown count already.
                let child = a.mother[j] == a.uid[i] || a.father[j] == a.uid[i];
                if !(child && a.age[j] < ADULT) {
                    add[i] -= weight;
                }
            }
        }
        self.rewards.iter_mut().zip(add).for_each(|(r, a)| *r += a);
    }

    /// A newborn's life is a gain for all its relatives, just as its death will be a loss.
    fn greet(&mut self) {
        let a = &self.world.agents;
        for j in (0..self.brains.len()).filter(|&j| a.born[j] > 0) {
            for (i, weight) in self.kin.who_care(&self.world, j, &self.rows) {
                if a.mother[j] != a.uid[i] && a.father[j] != a.uid[i] {
                    self.rewards[i] += weight;
                }
            }
        }
    }

    /// For the judge of a training: how many relatives i has, by how much they count, how well they are
    /// together, and how badly off the worst is.
    pub fn family_of(&self, i: usize, them: &mut Vec<(usize, f32)>) -> [f32; 3] {
        self.kin.cares_for(&self.world, i, &self.rows, them);
        them.iter().fold([0.0f32; 3], |t, &(j, weight)| {
            let well = self.world.comfort(j) as f32;
            [t[0] + weight / 2.0, t[1] + weight * well / 2.0, t[2].max(1.0 - well)]
        })
    }

    /// The same for everyone.
    pub fn family(&self) -> Vec<[f32; 3]> {
        let mut them = vec![];
        (0..self.brains.len()).map(|i| self.family_of(i, &mut them)).collect()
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
        let told = Packed::new(&brain.senses);
        network::think(
            &brain.genome,
            &told,
            &brain.memory,
            &mut brain.thought,
        );
        lean(&mut brain.thought.logits, &bent(world, i), &told);
        network::odds(&brain.thought.logits, &world.on_offer(i, &brain.senses))
    }

    /// What a judge would be told of i in a world that differs from its own.
    pub fn viewed(&self, world: &World, i: usize) -> Option<Vec<(u16, f32)>> {
        let mut brain = self.brains[i].clone()?;
        sense(world, i, &mut brain, self.customs.mind, &self.kin);
        let truth = crate::training::truth::tell(world, |j| j == i)[i];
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
                actions[i] = SLEEP;
                continue;
            }
            if world.agents.carried[i] {
                actions[i] = REST;
                continue;
            }
            // What comes next is up to the body, as long as nothing comes up.
            let why = world.stirred(i).or_else(|| match world.pursue(i) {
                Do::Act(act) => {
                    actions[i] = act;
                    None
                }
                Do::Done => {
                    world.has_finished(i);
                    Some(DONE)
                }
                Do::Stuck => {
                    world.fails(i);
                    Some(STUCK)
                }
            });
            let Some(why) = why else { continue };
            // Children come before whoever calls for help, and before one's own work.
            if world.sees_to_children(i, why) {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            // Whoever is asked to do something does it, unless something worse has come up: see world/calls.rs.
            if world.is_hailed(i) && world.answers(i, why) {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            // Whoever sees a piece of work through goes back to it by itself, see world/chores.rs.
            if why == STUCK {
                world.work_fails(i);
            }
            // Whoever keeps hours has its meal when it is time for it: see goals/hours.rs.
            if world.takes_its_break(i, why) || world.is_home_by_dark(i, why, false) || world.serves_others(i, why) {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            if matches!(why, DONE | STUCK | RESTLESS) && world.agents.job[i] < 0 && (world.brings_in_grain(i) || world.goes_on_with(i)) {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            if matches!(why, DONE | STUCK | IN_NEED | NEW_HOUR | RESTLESS) && world.agents.job[i] < 0 && world.goes_to_table(i)
                || why != DONE && why != STUCK && world.agents.job[i] < 0 && world.sees_it_through(i, why)
            {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            if matches!(why, DONE | STUCK) {
                let job = world.job_of(i).filter(|_| why == DONE);
                world.job_ends(i, why == DONE);
                let goes_on = match job {
                    Some(k) => world.next_in_shift(i, k),
                    None => why == DONE && world.back_to_work(i),
                };
                let goes_on = goes_on || world.agents.job[i] < 0 && (world.does_its_duty(i) || world.sees_it_through(i, why));
                if goes_on {
                    world.settle_mind(i, why);
                    actions[i] = match world.pursue(i) {
                        Do::Act(act) => act,
                        _ => REST,
                    };
                    continue;
                }
            }
            if why == IN_NEED && world.sees_to_itself(i) {
                world.settle_mind(i, why);
                actions[i] = match world.pursue(i) {
                    Do::Act(act) => act,
                    _ => REST,
                };
                continue;
            }
            world.settle_mind(i, why);
            sense(world, i, brain, customs.mind, kin);
            let mut can = world.on_offer(i, &brain.senses);
            if customs.barred.0 == i + 1 {
                can.iter_mut().enumerate().for_each(|(c, v)| *v &= customs.barred.1.checked_shr(c as u32).unwrap_or(0) & 1 == 0);
            }
            let choice = brain.decide(&can, customs.mind, bent(world, i), dice) as usize;
            take_up(world, i, &brain.senses, choice);
            world.sets_mind_on(i);
            world.is_paid_for_it(i);
            let _ = world.goes_to_work(i) || world.turns_to_duty(i) || world.is_home_by_dark(i, why, true);
            thought[i] = true;
            actions[i] = match world.pursue(i) {
                Do::Act(act) => act,
                Do::Done => REST,
                Do::Stuck => {
                    world.fails(i);
                    REST
                }
            };
        }
    }

    /// Somebody from outside tells i to do this, wherever that is. See `World::order`.
    pub fn order(&mut self, i: usize, goal: u8, at: usize, who: Option<usize>) {
        self.world.order(i, goal, at, who);
    }

    fn births(&mut self) {
        for i in 0..self.brains.len() {
            let (born, conceived) = (self.world.agents.born[i], self.world.agents.conceived[i]);
            // Where evolution stands still a child gets its brain from the stock.
            if born == 0 && conceived > 0 && !self.customs.frozen {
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

    /// Those who talked know of the places that the other knows of.
    fn tell_places(&mut self) {
        if self.customs.mind & PLACES_KNOWN == 0 {
            return;
        }
        for &(i, j) in &self.world.talks {
            let news = |k: u32| self.brains[k as usize].as_ref().map(|b| b.notebook.news(self.world.tick));
            let (Some(one), Some(other)) = (news(i), news(j)) else { continue };
            for (k, told) in [(i, other), (j, one)] {
                if let Some(brain) = &mut self.brains[k as usize] {
                    brain.notebook.hear(told);
                }
            }
        }
    }

    /// Everyone notes what happened to them.
    fn look_back(&mut self) {
        self.tell_places();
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
