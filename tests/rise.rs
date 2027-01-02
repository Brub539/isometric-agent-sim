//! How a village moves from stage to stage.

use super::center::planned as with_center;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;

/// The same village, with the stages.
fn planned() -> (World, usize, usize) {
    let (mut w, t, v) = with_center();
    w.has_stages = true;
    (w, t, v)
}

/// Looks at it once, as if village v had so many grown people.
fn look(w: &mut World, v: usize, grown: i32) -> i32 {
    w.villages.grown[v] = grown;
    w.tick = (w.tick / RISES_EVERY + 1) * RISES_EVERY;
    w.move_on_or_fall_back();
    w.villages.stage[v]
}

/// Opens way k, and it runs.
fn opens(w: &mut World, v: usize, k: usize) {
    w.villages.ways[v] |= 1 << k;
}

#[test]
fn it_takes_people_rooms_and_half_of_its_places() {
    let (mut w, _, v) = planned();
    (w.has_planners, w.locks) = (true, true);
    assert_eq!(look(&mut w, v, 7), 0);
    assert_eq!(look(&mut w, v, 30), 1, "eight grown people are enough for the first");
    assert_eq!(look(&mut w, v, 30), 1, "people alone are not enough for the next");
    w.give_center(v);
    let lacks = w.lacks_for_next(v).unwrap();
    assert!(lacks.grown == 0 && lacks.rooms == 0 && lacks.ways > 0, "{lacks:?}");
    opens(&mut w, v, A_GRANARY_WAY);
    assert_eq!(w.lacks_for_next(v).unwrap().ways, 0, "one of its two places is filled");
    assert_eq!(look(&mut w, v, 11), 1, "twelve grown people are asked for");
    assert_eq!(look(&mut w, v, 12), 2);
}

/// All of it would be more than half, and the share can be changed on a running island.
#[test]
fn the_share_can_be_changed() {
    let (mut w, _, v) = planned();
    (w.has_planners, w.locks, w.villages.stage[v]) = (true, true, 1);
    w.give_center(v);
    let half = w.lacks_for_next(v).unwrap().ways;
    assert!(w.set_ask(2, ASKS_SHARE, 100.0) && w.lacks_for_next(v).unwrap().ways > half);
    assert!(w.set_ask(2, ASKS_SHARE, 0.0) && w.lacks_for_next(v).unwrap().ways == 0);
    assert!(!w.set_ask(0, ASKS_SHARE, 0.0), "a camp asks for nothing");
}

/// A few deaths or a fire take no stage from a village, and a village that has shrunk loses one at a time.
#[test]
fn a_stage_is_kept_until_most_are_gone_for_long() {
    let (mut w, _, v) = planned();
    w.villages.stage[v] = 3;
    let few = (STAGE_KEPT_WITH * GROWTH_STAGES[3].asks[ASKS_GROWN]).floor() as i32;
    for _ in 0..3 * STAGE_KEPT_FOR / RISES_EVERY {
        assert_eq!(look(&mut w, v, few + 1), 3, "its hall is gone, and half of its people");
    }
    assert_eq!(look(&mut w, v, few), 3);
    w.tick += STAGE_KEPT_FOR / 2;
    assert_eq!(look(&mut w, v, few + 1), 3, "they are back in time");
    look(&mut w, v, few);
    w.tick += STAGE_KEPT_FOR;
    assert_eq!(look(&mut w, v, few), 2);
    assert_eq!(look(&mut w, v, few), 2, "one at a time");
    w.has_planners = true;
    opens(&mut w, v, MINE_WAY);
    assert!(w.has_way(v, MINE_WAY), "what was opened stays open");
}

/// A village has fewer places than there are upgrades, and no stage asks for more than it has or for more rooms than that.
#[test]
fn no_stage_asks_for_more_than_a_village_can_have() {
    for s in 1..N_STAGES {
        let open: usize = GROWTH_STAGES[..s].iter().map(|r| r.ways.len() + r.rooms.len()).sum();
        let (now, next) = (&GROWTH_STAGES[s - 1], &GROWTH_STAGES[s]);
        assert!(next.places > now.places && next.asks[ASKS_SHARE] <= 100.0);
        assert!(next.asks[ASKS_ROOMS] as i32 - 1 <= now.places && next.asks[ASKS_ROOMS] as usize <= open + 1);
        assert!(s < 3 || (now.places as usize) < open, "villages can differ");
        assert!(next.asks[ASKS_STONE] <= next.asks[ASKS_ROOMS]);
    }
}

/// What nobody there knows of counts for nothing.
#[test]
fn no_village_waits_for_what_it_cannot_have() {
    let (mut w, _, v) = planned();
    (w.has_planners, w.locks, w.villages.stage[v]) = (true, true, 3);
    w.agents.knows_of.iter_mut().for_each(|k| *k = [-1; PLACES_KNOWN]);
    let all = w.has_of_open(v).0;
    w.villages.ways[v] |= 1 << MINE_WAY | 1 << IRON_WAY;
    assert_eq!(w.has_of_open(v), (all + 2, 2));
}

#[test]
fn what_a_stage_has_not_opened_yet_is_not_begun() {
    let (mut w, _, v) = planned();
    w.give_center(v);
    assert!(!w.begin_chosen(v, WORKSHOP) && !w.opens_way(v, MINE_WAY));
    w.villages.stage[v] = 1;
    assert!(!w.begin_chosen(v, WORKSHOP) && w.begin_chosen(v, STOREROOM));
    w.has_stages = false;
    assert!(w.opens_way(v, MINE_WAY) && w.opens_room(v, WORKSHOP));
    let all = |f: &dyn Fn(&Rise) -> usize| GROWTH_STAGES.iter().map(f).sum::<usize>();
    let free = OPENINGS.iter().filter(|way| way.free).count();
    assert_eq!(all(&|r| r.ways.len()) + free, N_OPENINGS, "each way that isn't free is opened by one stage");
    assert_eq!(all(&|r| r.rooms.len()) + 1, PARTS_OF_CENTER.len(), "and each room but the hall");
}
