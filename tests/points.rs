//! What a village pays for what it opens, and what it can't have all of.

use super::planners::{chosen, looks, planned};
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::judge::*;

/// A village of twelve grown people by its number, where robbers and hunters are what troubles people.
fn paying() -> (World, usize, usize) {
    let (mut w, _, v) = planned();
    (w.points, w.has_stages) = (true, true);
    looks(&mut w, 1);
    w.agents.lived.iter_mut().for_each(|l| (l[T_ROBBERS], l[T_BEASTS]) = (0.3, 0.3));
    (w.villages.stage[v], w.villages.places[v]) = (2, 4);
    (w.villages.plan[v], w.villages.saves_for[v]) = (-1, -1);
    let head = w.row_of(w.villages.planner[v]).unwrap();
    (w, v, head)
}

#[test]
fn the_first_step_is_free_and_any_other_uses_up_what_the_village_knows() {
    let (mut w, _, v) = planned();
    w.points = true;
    let first = chosen(&looks(&mut w, 4));
    assert_eq!((first.len(), w.villages.spent[v]), (1, 0.0), "nothing had to happen before");
    w.villages.plan[v] = -1;
    w.agents.lived.iter_mut().for_each(|l| (l[T_ROBBERS], l[T_BEASTS]) = (0.3, 0.3));
    assert!(chosen(&looks(&mut w, 2)).is_empty(), "it has nothing to pay with");
    (w.villages.lore[v], w.villages.stage[v], w.villages.places[v]) = (200.0, 2, 4);
    let second = chosen(&looks(&mut w, 2));
    let price = PRICES[OPENINGS[second[0] as usize].level - 1];
    assert_eq!(w.villages.spent[v], price);
    assert!(w.points_of(v) < 200.5 - price);
}

#[test]
fn a_village_can_have_only_so_many_steps() {
    let (mut w, v, head) = paying();
    (w.villages.ways[v], w.villages.chose[v], w.villages.lore[v]) = (1 << A_GRANARY_WAY, 1, 1000.0);
    w.agents.lived.iter_mut().for_each(|l| l[T_ROOFS] = 0.5);
    (w.villages.stage[v], w.villages.places[v]) = (1, 2);
    assert!(w.has_in_mind(head, v, ANYBODY, false).is_some_and(|m| m.buys.is_some()));
    w.villages.ways[v] |= 1 << OXEN_WAY;
    assert_eq!(w.places_of(v), (STEPS_AT_MOST[1], 2));
    // Both places are taken: it could only give one up for something far better, and that costs twice as much.
    if let Some(m) = w.has_in_mind(head, v, ANYBODY, false) {
        assert!(m.gives_up.is_some());
        w.villages.lore[v] = PRICES[0];
        assert!(w.has_in_mind(head, v, ANYBODY, false).unwrap().buys.is_none());
    }
}

#[test]
fn what_all_have_from_the_start_is_never_given_up_for_a_step() {
    let (mut w, v, head) = paying();
    // Nobody is ill, so nothing that it has is worth less to it than its cooking pots, and it badly needs a granary.
    let have = 1 << POTS_WAY | 1 << TOWER_WAY | 1 << GUARDS_WAY;
    (w.villages.ways[v], w.villages.chose[v], w.villages.lore[v]) = (have, 2, 1000.0);
    (w.villages.stage[v], w.villages.places[v]) = (1, 2);
    w.agents.lived.iter_mut().for_each(|l| {
        l.fill(0.0);
        (l[T_SPOILS], l[T_EMPTY], l[T_ROBBERS]) = (0.9, 0.9, 0.1);
    });
    assert_eq!(w.places_of(v), (2, 2));
    let swap = w.has_in_mind(head, v, ANYBODY, false).and_then(|m| m.gives_up);
    assert_eq!(swap, Some(GUARDS_WAY));
}

#[test]
fn the_patient_save_for_a_deeper_step_and_the_bold_take_what_they_can_have() {
    let (mut w, v, head) = paying();
    (w.villages.ways[v], w.villages.chose[v]) = (1 << TOWER_WAY, 1);
    // Enough for a step of the first level, and some days short of one of the second. And nothing so bad that it can't wait.
    (w.villages.lore[v], w.villages.since[v]) = (PRICES[0] + 5.0, w.tick - DAY);
    w.agents.lived.iter_mut().for_each(|l| (l[T_ROBBERS], l[T_BEASTS], l[T_ROOFS]) = (0.3, 0.5, 0.2));
    let mut mind = |patient: f64| {
        w.heads_like = Some([1.0 - patient, patient, 0.0]);
        w.has_in_mind(head, v, WHOLE_PERSON, false).unwrap()
    };
    let (patient, bold) = (mind(1.0), mind(0.0));
    assert!(patient.buys.is_none() && OPENINGS[patient.wants].level == 2, "{patient:?}");
    assert!(bold.buys.is_some_and(|k| OPENINGS[k].level == 1), "{bold:?}");
}

#[test]
fn what_is_opened_stays_known_and_a_new_village_brings_along_one_of_it() {
    let (mut w, v, _) = paying();
    w.villages.ways[v] = 1 << A_GRANARY_WAY | 1 << STOREROOM_WAY;
    assert!(w.core_of(v, 0).is_none() && w.has_way(v, A_GRANARY_WAY), "there is no granary, but they know how");
    assert_eq!(w.level_of(v), 2);
    w.agents.ways.fill(1 << A_GRANARY_WAY | 1 << STOREROOM_WAY | 1 << TOWER_WAY);
    w.villages.ways[v] = 0;
    w.brings_ways(v);
    let brought = w.villages.ways[v] & !FREE_WAYS;
    assert_eq!(brought.count_ones(), 1, "beside what is free for all");
    assert!(OPENINGS[brought.trailing_zeros() as usize].level == 1);
}

#[test]
fn a_stage_comes_with_people_and_work_and_is_never_lost() {
    let (mut w, v, _) = paying();
    // With nothing that works there is no village, however many they are.
    (w.villages.stage[v], w.villages.grown[v], w.villages.ways[v]) = (1, 30, 0);
    w.has_centers = false;
    w.grows_up(v);
    assert_eq!(w.villages.stage[v], 1);
    w.villages.ways[v] = 1 << A_GRANARY_WAY | 1 << OXEN_WAY;
    for (grown, stage) in [(12, 2), (25, 3), (13, 3), (3, 3)] {
        w.villages.grown[v] = grown;
        w.grows_up(v);
        assert_eq!(w.villages.stage[v], stage, "{grown} grown");
    }
    assert_eq!(w.places_of(v).0, STEPS_AT_MOST[3], "nor are its places");
}

#[test]
fn what_all_clans_can_have_is_open_to_a_camp_and_to_each_of_them() {
    let (mut w, v, _) = paying();
    for clan in [-1, 0, 2] {
        w.villages.clan[v] = clan;
        assert!(w.is_for_clan(v, ALL_CLANS));
        assert_eq!(w.is_for_clan(v, 0b100), clan == 2, "only the third has it: {clan}");
    }
}
