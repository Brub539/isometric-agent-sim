//! What is promised about work that is seen through, grain that is kept for winter, and food at the door of a full store.

use super::cores::place;
use super::owners::{a_well, FOOD};
use isosim_engine::agent::hands::{Food, Source};
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::world::goods::Spot;
use isosim_engine::simulation::World;
use isosim_engine::world::chores::Left;
use isosim_engine::world::plants::Seed;

const GRAIN: Food = Food { look: 0, amount: 2.0, toxin: 0.0, bitter: 0.0, dry: 1.0, foul: 0.0 };

/// A village in the days of the harvest, with a field of ripe grain beside the store. Returns the store, the village and the field.
fn harvest() -> (World, usize, usize, usize) {
    let (mut w, t, v) = place();
    (w.harvests, w.sends_carriers, w.keeps_grain, w.has_chores, w.has_heirs) = (true, true, true, true, true);
    w.tick = (RIPE_FROM * YEAR as f64) as i32 / DAY * DAY + DAY / 2;
    assert!(w.is_ripe() && w.light() > 0.5);
    let (x, y) = w.map.grid.place(t);
    let free = |&n: &usize| w.map.kind[n] == GRASS && w.home_on(n).is_none();
    let near = (-5..=5).flat_map(|b: i32| (-5..=5).map(move |a: i32| (a, b))).filter(|(a, b)| a.abs() + b.abs() > 3);
    let n = near.filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).find(|n| free(n) && w.tiles.plant_at[*n] < 0).unwrap();
    w.sprout(n, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 1.0, -1);
    let f = w.tiles.plant_at[n] as usize;
    (w.plants.biomass[f], w.plants.care[f], w.tiles.tilled[n], w.plants.grain[f]) = (1.0, 1.0, 1.0, 10.0);
    w.look_around();
    for i in 0..3 {
        w.agents.age[i] = 2 * ADULT;
        a_well(&mut w, i);
        w.agents.ready[i] = false; // for once nobody has somebody else in mind
    }
    (w, t, v, n)
}

fn sets_out(w: &mut World, i: usize, goal: u8, at: usize) {
    w.begin_goal(i, goal, at, None);
    w.sets_mind_on(i);
}

#[test]
fn whoever_cuts_grain_goes_on_by_itself_until_it_is_under_a_roof() {
    let (mut w, _, _, n) = harvest();
    sets_out(&mut w, 0, GATHER, n);
    assert_eq!((w.agents.chore[0], w.agents.chore_at[0]), (TEND as i32, n as i32));
    // After a meal it goes back without a thought.
    w.begin_goal(0, MEAL, n, None);
    assert!(w.sees_it_through(0, DONE));
    assert_eq!((w.agents.goal[0], w.agents.goal_at[0]), (GATHER, n as i32));
    // Not when it is called, ill, or too hungry for work.
    assert!(!w.sees_it_through(0, CALLED));
    w.agents.sick[0] = 100;
    assert!(!w.sees_it_through(0, DONE));
    w.agents.sick[0] = 0;
    w.agents.energy[0] = 0.3 * w.agents.cap[0];
    assert!(!w.sees_it_through(0, DONE));
}

#[test]
fn work_that_somebody_left_is_taken_over_by_those_it_lives_with() {
    let (mut w, _, v, n) = harvest();
    sets_out(&mut w, 0, GATHER, n);
    w.agents.sick[0] = 100;
    w.run_chores();
    assert_eq!(w.agents.chore[0], -1);
    assert_eq!(w.left_work, vec![Left { goal: TEND, tile: n as u32, house: w.agents.house[0], village: v as i32, tick: w.tick }]);
    assert!(w.sees_it_through(1, DONE));
    assert_eq!((w.agents.chore[1], w.agents.goal[1]), (TEND as i32, GATHER));
    assert!(w.left_work.is_empty(), "one of them is enough");
    assert!(!w.sees_it_through(2, DONE));
}

#[test]
fn work_that_never_comes_to_anything_is_given_up() {
    let (mut w, _, _, n) = harvest();
    sets_out(&mut w, 0, GATHER, n);
    for _ in 0..GIVES_UP_AFTER {
        assert!(w.agents.chore[0] >= 0);
        w.work_fails(0);
    }
    assert_eq!(w.agents.chore[0], -1);
}

#[test]
fn who_gathers_cuts_ears_and_who_can_wait_eats_no_grain_it_carries() {
    let (mut w, _, _, n) = harvest();
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(n);
    let f = w.tiles.plant_at[n] as usize;
    let leaves = w.leaves(f);
    w.take(0, n);
    assert!(w.agents.held[0] > 0.0 && w.agents.held_dry[0] == 1.0);
    assert_eq!(w.leaves(f), leaves);
    assert!(!w.may_eat_held(0));
    w.agents.energy[0] = 0.4 * w.agents.cap[0];
    w.agents.broth[0] = 0.0;
    assert!(w.may_eat_held(0));
    assert!(matches!(w.edible(0, n), Some((Source::Plant(_), _))));
}

#[test]
fn in_spring_what_is_left_of_the_grain_may_be_eaten() {
    let (mut w, _, _, _) = harvest();
    w.hold(0, GRAIN);
    assert!(!w.may_eat_held(0));
    w.tick = YEAR + DAY / 2;
    assert!(w.may_eat_held(0));
}

/// Four fit into a store. Whoever comes as the fifth and may eat there is handed its food at the door, and can hand in what it brings.
#[test]
fn nobody_starves_at_the_door_of_a_full_store() {
    let (mut w, t, _, _) = harvest();
    w.limits[IN_STORE] = 1;
    w.lay(t, Food { amount: 20.0, ..GRAIN });
    (w.agents.x[1], w.agents.y[1]) = w.map.grid.centre(t);
    let (x, y) = w.map.grid.centre(t);
    (w.agents.x[0], w.agents.y[0]) = (x + 1.0, y);
    (w.agents.energy[0], w.agents.broth[0], w.agents.gut[0]) = (0.2 * w.agents.cap[0], 0.0, 0.0);
    assert!(!w.may_enter(0, t));
    w.begin_goal(0, MEAL, t, None);
    w.hands_out = false;
    assert_ne!(w.pursue(0), Do::Act(EAT));
    w.hands_out = true;
    assert_eq!(w.pursue(0), Do::Act(EAT));
    let had = w.tiles.pile[t];
    let mut acts = vec![REST; w.agents.len()];
    acts[0] = EAT;
    w.step(&acts);
    assert!(w.agents.gut[0] > 0.0 && w.tiles.pile[t] < had);
    w.hold(0, GRAIN);
    w.begin_goal(0, PUT_BY, t, None);
    assert_eq!(w.pursue(0), Do::Act(LAY_BY));
    // A stranger gets nothing.
    w.agents.village[0] = -1;
    w.agents.home[0] = -1;
    w.begin_goal(0, MEAL, t, None);
    assert_ne!(w.pursue(0), Do::Act(EAT));
    let _ = FOOD;
}

#[test]
fn the_hungry_go_to_the_food_they_have_at_home() {
    let (mut w, t, _, _) = harvest();
    w.lay(t, Food { amount: 20.0, ..GRAIN });
    assert!(!w.goes_to_table(0));
    w.agents.energy[0] = 0.3 * w.agents.cap[0];
    w.agents.broth[0] = 0.0;
    assert!(w.goes_to_table(0));
    assert_eq!((w.agents.goal[0], w.agents.goal_at[0]), (MEAL, t as i32));
}

/// A farmer who helps with something else goes back to the field afterwards, and a field is there for the heirs also in winter.
#[test]
fn a_field_keeps_its_farmer_and_finds_another() {
    let (mut w, _, _, n) = harvest();
    sets_out(&mut w, 0, GATHER, n);
    let free = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && w.home_on(t).is_none() && t != n).unwrap();
    sets_out(&mut w, 0, SETTLE, free);
    assert_eq!((w.agents.chore[0], w.agents.field_at[0]), (SETTLE as i32, n as i32));
    for _ in 0..GIVES_UP_AFTER {
        w.work_fails(0);
    }
    assert_eq!((w.agents.chore[0], w.agents.chore_at[0], w.agents.field_at[0]), (TEND as i32, n as i32, -1));
    // All through autumn and winter nothing is to be done there, and it stays its own.
    for day in 3..6 {
        w.tick = day * DAY + DAY / 2;
        w.run_chores();
    }
    assert_eq!(w.agents.chore[0], TEND as i32);
    w.agents.energy[0] = 0.0;
    w.run_chores();
    assert_eq!(w.left_work.len(), 1);
    assert_eq!((w.left_work[0].goal, w.left_work[0].tile), (TEND, n as u32));
}

/// A pang of hunger breaks nothing off; real hunger does.
#[test]
fn a_little_hunger_waits_until_the_step_is_done() {
    let (mut w, _, _, n) = harvest();
    sets_out(&mut w, 0, GATHER, n);
    w.agents.broth[0] = 0.0;
    w.agents.energy[0] = 0.55 * w.agents.cap[0];
    assert!(w.sees_to_itself(0));
    w.agents.energy[0] = 0.3 * w.agents.cap[0];
    assert!(!w.sees_to_itself(0));
}

/// Nobody can build at the home of other people, so nobody takes that over either. What belongs to nobody any more is there for all.
#[test]
fn a_home_is_finished_by_its_own_people_and_not_by_the_neighbors() {
    let (mut w, t, v, _) = harvest();
    w.tick = YEAR / 8 / DAY * DAY + DAY / 2;
    let (x, y) = w.map.grid.place(t);
    let around = (-9..=9).flat_map(|b: i32| (-9..=9).map(move |a: i32| (a, b)));
    let tiles: Vec<usize> = around.filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).collect();
    let plot = tiles.into_iter().find_map(|n| { let plot = w.plot_for(A_HUT, n, 0); w.put_up(A_HUT, plot).is_ok().then_some(plot) }).unwrap();
    let at = w.map.grid.tile(plot.heart().0, plot.heart().1).unwrap();
    let h = w.home_on(at).unwrap();
    w.agents.house[1] = w.agents.house[0] + 77;
    (w.homes.strength[h], w.homes.owner[h], w.homes.house[h]) = (0.5 * SOUND_HUT, w.agents.uid[0], w.agents.house[0]);
    let left = Left { goal: SETTLE, tile: at as u32, house: w.agents.house[0], village: v as i32, tick: w.tick };
    w.left_work = vec![left];
    (w.agents.village[1], w.agents.chore[1]) = (v as i32, -1);
    w.sees_it_through(1, DONE);
    assert_eq!((w.agents.chore[1], w.left_work.len()), (-1, 1));
    w.homes.owner[h] = -1;
    assert!(w.sees_it_through(1, DONE));
    assert_eq!((w.agents.chore[1], w.left_work.len()), (SETTLE as i32, 0));
}

/// Ripe grain that nobody is at is brought to the store: the village sends whoever has a hand free, somebody else goes on with it when
/// that one drops out, and half of it stays with the family whose field it is.
#[test]
fn a_village_sends_people_for_the_grain_and_another_goes_on_with_it() {
    let (mut w, t, v, n) = harvest();
    assert!(w.sends_carriers);
    w.agents.village[..3].fill(v as i32);
    (w.villages.grown[v], w.villages.planner[v], w.pays) = (3, w.agents.uid[0], 1.0);
    w.villages.people[v] = 9;
    (0..3).for_each(|i| (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t));
    w.on_plan = false; // the field may lie where there would be a lane
    (0..w.agents.len()).for_each(|i| w.agents.goal[i] = IDLE); // nobody is at it
    w.see_to_village(v, 1.0);
    let k = (0..w.jobs.len()).find(|&k| w.jobs.goal[k] == CARRY && w.jobs.from[k] == Spot::Ground(n).code()).expect("nobody was asked to bring it");
    assert_eq!(w.jobs.tile[k] as usize, t);
    w.agents.trade[..3].fill(-1);
    w.jobs.since[k] = w.tick - ASKS_LEARNERS - 1;
    assert!(w.sees_it_through(1, DONE));
    assert_eq!((w.agents.goal[1], w.agents.job[1]), (CARRY, k as i32));
    // What it is sent for is no theft.
    assert_eq!(w.grows_for_others(1, n), 0.0);
    w.begin_goal(1, WATER, t, None);
    assert_eq!(w.agents.job[1], -1);
    w.run_jobs();
    w.jobs.since[k] = w.tick - ASKS_LEARNERS - 1;
    assert!(w.sees_it_through(2, DONE));
    assert_eq!((w.agents.goal[2], w.agents.job[2]), (CARRY, k as i32));
}
