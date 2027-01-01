//! What a village does by custom, and what of it people get to choose from.

use super::owners::{a_well, go, hut, people, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::agent::senses::Senses;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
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
    w.agents.practice.fill([0.5; TRADES]);
    w.lay(t, Food { amount: 12.0, ..FOOD });
    go(&mut w, COUNCIL_EVERY as usize + 1, &[REST; FOUNDERS]);
    let planner = w.row_of(w.villages.planner[0]).unwrap();
    w.agents.trade.fill(-1);
    w.jobs.skill.fill(-1.0);
    for i in 0..FOUNDERS {
        let s = told(&w, i);
        let can = w.on_offer(i, &s);
        let keeps = (0..w.jobs.len()).filter(|&k| w.jobs.goal[k] == GUARD).count();
        let all = (0..w.jobs.len()).filter(|&k| w.is_open(k)).count();
        assert_eq!(s.work.len(), if i == planner { keeps } else { (all - keeps).min(OFFERS) }, "nobody pays themselves, but the steward keeps the store");
        for (k, work) in s.work.iter().enumerate() {
            assert!(can[FIRST_OFFER + k] && work.place[P_PAY] > 0.0 && work.goal == w.jobs.goal[work.job as usize]);
        }
    }
    assert!(!w.jobs.goal.is_empty(), "a full store without barrels is something to see to");
    let hand = (0..FOUNDERS).find(|&i| i != planner).unwrap();
    let k = (0..w.jobs.len()).find(|&k| w.jobs.goal[k] != GUARD).unwrap();
    assert!(w.take_job(hand, k));
    assert!(told(&w, hand).work.is_empty(), "one job at a time");
}

/// Everybody goes on with what they are at, for so many ticks, and i until it is over.
fn until_done(w: &mut World, i: usize, most: usize) -> Option<Do> {
    for _ in 0..most {
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            end => return Some(end),
        }
        w.step(&acts);
        a_well(w, i);
    }
    None
}

#[test]
fn trees_that_somebody_sets_become_a_wood() {
    let (mut w, t) = people(2);
    w.map.kind[t] = GRASS;
    (w.tiles.trees[t], w.tiles.tilled[t], w.tiles.moist[t]) = (0.0, 0.0, 0.9);
    w.agents.load[0] = 1.0;
    w.begin_goal(0, PLANT_TREES, t, None);
    assert_eq!(until_done(&mut w, 0, 60), Some(Do::Done));
    let set = w.tiles.trees[t];
    assert!((set - YOUNG_WOOD).abs() < CUTTINGS * TREES_SET + 1e-9, "{set}");
    assert!(set * LOADS_EACH <= 1.0 + 1e-9, "no wood is won by setting it");
    let summer = YEAR / 4;
    for k in 0..3 * DAY / SOIL_EVERY {
        w.tick = summer + k * SOIL_EVERY % DAY;
        w.tiles.moist[t] = 0.9;
        w.renew_soil();
    }
    assert!(w.tiles.trees[t] > 2.0 * set, "{} of {set}", w.tiles.trees[t]);
}

#[test]
fn whoever_lends_a_hand_builds_for_the_other_and_they_get_to_know_each_other_faster() {
    let (mut w, t) = people(3);
    w.tiles.plant_at[t] = -1;
    w.begin_goal(0, SETTLE, t, None);
    let t = w.agents.goal_at[0] as usize;
    w.agents.load[0] = 1.0;
    w.order(1, JOIN, t, Some(0));
    assert_eq!((w.agents.goal[1], w.agents.goal_at[1], w.helped(1)), (SETTLE, t as i32, Some(0)));
    let mut stands = 0.0;
    let was = [w.knows(0, 1), w.knows(0, 2)];
    for k in 0..400 {
        if k == 48 {
            let more = [w.knows(0, 1) - was[0], w.knows(0, 2) - was[1]];
            assert!(more[0] > 2.0 * more[1], "{more:?}");
        }
        let mut acts = vec![REST; w.agents.len()];
        for i in 0..2 {
            w.agents.load[i] = 1.0;
            w.agents.rock[i] = false;
            if let Do::Act(act) = w.pursue(i) {
                acts[i] = act;
            }
        }
        w.step(&acts);
        (0..3).for_each(|i| a_well(&mut w, i));
        stands = w.home_on(t).map_or(0.0, |h| w.homes.strength[h]);
        if stands >= HUT {
            break;
        }
    }
    let h = w.home_on(t).unwrap();
    assert!(stands >= HUT && w.homes.owner[h] == w.agents.uid[0], "it is for whoever they helped");
    assert!(w.agents.home[1] != t as i32);
}

#[test]
fn some_islands_begin_with_a_store_and_work_to_be_had() {
    let (mut stores, mut work, mut islands) = (0, 0, 0);
    for seed in 0..12 {
        let mut w = World::new(isosim_engine::settings::Settings { w: 64, h: 64, founders: 45, parts: EVERY_PART }, 700 + seed);
        w.begin_lived_in(YEAR / 4, YEAR / 2);
        islands += 1;
        if w.villages.len() == 0 {
            continue;
        }
        stores += 1;
        for _ in 0..SEES_FROM_AFAR + COUNCIL_EVERY {
            let acts = vec![REST; w.agents.len()];
            w.step(&acts);
        }
        // At night nobody is asked, but the offers stand.
        work += (0..w.jobs.len()).any(|k| w.jobs.goal[k] != GUARD && w.is_open(k)) as i32;
    }
    assert!(stores * 3 >= islands && work * 2 >= stores, "{stores} stores, {work} with work, on {islands} islands");
}

#[test]
fn whoever_watches_can_fill_a_store_and_ask_for_work() {
    let (mut w, t, _) = around_a_hut(FOUNDERS);
    assert!(!w.ask(16, t), "it is no store yet");
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; FOUNDERS]);
    let was = w.stored(0);
    assert!(w.ask(16, t) && (w.stored(0) - was - GIFT).abs() < 1e-9);
    assert!(w.ask(11, t) && w.jobs.goal.contains(&COOPER));
    assert!(w.ask(14, t) && !w.ask(14, t), "all are taken back, and then there are none");
    assert!(w.ask(20, t) && w.pays == 0.0);
}

#[test]
fn whoever_sets_out_to_make_a_house_of_its_hut_brings_load_after_load() {
    let (mut w, t) = people(1);
    w.tiles.plant_at[t] = -1;
    hut(&mut w, 0);
    let h = w.home_on(t).unwrap();
    w.homes.strength[h] = SOUND_HUT;
    (w.homes.timber[h], w.homes.rock[h]) = (0.0, 0.0);
    assert!(w.at_best(h) >= HOUSE, "there is room");
    w.order(0, SETTLE, t, None);
    let mut loads = 0;
    let end = (0..2000).find_map(|_| {
        if w.agents.load[0] <= 0.0 {
            (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
            loads += 1;
        }
        let act = match w.pursue(0) {
            Do::Act(act) => act,
            end => return Some(end),
        };
        let mut acts = vec![REST; w.agents.len()];
        acts[0] = act;
        w.step(&acts);
        a_well(&mut w, 0);
        None
    });
    assert_eq!(end, Some(Do::Done));
    assert!(w.homes.strength[h] >= HOUSE - SLIGHT && loads as f64 >= HOUSE_LOADS - 1.0, "{} after {loads} loads", w.homes.strength[h]);
}
