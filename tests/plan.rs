//! The plan of a village: what belongs beside what, and what is kept free.

use super::squares::clearing;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::mines::Ware;
use isosim_engine::world::squares::{Plot, Why};

/// Level ground without anything on it, with the plan in force.
fn planned() -> (World, usize, usize) {
    let (mut w, t) = clearing();
    w.on_plan = true;
    w.quarters.fill(WILD);
    w.tick = 0;
    let i = (0..w.agents.len())
        .find(|&i| w.agents.age[i] >= ADULT && w.agents.energy[i] > 0.0)
        .unwrap();
    (w, t, i)
}

/// Somebody settles near t and builds a hut: on the whole lot that the plan leaves to it, its door to the lane.
fn settle(w: &mut World, i: usize, t: usize) -> usize {
    w.begin_goal(i, SETTLE, t, None);
    let at = w.agents.goal_at[i] as usize;
    let (x, y) = w.map.grid.place(at);
    let first = y.rem_euclid(BLOCK_DEEP) == 1;
    let plot = Plot {
        x: x - (x % BLOCK_WIDE - 1) % LOT,
        y: if first { y } else { y - 1 },
        wide: LOT,
        deep: LOT,
        way: if first { 2 } else { 0 },
    };
    w.put_up(A_HUT, plot).unwrap();
    let h = w.home_on(at).unwrap();
    (w.homes.owner[h], w.homes.kept[h]) = (w.agents.uid[i], w.tick);
    at
}

#[test]
fn homes_stand_in_rows_at_the_lane_and_leave_it_free() {
    let (mut w, t, i) = planned();
    let homes: Vec<usize> = (0..6).map(|_| settle(&mut w, i, t)).collect();
    for &at in &homes {
        let (_, y) = w.map.grid.place(at);
        assert!(!w.in_lane(at), "no home in a lane");
        assert!(matches!(y.rem_euclid(BLOCK_DEEP), 1 | 4), "it stands at the lane");
        let plot = w.plot_of(w.home_on(at).unwrap());
        assert!(
            plot.front().all(|(x, y)| w.lane_in_use(w.map.grid.tile(x, y).unwrap())),
            "its door looks at the lane"
        );
        assert_eq!(w.meant_for(at), HOMES_HERE);
        assert_eq!(
            w.could_be(w.home_on(at).unwrap()),
            HOUSE,
            "there is room for a house on each lot"
        );
    }
    let quarters: std::collections::HashSet<(i32, i32)> = homes
        .iter()
        .map(|&t| w.map.grid.place(t))
        .map(|(x, y)| (x / BLOCK_WIDE, y / BLOCK_DEEP))
        .collect();
    assert!(quarters.len() <= 2, "six homes fill one quarter or two: {quarters:?}");
}

#[test]
fn gardens_lie_among_homes_and_neither_takes_a_lane() {
    let (mut w, t, i) = planned();
    let home = settle(&mut w, i, t);
    for _ in 0..50 {
        w.till(home, 1.0);
    }
    assert!(!w.is_field(home), "no bed where somebody lives");
    let lane = (0..w.map.kind.len()).find(|&n| w.lane_in_use(n) && w.map.kind[n] > FRESH).unwrap();
    for _ in 0..50 {
        w.till(lane, 1.0);
    }
    assert!(
        !w.is_field(lane) && !w.takes_trees(lane),
        "nothing is dug in a lane, and no trees are set there"
    );
    assert_eq!(w.why_not(A_HUT, lane, None), Why::Lane);
    // What is free in the same quarter can be a garden, and no home is begun on it.
    let (x, y) = w.map.grid.place(home);
    let lot = |x: i32| (x % BLOCK_WIDE - 1) / LOT;
    let free = (0..w.map.kind.len())
        .find(|&n| {
            let (u, v) = w.map.grid.place(n);
            let same = u / BLOCK_WIDE == x / BLOCK_WIDE && v / BLOCK_DEEP == y / BLOCK_DEEP;
            same && lot(u) != lot(x) && w.may_till(n) && w.map.kind[n] > FRESH
        })
        .unwrap();
    for _ in 0..50 {
        w.till(free, 1.0);
    }
    assert_eq!((w.is_field(free), w.meant_for(free)), (true, HOMES_HERE));
    assert_ne!(w.why_not(A_HUT, free, None), Why::Free);
    // A field that is begun fills its quarter, and nobody builds there.
    let bed = (0..w.map.kind.len())
        .find(|&n| w.meant_for(n) == WILD && !w.in_lane(n) && w.map.kind[n] > FRESH)
        .unwrap();
    for _ in 0..50 {
        w.till(bed, 1.0);
    }
    assert_eq!((w.is_field(bed), w.meant_for(bed)), (true, FIELDS_HERE));
    assert_ne!(w.why_not(A_HUT, bed + 1, None), Why::Free);
}

#[test]
fn a_wall_goes_to_the_edge_of_the_village_and_leaves_the_crossings_open() {
    let (mut w, t, i) = planned();
    settle(&mut w, i, t);
    for n in (0..w.map.kind.len()).filter(|&n| w.on_edge(n)) {
        let (x, y) = w.map.grid.place(n);
        assert!(x % BLOCK_WIDE != 0 || y % BLOCK_DEEP != 0, "a crossing is a way out");
    }
    w.begin_goal(i, WALL, t, None);
    let at = w.agents.goal_at[i] as usize;
    assert!(w.on_edge(at) && !w.before_a_door(at));
}

#[test]
fn a_load_put_down_in_a_lane_or_a_field_lands_beside_it() {
    let (mut w, t, i) = planned();
    settle(&mut w, i, t);
    let lane = (0..w.map.kind.len())
        .filter(|&n| w.lane_in_use(n) && w.map.kind[n] > FRESH)
        .min_by_key(|&n| n.abs_diff(t))
        .unwrap();
    let there = w.puts_it(Ware::Wood, lane);
    assert!(!w.lane_in_use(there) && !w.before_a_door(there));
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(lane);
    (w.agents.load[i], w.agents.rock[i], w.agents.ore[i]) = (1.0, false, false);
    w.put_down(i);
    assert_eq!((w.tiles.heap_wood[lane], w.tiles.heap_wood[there]), (0.0, 1.0));
}

#[test]
fn homes_that_stand_together_get_a_green_and_lose_it_with_them() {
    let (mut w, t, i) = planned();
    let homes: Vec<usize> = (0..7).map(|_| settle(&mut w, i, t)).collect();
    w.look_over_quarters();
    assert_eq!(w.quarters.iter().filter(|&&q| q == GREEN).count(), 1);
    for &at in &homes {
        let h = w.home_on(at).unwrap();
        w.homes.strength[h] = 1e-9;
    }
    w.homes.owner.fill(-1);
    w.age_homes();
    w.look_over_quarters();
    assert!(w.quarters.iter().all(|&q| q != GREEN && q != HOMES_HERE));
}

#[test]
fn graves_lie_well_away_and_are_found_again() {
    let (mut w, t, i) = planned();
    let home = settle(&mut w, i, t);
    let first = w.quarter_for(GRAVES, home).unwrap();
    assert_eq!(w.meant_for(first), GRAVES);
    let ((x, y), (u, v)) = (w.map.grid.place(home), w.map.grid.place(first));
    assert!((x - u).abs().max((y - v).abs()) >= BLOCK_DEEP, "not beside the home");
    assert_eq!(w.quarter_for(GRAVES, home), Some(first), "the next one goes to the same place");
    w.look_over_quarters();
    assert_eq!(w.meant_for(first), GRAVES, "it stays though nobody lives there");
    w.give_up_quarter(first);
    assert_eq!(w.meant_for(first), WILD);
}

#[test]
fn a_home_given_up_before_it_was_a_hut_falls_fast_and_an_empty_hut_is_moved_into() {
    let (mut w, t, i) = planned();
    let (one, two) = (settle(&mut w, i, t), settle(&mut w, i, t));
    let (h, k) = (w.home_on(one).unwrap(), w.home_on(two).unwrap());
    (w.homes.strength[h], w.homes.strength[k]) = (1.5, 1.5);
    w.homes.owner[k] = -1;
    w.age_homes();
    assert!(1.5 - w.homes.strength[k] > 4.0 * (1.5 - w.homes.strength[h]));
    assert!(w.loose_wood(two).is_some() && w.loose_wood(one).is_none());
    w.homes.strength[k] = SOUND_HUT;
    assert!(w.loose_wood(two).is_none(), "a sound hut is left for whoever moves in");
    w.begin_goal(i, SETTLE, t, None);
    assert_eq!(w.agents.goal_at[i], two as i32);
}

#[test]
fn whoever_has_begun_a_home_goes_on_with_it_and_begins_no_other_close_by() {
    let (mut w, t, i) = planned();
    w.begin_goal(i, SETTLE, t, None);
    let at = w.agents.goal_at[i] as usize;
    let begin = |w: &mut World, at: usize| {
        let (x, y) = w.map.grid.place(at);
        let way = if y.rem_euclid(BLOCK_DEEP) == 1 { 2 } else { 0 };
        w.put_up(A_WINDBREAK, Plot { x, y, wide: 1, deep: 1, way }).unwrap();
        w.home_on(at).unwrap()
    };
    let h = begin(&mut w, at);
    (w.homes.owner[h], w.homes.kept[h]) = (w.agents.uid[i], w.tick);
    (w.homes.family[h], w.homes.house[h]) = (w.agents.line[i], w.agents.house[i]);
    w.agents.home[i] = at as i32;
    let (x, y) = w.map.grid.place(at);
    let beside = w.map.grid.tile(x + 3, y).unwrap();
    w.begin_goal(i, SETTLE, beside, None);
    assert_eq!(w.agents.goal_at[i], at as i32, "its own comes first");
    w.homes.strength[h] = SOUND_HUT;
    w.begin_goal(i, SETTLE, beside, None);
    assert_ne!(w.agents.goal_at[i], at as i32, "a hut is a home that one can leave");
    // One that others have given up is taken over before a new one is begun.
    (w.homes.strength[h], w.homes.owner[h], w.agents.home[i]) = (WINDBREAK, -1, -1);
    w.begin_goal(i, SETTLE, beside, None);
    assert_eq!(w.agents.goal_at[i], at as i32);
}

#[test]
fn a_pen_takes_open_land_and_no_lane_that_leads_anywhere() {
    let (mut w, t, i) = planned();
    let home = settle(&mut w, i, t);
    (w.agents.home[i], w.agents.house[i]) = (home as i32, 1);
    w.map.kind.iter_mut().filter(|k| **k > FRESH).for_each(|k| *k = GRASS);
    let used: Vec<usize> = (0..w.map.kind.len()).filter(|&n| w.lane_in_use(n)).collect();
    let p = w.lay_out_pen(i).expect("room for a pen near the home");
    let plot = w.pens[p].plot;
    let tiles: Vec<usize> = plot.squares().map(|(x, y)| w.map.grid.tile(x, y).unwrap()).collect();
    assert!(tiles.iter().all(|n| !used.contains(n)), "the lanes of the village stay free");
    assert!(tiles.iter().all(|&n| w.in_lane(n) || w.meant_for(n) == PENS));
    assert!(tiles.iter().all(|&n| w.why_not(A_HUT, n, None) != Why::Free && !w.may_till(n)));
    // A family that is gone leaves the ground to others.
    w.agents.energy.iter_mut().for_each(|e| *e = 0.0);
    w.tick = 0;
    w.forget_pens();
    assert!(tiles.iter().all(|&n| w.meant_for(n) == WILD));
}

#[test]
fn a_village_keeps_ground_for_pens_and_the_next_family_finds_it() {
    let (mut w, t, i) = planned();
    w.map.kind.iter_mut().filter(|k| **k > FRESH).for_each(|k| *k = GRASS);
    let homes: Vec<usize> = (0..7).map(|_| settle(&mut w, i, t)).collect();
    w.look_over_quarters();
    let kept = |w: &World| w.quarters.iter().filter(|&&q| q == PENS).count();
    assert_eq!(kept(&w), 2, "two quarters, one behind the other");
    (w.agents.home[i], w.agents.house[i]) = (homes[0] as i32, 1);
    let p = w.lay_out_pen(i).expect("room for a pen");
    let plot = w.pens[p].plot;
    let on_it = |w: &World, s: (i32, i32)| w.map.grid.tile(s.0, s.1).is_some_and(|n| w.in_lane(n) || w.meant_for(n) == PENS);
    assert!(plot.squares().all(|s| on_it(&w, s)), "it goes where the village keeps ground");
    w.look_over_quarters();
    assert_eq!(kept(&w), 4, "and the village keeps another piece for the next");
    w.pens[p].house = -1;
    w.quarters.iter_mut().filter(|q| **q == GREEN).for_each(|q| *q = WILD);
    w.homes.strength.fill(0.0);
    w.look_over_quarters();
    assert_eq!(kept(&w), 0, "where no village is left the ground is anybody's");
}
