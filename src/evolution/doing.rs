//! What a choice sets going, and how long it goes on before a brain is asked again. It never decides
//! what to do: only how the legs get there, and when there is a reason to think again.

use crate::agent::places::{ANIMAL, CHILD_AT, FAMILY, MEET};
use crate::brain::Brain;
use crate::settings::*;
use crate::simulation::World;

/// Ticks for which one goes on with what was chosen before thinking again, be it a walk, a meal or
/// a rest.
const STINT: u8 = 8;
/// The same for a walk to a place, or until one is there, and for work on something that takes a while.
const WALK: u8 = 24;
/// Ticks for which one runs after an animal in sight: prey is faster, but tires sooner.
const CHASE: u8 = 40;
/// Ticks for which one goes on building: about what a hut takes. It ends when there is no more to do.
const WALLS_UP: u8 = 40;
/// What is done once and then thought about again.
const BRIEF: [u8; 6] = [BREAK, GIVE, HIT, HUNT, KINDLE, WOO];

/// The next tick of what i has begun, or None when it is done or there is a reason to think again:
/// pain, a wall, having arrived or having enough.
pub(super) fn carry_on(world: &mut World, i: usize, brain: &mut Brain, act: u8) -> Option<u8> {
    if brain.busy == 0 || !undisturbed(world, i) {
        return None;
    }
    let next = match (usize::try_from(brain.prey), usize::try_from(brain.goal)) {
        (Ok(prey), _) => world.quarry(i, prey).and_then(|goal| world.step_towards(i, goal)),
        (_, Ok(goal)) if brain.job != REST => world.go_on_with(i, goal, brain.job),
        (_, Ok(goal)) => world.step_towards(i, goal),
        _ if act == BUILD && world.has_built(i) => None,
        _ => Some(act).filter(|&act| world.can(i, act)),
    };
    brain.busy -= next.is_some() as u8;
    next
}

fn undisturbed(world: &World, i: usize) -> bool {
    let a = &world.agents;
    !a.blocked[i] && a.hurt[i] <= a.felt[i] + 1e-3 && !a.carried[i]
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
            (world.go_on_with(i, goal, job).unwrap_or(REST), goal as i32)
        }
    };
    (brain.goal, brain.prey) = (goal, -1);
    match choice {
        FAMILY | MEET | CHILD_AT => {
            world.agents.meets[i] = world.agents.uid[brain.senses.who[choice] as usize]
        }
        ANIMAL => {
            brain.prey = brain.senses.prey;
            world.agents.stalks[i] = world.animals.uid[brain.prey as usize];
        }
        _ => {}
    }
    brain.busy = lasts(world, i, brain, act) - 1;
    act
}

/// Ticks for which one goes on with it at most.
fn lasts(world: &World, i: usize, brain: &Brain, act: u8) -> u8 {
    match act {
        _ if BRIEF.contains(&act) && !world.aims(i, act) => 1,
        // Whatever is put down lies there after one tick.
        LAY_BY if world.home_on(world.tile(i)).is_none() => 1,
        _ if brain.prey >= 0 => CHASE,
        _ if brain.job != REST => JOB,
        HEW | DIG => HAUL,
        BUILD => WALLS_UP,
        MAKE => WALK,
        _ if brain.goal >= 0 => WALK,
        _ => STINT,
    }
}
