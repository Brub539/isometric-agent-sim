//! What the rules about work for pay promise.

use super::owners::{a_well, hut, people, village, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

/// Two neighbours with a full store, of which `planner` may offer work.
pub fn board(food: f64) -> (World, usize, usize, usize, usize) {
    let (mut w, t, v) = village(3);
    w.villages.keep[v] = 0.0;
    w.agents.practice.fill([0.5; TRADES]);
    w.lay(t, Food { amount: food, ..FOOD });
    let planner = w.row_of(w.villages.planner[v]).unwrap();
    let hand = (0..3).find(|&i| i != planner).unwrap();
    (w, t, v, planner, hand)
}

/// The nearest dry tile to t with nothing on it.
pub fn open(w: &World, t: usize) -> usize {
    let (x, y) = w.map.grid.place(t);
    let far = |n: usize| (w.map.grid.place(n).0 - x).abs().max((w.map.grid.place(n).1 - y).abs());
    let free = |&n: &usize| n != t && w.map.kind[n] > FRESH && w.home_on(n).is_none() && w.tiles.work[n] < 0;
    (0..w.map.kind.len()).filter(free).min_by_key(|&n| (far(n), n)).unwrap()
}

/// Everybody goes on with what they are at, for so many ticks; the others rest.
pub fn works(w: &mut World, ticks: usize) {
    for _ in 0..ticks {
        let mut acts = vec![REST; w.agents.len()];
        for i in 0..w.agents.len() {
            if w.agents.energy[i] <= 0.0 || w.agents.goal_at[i] < 0 {
                continue;
            }
            match w.pursue(i) {
                Do::Act(act) => acts[i] = act,
                end => {
                    w.job_ends(i, end == Do::Done);
                    w.agents.goal_at[i] = -1;
                }
            }
        }
        w.step(&acts);
        (0..acts.len()).filter(|&i| w.agents.energy[i] > 0.0).collect::<Vec<_>>().into_iter().for_each(|i| a_well(w, i));
    }
}

#[test]
fn only_the_planner_offers_work_and_the_offer_rises_until_somebody_comes() {
    let (mut w, t, _, planner, hand) = board(10.0);
    assert!(w.offer_work(hand, FIREWOOD, t, None, 1.0, false, 2).is_none());
    let k = w.offer_work(planner, FIREWOOD, t, None, 1.0, false, 2).unwrap();
    assert_eq!(w.jobs.offers[k], OFFERS_FIRST);
    works(&mut w, 100);
    let now = w.jobs.offers[k];
    assert!(now > OFFERS_FIRST + 0.1 && now < 1.0);
    assert!(!w.take_job(planner, k), "nobody pays themselves");
    assert!(w.take_job(hand, k));
    assert_eq!(w.agents.wage[hand], now);
    assert!(w.jobs.offers[k] < now, "the next one gets less");
    works(&mut w, 1000);
    assert!(w.jobs.offers[k] <= 1.0, "it never gets above the most");
}

#[test]
fn a_piece_is_paid_when_it_is_done_and_fetched_from_the_store() {
    let (mut w, t, v, planner, hand) = board(10.0);
    let h = w.storehouse(v).unwrap();
    w.homes.wood[h] = 0.0;
    let k = w.offer_work(planner, FIREWOOD, t, None, 1.0, false, 1).unwrap();
    w.take_job(hand, k);
    w.agents.load[hand] = 1.0;
    let wage = w.agents.wage[hand];
    works(&mut w, 5);
    assert!(w.homes.wood[h] >= 1.0);
    assert!((w.agents.owed[hand] - wage).abs() < 1e-9 && w.agents.job[hand] == -1);
    works(&mut w, 20);
    assert_eq!(w.jobs.number[k], -1, "what is done comes off the board");
    let before = w.stored(v);
    w.begin_goal(hand, COLLECT, t, None);
    works(&mut w, 5);
    assert!((w.agents.held[hand] - wage).abs() < 0.01 && w.agents.owed[hand] < 1e-9);
    assert!((before - w.stored(v) - wage).abs() < 0.02 && (w.villages.paid[v] - wage).abs() < 1e-9);
    assert_eq!(w.agents.held_whose[hand], 0, "it is its own now");
}

#[test]
fn who_had_a_part_in_a_piece_has_a_part_in_the_pay() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let other = (0..3).find(|&i| i != planner && i != hand).unwrap();
    let k = w.offer_work(planner, CARRY, open(&w, t), None, 1.0, false, 1).unwrap();
    w.take_job(hand, k);
    // The first is at it for 30 ticks and gives up, and the other one finishes.
    for _ in 0..30 {
        w.step(&vec![REST; w.agents.len()]);
    }
    w.begin_goal(hand, IDLE, t, None);
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!((w.jobs.taken[k], w.agents.owed[hand]), (0, 0.0));
    w.take_job(other, k);
    let wage = w.agents.wage[other];
    w.agents.load[other] = 1.0;
    works(&mut w, 12);
    let (a, b) = (w.agents.owed[hand], w.agents.owed[other]);
    assert!(a > b && b > 0.0 && (a + b - wage).abs() < 1e-9, "{a} and {b} of {wage}");
}

#[test]
fn a_guard_earns_by_the_tick_until_the_planner_stops_it() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let k = w.offer_work(planner, GUARD, t, None, 2.0, true, 1).unwrap();
    w.take_job(hand, k);
    let wage = w.agents.wage[hand];
    works(&mut w, 100);
    assert!((w.agents.owed[hand] - 100.0 * wage / SHIFT).abs() < 0.03 * wage);
    w.withdraw(k);
    works(&mut w, 100);
    assert!((w.agents.owed[hand] - 101.0 * wage / SHIFT).abs() < 0.03 * wage);
    assert_eq!((w.jobs.number[k], w.agents.job[hand]), (-1, -1));
}

#[test]
fn no_work_is_offered_that_the_store_cannot_pay() {
    let (mut w, t, v, planner, hand) = board(0.7);
    let k = w.offer_work(planner, CARRY, open(&w, t), None, 1.0, false, 4).unwrap();
    assert!(w.can_be_hired(hand, k));
    w.villages.keep[v] = 1.0;
    w.tick = YEAR / 3;
    assert!(!w.can_be_hired(hand, k), "half of it is kept for the winter");
}

#[test]
fn a_home_that_is_built_for_somebody_is_theirs() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let lucky = (0..3).find(|&i| i != planner && i != hand).unwrap();
    let k = w.offer_work(planner, SETTLE, t + 1, Some(lucky), 2.0, false, 1).unwrap();
    w.take_job(hand, k);
    for _ in 0..60 {
        w.agents.load[hand] = 1.0;
        works(&mut w, 4);
    }
    let there = w.agents.home[lucky] as usize; // beside the store, but not before its door
    assert!(w.map.grid.place(there).0.abs_diff(w.map.grid.place(t).0) <= 2);
    let h = w.home_on(there).expect("it stands");
    assert!(w.homes.strength[h] > HUT + 0.1);
    assert_eq!((w.homes.owner[h], w.homes.house[h]), (w.agents.uid[lucky], w.agents.house[lucky]));
    assert_eq!((w.agents.home[lucky], w.agents.home[hand]), (there as i32, -1));
    assert!(w.agents.owed[hand] > 0.0);
}

#[test]
fn a_load_that_was_brought_for_pay_is_not_brought_twice() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let k = w.offer_work(planner, CARRY, open(&w, t), None, 1.0, false, 5).unwrap();
    w.take_job(hand, k);
    w.agents.load[hand] = 1.0;
    works(&mut w, 8);
    assert!(w.tiles.heap_wood[open(&w, t)] > 0.9);
    w.take_job(hand, k);
    works(&mut w, 1);
    assert_ne!(w.agents.goal_to[hand], t as i32 + 1);
    assert!(w.tiles.heap_wood[open(&w, t)] > 0.9);
}

#[test]
fn pay_that_never_comes_costs_the_planner_its_good_name() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let k = w.offer_work(planner, CARRY, open(&w, t), None, 1.0, false, 1).unwrap();
    w.take_job(hand, k);
    w.agents.load[hand] = 1.0;
    works(&mut w, 8);
    assert!(w.agents.owed[hand] > 0.2);
    // The store is robbed.
    w.tiles.pile[t] = 0.0;
    w.tiles.pile_look[t] = -1;
    let before = w.knows(planner, hand);
    works(&mut w, 2 * DAY as usize);
    assert!(w.knows(planner, hand) < before.min(0.9));
    assert!(w.agents.owed[hand] > 0.0);
}

#[test]
fn what_was_owed_to_the_dead_is_owed_to_their_family() {
    let (mut w, _, v, planner, hand) = board(10.0);
    let kin = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.agents.house[kin] = w.agents.house[hand];
    (w.agents.owed[hand], w.agents.owed_by[hand]) = (1.5, v as i32);
    w.die(hand, OLD);
    assert_eq!((w.agents.owed[kin], w.agents.owed_by[kin], w.agents.owed[hand]), (1.5, v as i32, 0.0));
}

#[test]
fn a_guard_strikes_whoever_breaks_in() {
    let (mut w, t, v, planner, hand) = board(10.0);
    let thief = 3;
    a_well(&mut w, thief);
    let h = w.storehouse(v).unwrap();
    let k = w.offer_work(planner, GUARD, t, None, 2.0, true, 1).unwrap();
    w.take_job(hand, k);
    (w.agents.x[thief], w.agents.y[thief]) = w.map.grid.centre(t + 1);
    (0..3).filter(|&i| i != hand).for_each(|i| (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t + 5));
    w.look_again();
    works(&mut w, 2);
    assert!(w.events.iter().all(|e| e.kind != Kind::Struck), "a stranger at the door is no thief yet");
    w.homes.struck[h] = w.tick;
    works(&mut w, 1);
    assert!(w.events.iter().any(|e| e.kind == Kind::Struck));
}

/// Whoever lives in a good hut of its own can still lend a hand with the hut of a neighbour.
#[test]
fn whoever_has_a_home_can_help_to_build_that_of_another() {
    let (mut w, t) = people(2);
    hut(&mut w, 0);
    (w.agents.x[1], w.agents.y[1]) = w.map.grid.centre(t + 2);
    w.look_around();
    hut(&mut w, 1);
    let h = w.home_on(t + 2).unwrap();
    w.homes.strength[h] = HUT + 0.1;
    let had = w.homes.strength[h];
    w.begin_goal(0, SETTLE, t + 2, None);
    w.agents.helps[0] = w.agents.uid[1];
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t + 2);
    w.agents.load[0] = 1.0;
    assert!(w.can_build(0, t + 2));
    w.build(0, t + 2);
    assert!(w.homes.strength[h] > had);
    assert_eq!((w.agents.home[0], w.homes.owner[h]), (t as i32, w.agents.uid[1]));
}
