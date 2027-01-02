//! How a village moves from stage to stage.

use super::center::planned as with_center;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;

/// A village with planners and points that has nothing yet.
fn planned() -> (World, usize, usize) {
    let (mut w, t, v) = with_center();
    (w.has_stages, w.has_planners, w.locks, w.points) = (true, true, true, true);
    (w.villages.stage[v], w.villages.places[v], w.villages.ways[v], w.villages.plan[v]) = (0, 0, 0, -1);
    (w, t, v)
}

/// Looks at it once, as if village v had so many grown people.
fn look(w: &mut World, v: usize, grown: i32) -> i32 {
    w.villages.grown[v] = grown;
    w.grows_up(v);
    w.villages.stage[v]
}

#[test]
fn it_takes_people_rooms_and_steps() {
    let (mut w, _, v) = planned();
    assert_eq!(look(&mut w, v, 7), 0);
    assert_eq!(look(&mut w, v, 30), 1, "eight grown people are enough for the first");
    assert_eq!(look(&mut w, v, 30), 1, "people alone are not enough for the next");
    w.give_center(v);
    look(&mut w, v, 30);
    let lacks = w.lacks_for_next(v).unwrap();
    assert!(lacks.grown == 0 && lacks.rooms == 0 && lacks.ways > 0, "{lacks:?}");
    w.villages.ways[v] |= 1 << A_GRANARY_WAY;
    assert_eq!(w.lacks_for_next(v).unwrap().ways, 0, "one of its two places is filled");
    assert_eq!(look(&mut w, v, 11), 1, "twelve grown people are asked for");
    assert_eq!(look(&mut w, v, 12), 2);
}

#[test]
fn what_a_stage_asks_can_be_changed() {
    let (mut w, _, v) = planned();
    w.villages.stage[v] = 1;
    w.give_center(v);
    assert!(w.set_ask(2, ASKS_STEPS, 3.0) && w.lacks_for_next(v).unwrap().ways == 3);
    assert!(w.set_ask(2, ASKS_STEPS, 0.0) && w.lacks_for_next(v).unwrap().ways == 0);
    assert!(!w.set_ask(0, ASKS_STEPS, 0.0), "a camp asks for nothing");
}

/// Neither deaths nor a fire take a stage or a place from a village.
#[test]
fn a_stage_is_never_lost() {
    let (mut w, _, v) = planned();
    (w.villages.stage[v], w.villages.places[v]) = (3, 5);
    assert_eq!((look(&mut w, v, 1), w.places_of(v).0), (3, 5), "its hall is gone, and nearly all of its people");
}

/// No stage asks for more steps than a village has places for, nor for more rooms than that.
#[test]
fn no_stage_asks_for_more_than_a_village_can_have() {
    for (s, next) in GROWTH_STAGES.iter().enumerate().skip(1) {
        let rooms = (next.asks[ASKS_ROOMS] as usize).saturating_sub(1);
        let places = STEPS_AT_MOST[s - 1];
        assert!(rooms <= places && 2.0 * next.asks[ASKS_STEPS] <= places as f64 + 1.0, "{}", next.name);
        assert!(next.asks[ASKS_STONE] <= next.asks[ASKS_ROOMS]);
        assert!(next.asks[ASKS_GROWN] > GROWTH_STAGES[s - 1].asks[ASKS_GROWN]);
    }
}

#[test]
fn what_a_stage_has_not_opened_yet_is_not_begun() {
    let (mut w, _, v) = planned();
    w.give_center(v);
    assert!(!w.begin_chosen(v, WORKSHOP) && !w.opens_way(v, MINE_WAY));
    w.villages.stage[v] = 1;
    assert!(!w.opens_room(v, WORKSHOP) && w.begin_chosen(v, STOREROOM));
    w.has_stages = false;
    assert!(w.opens_way(v, MINE_WAY) && w.opens_room(v, WORKSHOP));
}
