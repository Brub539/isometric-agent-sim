//! Holes in the ice of a frozen lake, and fishing through them.

use super::boats::{act, alone, well};
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;

/// A frozen pond right beside i, seven tiles wide, with one shoal in the middle of it.
fn frozen(seed: u64, kind: usize) -> (World, usize, usize) {
    let (mut w, i) = alone(seed);
    let side = w.map.grid.w as i32;
    let dry = |w: &World, x: i32, y: i32| {
        let all = (-4..=4).flat_map(|v| (-4..=4).map(move |u| (u, v)));
        let level = w.map.level[w.map.grid.tile(x, y).unwrap()];
        all.filter_map(|(u, v)| w.map.grid.tile(x + u, y + v)).filter(|&t| w.map.kind[t] > FRESH && w.map.level[t] == level).count() == 81
    };
    let (x, y) = (5..side - 5).flat_map(|y| (5..side - 5).map(move |x| (x, y))).find(|&(x, y)| dry(&w, x, y)).unwrap();
    for (u, v) in (-3..=3).flat_map(|v| (-3..=3).map(move |u| (u, v))) {
        let t = w.map.grid.tile(x + u, y + v).unwrap();
        (w.map.kind[t], w.tiles.ice[t], w.tiles.plant_at[t], w.tiles.trees[t]) = (FRESH, true, -1, 0.0);
    }
    let middle = w.map.grid.tile(x, y).unwrap();
    let v = &mut w.fishery.shoals;
    v.full.fill(0.0);
    (v.x[0], v.y[0], v.to[0], v.kind[0]) = (x as f64 + 0.5, y as f64 + 0.5, middle as i32, kind as u8);
    (v.full[0], v.fish[0]) = (FISH_KINDS[kind].shoal, FISH_KINDS[kind].shoal);
    (w.agents.x[i], w.agents.y[i], w.agents.tool[i]) = (x as f64 - 3.5, y as f64 + 0.5, 0.8);
    act(&mut w, i, REST);
    (w, i, middle)
}

fn fishes(w: &mut World, i: usize, ticks: i32) -> Do {
    for _ in 0..ticks {
        (w.weather, w.agents.asleep[i]) = ([0, 0], 0);
        well(w, i);
        match w.pursue(i) {
            Do::Act(next) => act(w, i, next),
            end => return end,
        }
    }
    Do::Act(REST)
}

#[test]
fn somebody_cuts_a_hole_and_catches_fish_without_a_boat() {
    let (mut w, i, middle) = frozen(3, SMALL);
    let (at, _) = w.place_for(i, FISHING).unwrap();
    assert_eq!(at, middle, "right above the fish");
    w.order(i, FISHING, at, None);
    let mut most = 0.0f64;
    for _ in 0..250 {
        if !matches!(fishes(&mut w, i, 1), Do::Act(_)) {
            break;
        }
        most = most.max(w.agents.held[i]);
    }
    assert!(w.hole_is_open(middle) && most > 1.0, "{most}");
    assert_eq!(w.agents.held_look[i], A_FISH as i8);
    assert!(w.fishery.shoals.fish[0] < FISH_KINDS[SMALL].shoal - 5.0);
}

#[test]
fn a_hole_takes_a_sharp_tool_and_serves_whoever_comes_by() {
    let (mut w, i, middle) = frozen(3, SMALL);
    w.agents.tool[i] = 0.1;
    assert!(w.ice_spot(i).is_none(), "nobody gets through with bare hands");
    w.agents.tool[i] = 0.8;
    w.order(i, FISHING, middle, None);
    fishes(&mut w, i, 60);
    assert!(w.hole_is_open(middle));
    // Somebody else has no tool, but finds the hole open.
    let j = (0..w.agents.len()).find(|&j| j != i).unwrap();
    (w.agents.energy[j], w.agents.age[j], w.agents.tool[j]) = (0.7 * w.agents.cap[j], ADULT, 0.0);
    (w.agents.x[j], w.agents.y[j]) = (w.agents.x[i] + 0.6, w.agents.y[i]);
    assert_eq!(w.ice_spot(j).map(|k| k.0), Some(middle));
    assert!(w.drinks_from(j, middle).is_some(), "and drinks there");
}

#[test]
fn a_hole_freezes_over_when_nobody_uses_it() {
    let (mut w, i, middle) = frozen(3, SMALL);
    w.order(i, FISHING, middle, None);
    fishes(&mut w, i, 60);
    let k = w.hole_at(middle).unwrap();
    assert_eq!(w.holes.open[k], 1.0, "it stays open while somebody fishes there");
    for _ in 0..(1.0 / HOLE_FREEZES) as i32 / 2 + 10 {
        act(&mut w, i, REST);
    }
    assert!(!w.hole_is_open(middle) && w.hole_at(middle).is_some(), "half frozen over");
    for _ in 0..(1.0 / HOLE_FREEZES) as i32 / 2 + 10 {
        act(&mut w, i, REST);
    }
    assert!(w.hole_at(middle).is_none());
    // The thaw takes a hole at once.
    w.order(i, FISHING, middle, None);
    fishes(&mut w, i, 60);
    assert!(w.hole_is_open(middle));
    w.tiles.ice[middle] = false;
    act(&mut w, i, REST);
    assert!(w.hole_at(middle).is_none());
}

#[test]
fn large_fish_do_not_fit_through_a_hole() {
    let (w, i, _) = frozen(3, LARGE);
    assert!(w.ice_spot(i).is_none());
}

#[test]
fn lakes_have_fish_and_they_live_through_a_hard_winter_under_the_ice() {
    let mut w = World::new(Settings { w: 192, h: 192, founders: 4, parts: EVERY_PART }, 107);
    let fresh = |w: &World| (0..w.fishery.shoals.len()).filter(|&s| w.fishery.shoals.fresh[s] && w.fishery.shoals.full[s] > 0.0).count();
    let before = fresh(&w);
    let mut iced = 0;
    for _ in 0..YEAR {
        if w.tick > YEAR / 4 {
            w.winter = HARD;
        }
        w.step(&vec![REST; w.agents.len()]);
        iced += w.fishery.iced as i32;
    }
    assert!(before > 3 && iced > DAY / 2, "{before} {iced}");
    assert_eq!(fresh(&w), before);
}
