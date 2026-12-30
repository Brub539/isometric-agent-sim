//! What a choice sets going, and how long it goes on before a brain is asked again. It never decides
//! what to do: only how the legs get there, and when there is a reason to think again.

use crate::agent::places::{ANIMAL, FAMILY, MEET};
use crate::brain::Brain;
use crate::settings::*;
use crate::simulation::World;

/// Ticks for which one goes on with what was chosen before thinking again, be it a walk, a meal or
/// a rest.
const STINT: u8 = 8;
/// Ticks for which one runs after an animal in sight: prey is faster, but tires sooner.
const CHASE: u8 = 40;
/// Ticks for which one goes on building: about what a hut takes. It ends when there is no more to do.
const WALLS_UP: u8 = 40;
/// The largest wound at once, and the share of what it has left that all wounds together may take,
/// for which nobody stops to think in the middle of a hunt: a few kicks, but no teeth.
const KICKED: f64 = 0.1;
const BEARS: f64 = 0.2;
/// What is done once and then thought about again. A hunt is gone on with, unless weapons are
/// switched off.
const BRIEF: [u8; 6] = [BREAK, GIVE, HIT, HUNT, KINDLE, WOO];

/// The next tick of what i has begun, or None when it is done or there is a reason to think again:
/// pain, a wall, having arrived or having enough.
pub(super) fn carry_on(world: &mut World, i: usize, brain: &mut Brain, act: u8) -> Option<u8> {
    if brain.busy == 0 || !undisturbed(world, i, brain) {
        return None;
    }
    let next = match (usize::try_from(brain.prey), usize::try_from(brain.goal)) {
        (Ok(prey), _) if brain.job == HUNT => world.hunt_on(i, prey),
        (Ok(prey), _) => world.quarry(i, prey).and_then(|goal| world.step_towards(i, goal)),
        (_, Ok(goal)) if brain.job != REST => world.go_on_with(i, goal),
        (_, Ok(goal)) => world.step_towards(i, goal),
        _ if act == BUILD && world.has_built(i) => None,
        _ => Some(act).filter(|&act| world.can(i, act)),
    };
    brain.busy -= next.is_some() as u8;
    next
}

/// In the middle of a hunt a stranger, a hunter or too many kicks disturb as well, but one kick
/// doesn't.
fn undisturbed(world: &World, i: usize, brain: &Brain) -> bool {
    let a = &world.agents;
    let hunts = brain.job == HUNT;
    let bears = if hunts { KICKED } else { 1e-3 };
    if a.blocked[i] || a.carried[i] || a.hurt[i] - a.felt[i] > bears {
        return false;
    }
    let (before, about) = brain.began;
    !hunts || a.hurt[i] - before <= BEARS * (1.0 - before) && world.dangers_near(i) <= about
}

/// Begins what i has chosen. Returns what it does in this tick.
pub(super) fn set_out(world: &mut World, i: usize, brain: &mut Brain, choice: usize) -> u8 {
    brain.job = REST;
    let (act, goal) = match chosen(choice) {
        Choose::Plain(0) => (REST, -1),
        Choose::Plain(c @ 1..=WAYS) => {
            let goal = brain.senses.goals[c];
            (world.step_towards(i, goal as usize).unwrap_or(REST), goal)
        }
        Choose::Plain(c) => ((c + 8 - WAYS) as u8, -1),
        Choose::Job(job, k) => {
            let goal = brain.senses.near[k].tile as usize;
            brain.job = job;
            (world.go_on_with(i, goal).unwrap_or(REST), goal as i32)
        }
    };
    (brain.goal, brain.prey) = (goal, -1);
    match choice {
        FAMILY | MEET => {
            world.agents.meets[i] = world.agents.uid[brain.senses.who[choice] as usize]
        }
        ANIMAL => goes_after(world, i, brain, brain.senses.prey as usize),
        _ if act == HUNT && world.set.has(WEAPONS) => {
            if let Some((a, _)) = world.game(i) {
                goes_after(world, i, brain, a);
                brain.job = HUNT;
                brain.began = (world.agents.hurt[i], world.dangers_near(i));
            }
        }
        _ => {}
    }
    brain.busy = lasts(world, i, brain, act) - 1;
    act
}

fn goes_after(world: &mut World, i: usize, brain: &mut Brain, a: usize) {
    brain.prey = a as i32;
    world.agents.stalks[i] = world.animals.uid[a];
}

/// Ticks for which one goes on with it at most.
fn lasts(world: &World, i: usize, brain: &Brain, act: u8) -> u8 {
    match act {
        _ if BRIEF.contains(&act) && brain.job != HUNT && !world.aims(i, act) => 1,
        // Whatever is put down lies there after one tick.
        LAY_BY if world.home_on(world.tile(i)).is_none() => 1,
        _ if brain.prey >= 0 => CHASE,
        _ if brain.job != REST => JOB,
        HEW => HAUL,
        BUILD => WALLS_UP,
        _ => STINT,
    }
}
