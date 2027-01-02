//! How fast people walk.

use super::squares::clearing;
use isosim_engine::agent::senses::Senses;
use isosim_engine::brain::lean;
use isosim_engine::brain::packed::Packed;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;

/// How far somebody at this goal gets in a tick on open grass, at the old pace and at the brisk one.
fn strides(goal: u8) -> [f64; 2] {
    let (mut w, t) = clearing();
    w.begin_goal(0, goal, t, None);
    [1.0, 3.0].map(|walks_at| {
        w.walks_at = walks_at;
        w.stride(0, GRASS)
    })
}

#[test]
fn people_walk_briskly_about_their_own_business() {
    for goal in [WATER, MEAL, GATHER, TEND, SETTLE, FIREWOOD, CARRY, TOOL, VISIT, IDLE] {
        let [old, brisk] = strides(goal);
        assert!(old > 0.0 && (brisk / old - 3.0).abs() < 1e-9, "{}", GOAL_KINDS[goal as usize].0);
    }
}

#[test]
fn whoever_hunts_fights_or_flees_is_as_fast_as_before() {
    for goal in [CHASE, ATTACK, RAID, EXPLORE, DRIVE, BRING_ANIMAL] {
        let [old, brisk] = strides(goal);
        assert_eq!(old, brisk, "{}", GOAL_KINDS[goal as usize].0);
    }
}

#[test]
fn nobody_steps_over_a_whole_tile() {
    let (mut w, t) = clearing();
    w.begin_goal(0, WATER, t, None);
    w.walks_at = 50.0;
    assert_eq!(w.stride(0, GRASS), LONGEST_STRIDE);
}

#[test]
fn a_brisk_pace_is_for_everybody_from_the_start() {
    let set = Settings { w: 32, h: 32, founders: 4, parts: EVERY_PART };
    assert_eq!(World::new(set, 1).walks_at, BRISK);
}

/// What a head that wants nothing in particular makes of the store so many tiles off, and of a friend four times as far.
fn leanings(minds: f32) -> [f32; CHOICES] {
    let mut s = Senses::default();
    (s.goals[STORE_AT], s.goals[FRIEND_AT], s.goals[AT_IT]) = (1, 2, 3);
    for (q, tiles) in [(STORE_AT, 4.0), (FRIEND_AT, 16.0), (AT_IT, 20.0)] {
        s.places[q][P_NEAR] = 6.0 / (6.0 + tiles);
    }
    let mut bent = [0.0; SORTS + 2];
    bent[SORTS] = minds;
    let mut likes = [0.0; CHOICES];
    lean(&mut likes, &bent, &Packed::new(&s));
    likes
}

#[test]
fn of_two_things_to_do_the_nearer_one_is_sooner_chosen() {
    let likes = leanings(0.2);
    let of = |q: usize| OPTIONS.iter().position(|o| o.1 == q).map(|c| likes[c]).unwrap();
    assert!((of(STORE_AT) + 0.8).abs() < 1e-3, "{}", of(STORE_AT));
    assert!((of(FRIEND_AT) + 3.2).abs() < 1e-3, "{}", of(FRIEND_AT));
    assert_eq!(of(0), 0.0);
}

#[test]
fn what_is_begun_or_asked_for_is_not_measured_by_the_way() {
    let likes = leanings(0.2);
    assert_eq!(likes[GO_ON], 0.0);
    assert!((FIRST_OFFER..CHOICES).all(|c| likes[c] == 0.0));
    assert!(leanings(0.0).iter().all(|&v| v == 0.0));
}

#[test]
fn whoever_needs_wood_first_minds_the_way_to_it() {
    let (mut w, t) = clearing();
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    w.minds_way = 0.3;
    (0..w.map.kind.len()).for_each(|n| w.set_trees(n, 0.0));
    let (x, y) = w.map.grid.place(t);
    let tree = w.map.grid.tile(x + 4, y).unwrap();
    w.set_trees(tree, 1.0);
    (w.agents.load[0], w.agents.rock[0]) = (0.0, false);
    let far = w.way_for_wood(0);
    assert!((4.0..=8.5).contains(&far), "there and back: {far}");
    w.agents.load[0] = 1.0;
    assert_eq!(w.way_for_wood(0), 0.0);
    let mut bent = [0.0; SORTS + 2];
    bent[SORTS + 1] = 2.0;
    let mut likes = [0.0; CHOICES];
    lean(&mut likes, &bent, &Packed::new(&Senses::default()));
    let of = |goal: u8| OPTIONS.iter().position(|&o| o == (goal, 0)).map(|c| likes[c]).unwrap();
    assert_eq!((of(LIGHT_FIRE), of(MEAL)), (-2.0, 0.0));
}
