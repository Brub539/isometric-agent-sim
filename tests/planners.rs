//! What the planners of a village promise.

use super::cores::place;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::judge::*;
use isosim_engine::world::Kind;

/// Everybody rests until the planners have looked n times, fed and awake. Says what happened.
pub(super) fn looks(w: &mut World, n: usize) -> Vec<(Kind, i32, i32)> {
    let mut all = vec![];
    for _ in 0..n * PLANS_EVERY as usize {
        for i in 0..w.agents.len() {
            (w.agents.energy[i], w.agents.broth[i]) = (0.9 * w.agents.cap[i], 0.0);
            (0..i.min(3)).for_each(|j| {
                if i < 3 {
                    w.known.set(i, j, 0.9)
                }
            });
        }
        w.step(&vec![REST; w.agents.len()]);
        all.extend(w.events.iter().map(|e| (e.kind, e.who, e.whom)));
    }
    all
}

pub(super) fn chosen(all: &[(Kind, i32, i32)]) -> Vec<i32> {
    all.iter().filter(|e| e.0 == Kind::Chose).map(|e| e.2).collect()
}

/// A village with planners, where no place is near that anybody could have seen.
pub(super) fn planned() -> (World, usize, usize) {
    let (mut w, t, v) = place();
    // What each stage opens is tried in rise.rs.
    w.has_stages = false;
    (w.has_planners, w.locks, w.splits, w.calls_people, w.by_person, w.heirs) =
        (true, true, true, true, true, true);
    (w.villages.ways[v], w.villages.lore[v], w.villages.chose[v]) = (0, 0.0, 0);
    w.agents.lived.iter_mut().for_each(|l| *l = [0.0; TROUBLES]);
    w.agents.knows_of.iter_mut().for_each(|k| *k = [-1; PLACES_KNOWN]);
    w.points = false;
    (w, t, v)
}

#[test]
fn the_first_choice_needs_nothing_and_the_next_one_waits_for_what_people_learn() {
    let (mut w, _, v) = planned();
    let first = chosen(&looks(&mut w, 4));
    assert_eq!((first.len(), w.level_of(v)), (1, 1), "nothing had to happen before");
    assert!(w.has_way(v, first[0] as usize));
    // That is done, but they know no more than before.
    w.villages.plan[v] = -1;
    assert!(chosen(&looks(&mut w, 3)).is_empty());
    w.villages.lore[v] = KNOWS_FOR[1];
    w.agents.lived.iter_mut().for_each(|l| l[T_ROBBERS] = 0.3);
    let second = chosen(&looks(&mut w, 3));
    assert!(second.len() == 1 && second != first, "{first:?} {second:?}");
}

#[test]
fn nothing_is_locked_without_planners_or_without_locks() {
    let (mut w, _, v) = planned();
    assert!(
        (0..N_OPENINGS).all(|k| !w.has_way(v, k)) && w.may_go(-1, IRON_WAY),
        "who lives in no village may do anything"
    );
    w.locks = false;
    assert!((0..N_OPENINGS).all(|k| w.has_way(v, k)));
    (w.locks, w.has_planners) = (true, false);
    assert!((0..N_OPENINGS).all(|k| w.has_way(v, k)));
    assert!(looks(&mut w, 4)
        .iter()
        .all(|e| !matches!(e.0, Kind::Seated | Kind::Chose | Kind::Called)));
}

#[test]
fn two_people_choose_differently_by_character_and_by_what_they_went_through() {
    let (mut w, t, v) = planned();
    let left = [A_GRANARY_WAY, TOWER_WAY, OXEN_WAY];
    w.agents.chore.iter_mut().for_each(|c| *c = TEND as i32);
    w.agents.knows_of[0][CATTLE_SEEN] = t as i32;
    w.agents.knows_of[1][CATTLE_SEEN] = t as i32;
    let best = |w: &World, i: usize, who: Person| {
        w.judges(i, v, &left, who).into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    };
    assert_eq!(
        best(&w, 0, ANYBODY),
        best(&w, 1, ANYBODY),
        "two of a kind who know the same see the same"
    );
    w.agents.lived[0][T_ROBBERS] = 0.8;
    (w.agents.careful[0], w.agents.bold[0]) = (1.0, 0.0);
    w.agents.lived[1][T_TOIL] = 0.8;
    (w.agents.patient[1], w.agents.bold[1], w.agents.careful[1]) = (1.0, 0.9, 0.0);
    assert_eq!((best(&w, 0, WHOLE_PERSON).0, best(&w, 1, WHOLE_PERSON).0), (TOWER_WAY, OXEN_WAY));
    // Nobody thinks of oxen who has never seen or heard of wild cattle.
    w.agents.knows_of[1][CATTLE_SEEN] = -1;
    assert_ne!(best(&w, 1, WHOLE_PERSON).0, OXEN_WAY);
}

#[test]
fn a_plan_that_comes_to_nothing_is_let_go_and_its_planner_is_trusted_less() {
    let (mut w, _, v) = planned();
    let k = chosen(&looks(&mut w, 4))[0] as usize;
    let i = w.row_of(w.villages.planner[v]).unwrap();
    let j = (0..3).find(|&j| j != i).unwrap();
    let before = w.likes(j, i);
    w.villages.plan_since[v] = w.tick - PLAN_LASTS;
    let all = looks(&mut w, 2);
    assert!(all.iter().any(|e| e.0 == Kind::PlanFailed && e.2 == k as i32));
    assert!(!w.has_way(v, k) && w.likes(j, i) < before, "{} {before}", w.likes(j, i));
    assert!(chosen(&all).iter().all(|&n| n != k as i32), "they try something else");
}

#[test]
fn what_is_locked_is_not_begun_and_what_is_chosen_is_offered_first() {
    let (mut w, _, v) = planned();
    assert_eq!(w.core_work(v), None);
    w.villages.ways[v] = 1 << TOWER_WAY;
    w.villages.plan[v] = TOWER_WAY as i32;
    assert!(w.core_work(v).is_some());
}

#[test]
fn whoever_follows_the_head_goes_by_its_own_past_and_an_heir_needs_no_time() {
    let (mut w, _, v) = planned();
    looks(&mut w, 2);
    let head = w.row_of(w.villages.planner[v]).unwrap();
    let next = (0..3).find(|&j| j != head).unwrap();
    for taught in [false, true] {
        let mut w = w.clone();
        w.villages.heir[v] = if taught { w.agents.uid[next] } else { -1 };
        w.heirs = false;
        w.agents.practice[next][STEWARDSHIP] = 0.0;
        (w.villages.plan[v], w.villages.chose[v]) = (-1, 0);
        w.villages.planner[v] = w.agents.uid[next];
        w.seat_planners(v);
        let waits = w.tick - w.villages.sits_since[v] < FINDS_ITS_FEET;
        assert_eq!(waits, !taught);
    }
}

#[test]
fn whoever_was_taught_follows_unless_another_is_trusted_far_more() {
    let (mut w, _, v) = planned();
    looks(&mut w, 2);
    let head = w.row_of(w.villages.planner[v]).unwrap();
    for heir in (0..3).filter(|&j| j != head) {
        let mut w = w.clone();
        w.heirs = false;
        w.villages.heir[v] = w.agents.uid[heir];
        w.die(head, FOUGHT);
        for _ in 0..=VILLAGE_EVERY {
            w.step(&vec![REST; w.agents.len()]);
        }
        assert_eq!(w.villages.planner[v], w.agents.uid[heir]);
    }
}

#[test]
fn two_villages_that_become_one_know_what_both_knew_and_open_nothing_more_at_once() {
    let (mut w, _, v) = planned();
    let other = w.villages.len();
    w.villages.push();
    (w.villages.ways[v], w.villages.lore[v], w.villages.chose[v]) = (1 << IRON_WAY, 40.0, 1);
    (w.villages.ways[other], w.villages.lore[other], w.villages.chose[other]) =
        (1 << TOWER_WAY | 1 << OXEN_WAY, 20.0, 2);
    w.villages.in_vain[v] = 1 << TOWER_WAY;
    w.joins_ways(v, other);
    assert_eq!(w.villages.ways[v], 1 << IRON_WAY | 1 << TOWER_WAY | 1 << OXEN_WAY);
    assert_eq!((w.villages.chose[v], w.villages.in_vain[v], w.level_of(v)), (3, 0, 2));
    assert!(w.agents.ways[0] >> TOWER_WAY & 1 == 1, "its people know it from now on");
}

#[test]
fn every_building_and_trade_is_the_business_of_one_planner() {
    for k in 0..N_ADVANCES {
        let of: Vec<&str> =
            PLANNERS.iter().filter(|p| p.looks_after.contains(&k)).map(|p| p.name).collect();
        assert_eq!(of.len(), 1, "{}: {of:?}", ADVANCES[k].name);
    }
    for way in &OPENINGS {
        assert!(
            way.opens.iter().all(|k| PLANNERS[way.asks].looks_after.contains(k)),
            "{}",
            way.name
        );
        // No step is better everywhere than another of its level, and a deeper one is worth more.
        let worth = [1.5, 2.4, 3.4, 4.4][way.level - 1];
        // Nearly every village chose a watchtower while it was worth as much as the rest, since it needs no place nearby.
        let worth = if way.name == "Watchtower" { 1.25 } else { worth };
        assert!((way.helps.iter().map(|h| h.1).sum::<f64>() - worth).abs() < 1e-9, "{}", way.name);
        assert!(way.after.iter().all(|&j| OPENINGS[j].level < way.level && OPENINGS[j].from <= way.from));
        assert!(way.after.is_empty() == (way.level == 1), "{}", way.name);
    }
}

/// A village of three with sides, in which the first two are called to build.
fn with_builders() -> (World, usize, usize) {
    let (mut w, t, v) = planned();
    looks(&mut w, 1);
    w.sides = true;
    let head = w.row_of(w.villages.planner[v]).unwrap();
    for i in (0..3).filter(|&i| i != head) {
        (w.agents.called_for[i], w.agents.called_at[i]) = (N_OPENINGS as i8, w.tick);
        (w.agents.energy[i], w.agents.water[i]) = (0.6 * w.agents.cap[i], WATER_FULL);
    }
    (w, t, v)
}

#[test]
fn whoever_is_called_goes_on_with_what_was_begun_before_anything_new() {
    let (mut w, t, v) = with_builders();
    let head = w.row_of(w.villages.planner[v]).unwrap();
    let i = (0..3).find(|&i| i != head).unwrap();
    w.agents.job.fill(-1);
    for k in 0..w.jobs.len() {
        w.jobs.clear(k);
    }
    let h = w.storehouse(v).unwrap();
    w.homes.strength[h] = HUT;
    while w.light() < 0.9 {
        w.tick += 20;
    }
    let (new, old) = (
        w.offer_work(head, SETTLE, t, None, 1.0, false, 1).unwrap(),
        w.offer_work(head, SETTLE, t, None, 1.0, false, 1).unwrap(),
    );
    w.jobs.turns.fill(true);
    w.jobs.failed[old] = 1;
    let board = [new, old];
    assert_eq!(w.on_the_board(i, &board), Some(old), "not {new}");
}

#[test]
fn a_village_that_is_hungry_can_spare_nobody_and_a_careful_planner_keeps_more_back() {
    let (mut w, _, v) = with_builders();
    w.agents.called_for.fill(-1);
    let full = |w: &mut World, much: f64| {
        (0..w.agents.len()).for_each(|i| w.agents.energy[i] = much * w.agents.cap[i])
    };
    full(&mut w, 0.4);
    assert_eq!(w.can_spare(v), 0);
    full(&mut w, 0.9);
    w.agents.careful.fill(0.0);
    let bold = w.can_spare(v);
    w.agents.careful.fill(1.0);
    assert!(bold > w.can_spare(v), "{bold} {}", w.can_spare(v));
}

#[test]
fn a_planner_on_whose_side_little_gets_done_loses_its_seat() {
    let (w, _, v) = with_builders();
    let head = w.row_of(w.villages.planner[v]).unwrap();
    let i = (0..3).find(|&i| i != head).unwrap();
    for (done, stays) in [(8.0, true), (1.0, false)] {
        let mut w = w.clone();
        w.villages.seats[v][BUILDING_SIDE] = w.agents.uid[i];
        (w.villages.side_ended[v][BUILDING_SIDE], w.villages.side_done[v][BUILDING_SIDE]) =
            (10.0, done);
        w.judge_sides(v);
        assert_eq!(w.villages.seats[v][BUILDING_SIDE] >= 0, stays);
    }
}
