//! What the rules about trades, turns and carrying promise.

use super::jobs::{board, open, works};
use super::owners::a_well;
use isosim_engine::constants::*;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::owners::Whose;

#[test]
fn everybody_learns_the_simple_things_and_only_a_trade_makes_a_master() {
    let (mut w, _, _, _, hand) = board(10.0);
    let other = (0..3).find(|&i| i != hand).unwrap();
    w.agents.practice.fill([0.0; TRADES]);
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, WOODWORK);
    for _ in 0..400 {
        w.practise(hand, WOODWORK);
        w.practise(other, WOODWORK);
    }
    assert!(w.is_master(hand) && w.agents.practice[hand][WOODWORK] > 0.8);
    assert!(w.agents.practice[other][WOODWORK] <= BY_THE_WAY && w.trade(other).is_none(), "whoever built a hut is no builder yet");
    let rest = vec![REST; w.agents.len()];
    for _ in 0..LEAVES_TRADE + 2 * SOIL_EVERY {
        (0..w.agents.len()).for_each(|i| a_well(&mut w, i));
        w.step(&rest);
    }
    assert_eq!(w.trade(hand), None, "two days without work");
}

#[test]
fn work_goes_to_those_of_the_trade_first_then_to_whoever_has_none() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let other = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, HAULING);
    let k = w.offer_errand(planner, Good::Wood, None, open(&w, t), 1.0, 1).unwrap();
    assert!(w.can_be_hired(hand, k) && !w.can_be_hired(other, k));
    w.jobs.since[k] = w.tick - ASKS_LEARNERS;
    assert!(w.can_be_hired(other, k), "a way in for a beginner");
    w.take_up_trade(other, WOODWORK);
    assert!(!w.can_be_hired(other, k), "that is not a builder's work");
    w.jobs.since[k] = w.tick - ASKS_OTHERS;
    assert!(w.can_be_hired(other, k), "unless nobody comes for half a day");
}

#[test]
fn a_store_without_food_pays_in_turns_and_whoever_helped_most_is_next() {
    let (mut w, t, v, planner, hand) = board(0.0);
    let there = open(&w, t);
    let k = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    assert!(!w.can_be_hired(hand, k), "nothing to pay with");
    w.in_turns(k);
    assert!(w.take_job(hand, k));
    assert_eq!(w.trade(hand), Some(HAULING), "that is its trade from now on");
    w.agents.load[hand] = 1.0;
    let wage = w.agents.wage[hand];
    works(&mut w, 40);
    assert!((w.agents.credit[hand] - wage).abs() < 1e-9 && w.agents.owed[hand] == 0.0);
    assert_eq!(w.homeless(v, &[]), Some(hand), "its hut is the next");
}

#[test]
fn a_carrier_brings_any_good_from_where_it_lies_to_where_it_is_of_use() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let from = Spot::Ground(open(&w, t));
    w.put_goods(Good::Salt, from, 1.0, Whose::Nobody);
    assert!(w.wants(Good::Salt, Spot::Home(t)) > 0.5, "food lies there that salt would keep");
    let k = w.offer_errand(planner, Good::Salt, Some(from), t, 1.0, 1).unwrap();
    assert!(w.take_job(hand, k));
    let mut there = 0.0_f64;
    for _ in 0..80 {
        works(&mut w, 1);
        there = there.max(w.amount(Good::Salt, Spot::Home(t)));
    }
    assert!(there > 0.6 && w.amount(Good::Salt, from) == 0.0, "{there}, less what the rain took");
    assert!(w.agents.owed[hand] > 0.0, "and is paid for it");
}

#[test]
fn whoever_is_through_with_one_piece_goes_on_with_the_next_until_the_shift_is_over() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let there = open(&w, t);
    let first = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    assert!(w.take_job(hand, first));
    let next = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    w.job_ends(hand, true);
    assert!(w.next_in_shift(hand, first) && w.job_of(hand) == Some(next));
    w.job_ends(hand, true);
    w.agents.shift[hand] = w.tick - SHIFT_LASTS - 1;
    w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    assert!(!w.next_in_shift(hand, next), "half a day is enough");
}

#[test]
fn the_steward_keeps_the_store_and_nobody_else_is_asked_to() {
    let (mut w, t, v, planner, hand) = board(10.0);
    w.see_to_village(v, 1.0);
    let k = (0..w.jobs.len()).find(|&k| w.jobs.goal[k] == GUARD).expect("the store has to be kept");
    assert!(!w.can_be_hired(hand, k) && w.take_job(planner, k));
    assert_eq!((w.trade(planner), w.agents.goal_at[planner]), (Some(STEWARDSHIP), t as i32));
    works(&mut w, 50);
    assert!(w.agents.practice[planner][STEWARDSHIP] > 0.5 && w.agents.owed[planner] > 0.0);
}

#[test]
fn whoever_did_it_well_is_asked_first_when_the_same_is_wanted_there_again() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let other = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.agents.trade.fill(-1);
    w.take_up_trade(hand, HAULING);
    w.take_up_trade(other, HAULING);
    w.agents.practice[other][HAULING] = 1.0;
    let there = open(&w, t);
    let first = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    assert!(w.can_be_hired(other, first) && !w.can_be_hired(hand, first), "the best comes first");
    w.jobs.since[first] = w.tick - ASKS_THE_BEST;
    assert!(w.take_job(hand, first));
    w.agents.load[hand] = 1.0;
    works(&mut w, 40);
    let again = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    assert_eq!(w.keeper_of(again), Some(hand));
    assert!(w.can_be_hired(hand, again) && !w.can_be_hired(other, again), "now it is that one's round");
    w.rounds.iter_mut().for_each(|r| r.tick -= ROUND_LASTS);
    assert!(w.can_be_hired(other, again), "until nobody has seen to it for two days");
}
