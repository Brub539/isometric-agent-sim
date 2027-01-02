//! What the rules about keeping to one's trade promise, and those about herders.

use super::jobs::{board, open};
use super::owners::a_well;
use isosim_engine::constants::*;
use isosim_engine::goals::services::Services;
use isosim_engine::goals::steady::Steady;
use isosim_engine::simulation::World;

const ALL: Services = Services { food: false, water: false, graves: false, days: true };

/// A village whose planner keeps three cows close to its home, and somebody else of it who is fit.
fn with_cows() -> (World, usize, usize) {
    let (mut w, t, _, planner, hand) = board(20.0);
    (w.agents.home[planner], w.agents.house[planner], w.agents.house[hand]) = (t as i32, 1, 2);
    (w.services, w.keeping) = (ALL, Steady::all(true));
    w.circle.on = true;
    w.farms = true;
    w.tick = YEAR / 8 / DAY * DAY + 200;
    let home = w.agents.home[planner] as usize;
    let house = w.agents.house[planner];
    assert!(house >= 0 && house != w.agents.house[hand]);
    w.animals.food.fill(0.0);
    for a in 0..3 {
        let (x, y) = w.map.grid.centre(home);
        (w.animals.x[a], w.animals.y[a]) = (x + 1.0 + a as f64 * 0.3, y);
        (w.animals.kind[a], w.animals.food[a], w.animals.calm[a], w.animals.owner[a]) =
            (GRAZER, 0.5 * USUAL_STORES, 0.1, house);
        (w.animals.age[a], w.animals.led[a]) = (GROWN_AT + 10, -1);
    }
    w.look_again();
    (0..3).for_each(|i| a_well(&mut w, i));
    w.agents.trade.fill(-1);
    // Nobody has a partner in reach to think of.
    w.agents.mate.fill(-1);
    (w, planner, hand)
}

#[test]
fn a_herder_sees_to_the_animals_of_other_families_and_then_is_at_home_again() {
    let (mut w, planner, hand) = with_cows();
    assert!(!w.serves_others(hand, DONE), "only whose trade it is");
    w.take_up_trade(hand, HERDING);
    assert!(w.serves_others(hand, DONE));
    assert!(matches!(w.agents.goal[hand], KEEP_ANIMALS | BREAK_IN | BRING_ANIMAL | MAKE_PEN));
    assert_eq!(
        (w.farm_house(hand), w.farm_home(hand)),
        (w.agents.house[planner], w.agents.home[planner])
    );
    let here = w.tile(hand);
    w.begin_goal(hand, MEAL, here, None);
    assert_eq!(w.farm_house(hand), w.agents.house[hand]);
    w.keeping = Steady::default();
    assert!(!w.serves_others(hand, DONE), "and nobody is where there are no herders");
}

#[test]
fn whoever_has_a_craft_leaves_other_work_to_others_as_long_as_there_is_some_of_its_own() {
    let (mut w, t, _, planner, hand) = board(40.0);
    w.services = ALL;
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, HAULING);
    a_well(&mut w, hand);
    let own = w.offer_work(planner, FIREWOOD, t, None, 1.0, false, 2).unwrap();
    let other = w.offer_work(planner, WALL, open(&w, t), None, 1.0, false, 2).unwrap();
    w.jobs.since.fill(w.tick - 2 * ASKS_OTHERS);
    w.agents.heard[hand].fill(-1);
    w.keeping = Steady::default();
    assert!(w.can_be_hired(hand, own) && w.can_be_hired(hand, other));
    w.keeping = Steady::all(true);
    assert!(w.can_be_hired(hand, own) && !w.can_be_hired(hand, other));
    w.jobs.step[other] = 1;
    assert!(w.can_be_hired(hand, other), "but for the next step of its village");
    w.jobs.step[other] = -1;
    w.jobs.taken[own] = 2;
    assert!(w.can_be_hired(hand, other), "and when there is nothing for its own trade");
}

#[test]
fn a_village_takes_on_whoever_knows_the_work_though_its_planner_does_not_care_for_them() {
    let (mut w, t, _, planner, hand) = board(40.0);
    (w.services, w.standing) = (ALL, true);
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, HAULING);
    a_well(&mut w, hand);
    let k = w.offer_work(planner, FIREWOOD, t, None, 1.0, false, 2).unwrap();
    w.jobs.since[k] = w.tick - 2 * ASKS_OTHERS;
    w.agents.heard[hand].fill(-1);
    w.regard.set(planner, hand, -0.5, 0.0);
    w.keeping = Steady::default();
    assert!(!w.can_be_hired(hand, k));
    w.keeping = Steady::all(true);
    assert!(w.can_be_hired(hand, k));
    w.regard.set(planner, hand, -0.95, 0.0);
    assert!(!w.can_be_hired(hand, k), "but nobody whom it hates");
}
