//! What people set out to do is carried out by the body, breaks when something comes up, and stays in the world.

use isosim_engine::constants::*;
use isosim_engine::goals::{Do, JobEnd};
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

const ALL: u32 = (1 << PARTS.len()) - 1;

/// A spring morning on an island where people have homes, and some grown people who live in one.
fn morning(seed: u64) -> (World, Vec<usize>) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: ALL }, seed);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 60;
    w.look_around();
    let some = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT && w.agents.home[i] >= 0).collect();
    (w, some)
}

fn well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    a.energy[i] = a.energy[i].max(0.6 * a.cap[i]);
    a.water[i] = a.water[i].max(50.0);
}

/// i does nothing else until it is done, or not. The ticks it took.
fn told(w: &mut World, i: usize, goal: u8, most: i32) -> Option<i32> {
    let (at, who) = w.place_for(i, goal)?;
    w.order(i, goal, at, who);
    for t in 0..most {
        well(w, i);
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => return Some(t),
            Do::Stuck => return None,
        }
        w.step(&acts);
    }
    None
}

/// Of some people on a few islands, the share that gets it done.
fn share(goal: u8, before: fn(&mut World, usize), there: fn(&World, usize) -> bool) -> f64 {
    let (mut done, mut all) = (0, 0);
    for seed in 40..44 {
        let (w, some) = morning(seed);
        for &i in some.iter().step_by(6) {
            let mut w = w.clone();
            before(&mut w, i);
            all += 1;
            if told(&mut w, i, goal, 600).is_some() {
                assert!(there(&w, i), "{} is said to be done and is not there", GOAL_KINDS[goal as usize].0);
                done += 1;
            }
        }
    }
    done as f64 / all as f64
}

#[test]
fn whoever_is_told_to_make_a_barrel_or_an_iron_edge_mostly_gets_there_from_nothing() {
    let bare = |w: &mut World, i: usize| {
        let a = &mut w.agents;
        (a.load[i], a.held[i], a.held_look[i], a.iron[i], a.tool[i]) = (0.0, 0.0, -1, 0.0, 0.0);
        let h = w.home_on(w.agents.home[i] as usize).unwrap();
        w.homes.strength[h] = SOUND_HUT;
        (w.homes.barrels[h], w.homes.wood[h]) = (0.0, 0.0);
    };
    let barrels = |w: &World, i: usize| w.homes.barrels[w.home_on(w.agents.home[i] as usize).unwrap()] > 0.9;
    let barrel = share(COOPER, bare, barrels);
    assert!(barrel > 0.6, "barrels {barrel}");
    let iron = share(SMITH, bare, |w, i| w.agents.iron[i] > 0.0);
    assert!(iron > 0.4, "iron {iron}");
}

#[test]
fn a_load_that_is_put_down_lies_there_and_somebody_else_takes_it_up() {
    let (mut w, some) = morning(41);
    let (i, j) = (some[0], some[1]);
    let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && !w.map.wood_at(t)).unwrap();
    for k in [i, j] {
        (w.agents.x[k], w.agents.y[k]) = w.map.grid.centre(t);
        (w.agents.load[k], w.agents.held[k], w.agents.pail[k]) = (0.0, 0.0, 0.0);
    }
    (w.agents.load[i], w.agents.rock[i]) = (1.0, false);
    let mut acts = vec![REST; w.agents.len()];
    acts[i] = PUT_DOWN;
    w.step(&acts);
    assert_eq!(w.agents.load[i], 0.0);
    assert!(w.tiles.heap_wood[t] > 0.95);
    (acts[i], acts[j]) = (REST, HEW);
    w.step(&acts);
    assert!(w.agents.load[j] > 0.95 && w.tiles.heap_wood[t] < 0.05);
}

#[test]
fn hunger_makes_one_look_up_and_who_was_told_goes_on() {
    let (mut w, some) = morning(42);
    let i = some[0];
    well(&mut w, i);
    let t = w.tile(i);
    w.begin_goal(i, TOOL, t, None);
    w.settle_mind(i, DONE);
    assert_eq!(w.stirred(i), None, "nothing has changed");
    w.agents.energy[i] = 0.3 * w.agents.cap[i];
    w.agents.broth[i] = 0.0;
    assert_eq!(w.stirred(i), Some(IN_NEED));
    w.order(i, TOOL, t, None);
    assert_eq!(w.stirred(i), None, "it was told to");
    w.agents.energy[i] = 0.05 * w.agents.cap[i];
    assert_eq!(w.stirred(i), Some(IN_NEED), "but not to die for it");
}

#[test]
fn whoever_posts_a_job_hears_how_it_ends() {
    let (mut w, some) = morning(43);
    let i = some[0];
    let t = w.tile(i);
    w.begin_job(i, 7, TOOL, t, None);
    w.job_ends(i, true);
    assert_eq!(w.job_ends, [JobEnd { job: 7, who: i, uid: w.agents.uid[i], done: true }]);
    w.job_ends.clear();
    w.begin_job(i, 8, TOOL, t, None);
    w.begin_goal(i, WATER, t, None);
    assert!(w.job_ends.len() == 1 && !w.job_ends[0].done, "left for something else");
}

#[test]
fn practice_makes_quick_and_is_forgotten() {
    let (mut w, some) = morning(40);
    let i = some[0];
    w.agents.practice[i] = [0.0; TRADES];
    let slow = w.pace_at(i, WOODWORK);
    w.agents.practice[i][WOODWORK] = 1.0;
    let quick = w.pace_at(i, WOODWORK);
    assert!(quick > 1.5 * slow, "{quick} and {slow}");
    let rest = vec![REST; w.agents.len()];
    for _ in 0..400 {
        well(&mut w, i);
        w.step(&rest);
    }
    assert!(w.agents.practice[i][WOODWORK] < 0.98);
}
