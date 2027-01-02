//! What the rules about cooks, water carriers and gravediggers promise.

use super::jobs::board;
use super::owners::{a_well, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::goals::services::Services;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;

const ALL: Services = Services { food: true, water: true, graves: true, days: true };

/// One tick in which everybody stands still, the newborn too.
fn rest(w: &mut World) {
    w.step(&vec![REST; w.agents.len()]);
}

/// One tick in which i goes on with what it is at, and the others stand still.
fn goes_on(w: &mut World, i: usize) -> bool {
    let mut acts = vec![REST; w.agents.len()];
    let next = w.pursue(i);
    if let Do::Act(act) = next {
        acts[i] = act;
    }
    w.step(&acts);
    matches!(next, Do::Act(_))
}

#[test]
fn a_planner_asks_the_young_who_have_no_craft_and_only_as_many_as_it_takes() {
    let (mut w, _, v, planner, hand) = board(10.0);
    let other = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.services = Services { food: true, ..Services::default() };
    w.villages.grown[v] = SERVED_FROM;
    (w.agents.age[hand], w.agents.age[other]) = (ADULT + 10, ADULT + 20 * LIFE_YEAR);
    w.agents.gift[hand][COOKING] = w.agents.gift[other][COOKING];
    w.take_up_trade(other, FIELDWORK);
    for _ in 0..3 * STAFFS_EVERY {
        (0..3).for_each(|i| a_well(&mut w, i));
        w.villages.grown[v] = SERVED_FROM;
        rest(&mut w);
    }
    assert_eq!(
        (w.trade(hand), w.trade(other), w.trade(planner)),
        (Some(COOKING), Some(FIELDWORK), None)
    );
}

#[test]
fn a_cook_feeds_whoever_is_at_work_and_gives_them_food_to_take_along() {
    let (mut w, t, _, planner, hand) = board(40.0);
    w.services = ALL;
    w.tick = 40; // spring
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, COOKING);
    (0..3).for_each(|i| a_well(&mut w, i));
    (w.agents.energy[planner], w.agents.broth[planner]) = (0.4 * w.agents.cap[planner], 0.0);
    let before = w.stored(0);
    assert!(w.serves_others(hand, DONE));
    assert_eq!((w.agents.goal[hand], w.agents.goal_who[hand]), (FEED, w.agents.uid[planner]));
    let mut ticks = 0;
    while w.agents.lunch[planner] <= 0.0 && ticks < 200 && goes_on(&mut w, hand) {
        ticks += 1;
    }
    assert!(w.agents.lunch[planner] > 0.5 && w.agents.broth[planner] > 0.0, "{ticks} ticks at {t}");
    assert!(w.stored(0) < before && w.villages.robbed[0] == 0.0, "nobody calls that theft");
    // It eats out of its pouch while it goes on with its work.
    let full = w.agents.lunch[planner];
    w.agents.gut[planner] = 0.0;
    rest(&mut w);
    assert!(w.agents.lunch[planner] < full && w.agents.gut[planner] > 0.0);
}

#[test]
fn a_cook_leaves_the_store_alone_while_it_is_filled_for_the_winter() {
    let (mut w, _, v, _, hand) = board(40.0);
    w.services = ALL;
    w.take_up_trade(hand, COOKING);
    w.begin_goal(hand, FEED, w.tile(hand), None);
    w.agents.serves[hand] = true;
    w.tick = 40;
    assert!(w.allowance(hand, v) > 30.0);
    w.tick = ((RIPE_FROM + 0.02) * YEAR as f64) as i32;
    assert_eq!(w.allowance(hand, v), 0.0);
}

#[test]
fn a_day_has_an_end_and_need_comes_first() {
    let (mut w, _, _, planner, hand) = board(40.0);
    w.services = ALL;
    w.tick = 40;
    w.take_up_trade(hand, COOKING);
    (0..3).for_each(|i| a_well(&mut w, i));
    w.agents.energy[planner] = 0.4 * w.agents.cap[planner];
    w.agents.today[hand] = A_DAY_OF_SERVICE;
    assert!(!w.serves_others(hand, DONE), "it has done its day's work");
    w.agents.today[hand] = 0;
    w.agents.energy[hand] = 0.1 * w.agents.cap[hand];
    assert!(!w.serves_others(hand, DONE), "it starves");
    a_well(&mut w, hand);
    assert!(!w.serves_others(hand, IN_NEED), "and what calls it away comes first");
    assert!(w.serves_others(hand, DONE));
    w.services = Services::default();
    assert!(!w.serves_others(hand, DONE), "nor is there any of it where it is switched off");
}

#[test]
fn a_flask_is_drunk_from_on_the_way() {
    let (mut w, _, _, _, hand) = board(1.0);
    (w.agents.water[hand], w.agents.flask[hand]) = (30.0, FLASK);
    rest(&mut w);
    assert!(w.agents.water[hand] > 80.0 && w.agents.flask[hand] == 0.0);
    let _ = Food { amount: 0.0, ..FOOD };
}
