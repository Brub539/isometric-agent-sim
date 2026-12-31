//! What a village does by custom, and what of it people get to choose from.

use super::owners::{go, hut, people, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::agent::senses::Senses;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;

/// So many neighbours around a hut that nobody owns, all by the customs of villages.
fn around_a_hut(n: usize) -> (World, usize, usize) {
    let (mut w, t) = people(n);
    w.set.parts |= VILLAGES;
    w.tiles.plant_at[t] = -1;
    hut(&mut w, 0);
    let h = w.home_on(t).unwrap();
    (w.homes.owner[h], w.agents.home[0]) = (-1, -1);
    for i in 0..n {
        (0..i).for_each(|j| w.known.set(i, j, 0.9));
    }
    (w, t, h)
}

fn told(w: &World, i: usize) -> Senses {
    let mut s = Senses::default();
    w.sense(i, &mut s);
    w.sense_village(i, w.tile(i), &mut s);
    s
}

#[test]
fn an_empty_hut_among_enough_families_becomes_their_store() {
    for (n, custom, founded) in [(FOUNDERS, true, true), (FOUNDERS - 1, true, false), (FOUNDERS, false, false)] {
        let (mut w, t, _) = around_a_hut(n);
        if !custom {
            w.set.parts &= !VILLAGES;
        }
        go(&mut w, VILLAGE_EVERY as usize + 1, &vec![REST; n]);
        assert_eq!(w.at_store(0).is_some(), founded, "{n} people, custom: {custom}");
        assert!(!founded || w.village_of(n - 1) == w.at_store(0) && w.villages.tile[0] as usize == t);
    }
}

#[test]
fn most_of_what_somebody_brings_stays_its_own() {
    let (mut w, t, _) = around_a_hut(FOUNDERS);
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; FOUNDERS]);
    let v = w.village_of(1).unwrap();
    w.hold(1, Food { amount: 2.0, ..FOOD });
    let brought = w.agents.held[1];
    w.store(1, t);
    assert!((w.agents.owed[1] - STAYS_OWN * brought).abs() < 1e-9 && w.stored(v) >= brought - 1e-9);
    assert!((w.allowance(1, v) - STAYS_OWN * brought).abs() < 1e-9);
    let s = told(&w, 1);
    assert!(s.goals[STORE_AT] == t as i32 && s.places[STORE_AT][P_DUE] > 0.0);
    assert_eq!(told(&w, 2).places[STORE_AT][P_DUE], 0.0);
}

#[test]
fn the_planner_sees_what_is_missing_and_everybody_else_can_choose_the_work() {
    let (mut w, t, _) = around_a_hut(FOUNDERS);
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; FOUNDERS]);
    w.villages.keep[0] = 0.0;
    w.lay(t, Food { amount: 12.0, ..FOOD });
    go(&mut w, COUNCIL_EVERY as usize + 1, &[REST; FOUNDERS]);
    let planner = w.row_of(w.villages.planner[0]).unwrap();
    for i in 0..FOUNDERS {
        let s = told(&w, i);
        let can = w.on_offer(i, &s);
        assert_eq!(s.work.len(), if i == planner { 0 } else { w.jobs.len() }, "nobody pays themselves");
        for (k, work) in s.work.iter().enumerate() {
            assert!(can[FIRST_OFFER + k] && work.place[P_PAY] > 0.0 && work.goal == w.jobs.goal[work.job as usize]);
        }
    }
    assert!(!w.jobs.goal.is_empty(), "a full store without barrels is something to see to");
    let hand = (0..FOUNDERS).find(|&i| i != planner).unwrap();
    assert!(w.take_job(hand, 0));
    assert!(told(&w, hand).work.is_empty(), "one job at a time");
}
