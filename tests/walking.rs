//! How fast people walk.

use super::squares::clearing;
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
