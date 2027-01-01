//! Homes that people live in stand up to the weather for long. Nothing else about them changes: what is given up falls
//! as ever, and whoever breaks in has as much work as before.

use super::squares::clearing;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::squares::Plot;

/// A finished home with its household, in dry weather.
fn home(what: usize) -> (World, usize) {
    let (mut w, t) = clearing();
    (w.weather, w.tick, w.lasting) = ([0, 0], 1, true);
    w.facts = std::array::from_fn(|k| FACTS[k].value);
    let (x, y) = w.map.grid.place(t);
    let [wide, deep] = w.sizes[what].map(i32::from);
    w.put_up(what, Plot { x, y, wide, deep, way: 0 }).unwrap();
    let h = w.home_on(t).unwrap();
    (w.homes.owner[h], w.homes.kept[h]) = (w.agents.uid[0], w.tick);
    (w, h)
}

/// What so many ticks of weather take from home h.
fn worn(w: &World, h: usize, ticks: usize) -> f64 {
    let mut w = w.clone();
    let before = w.homes.strength[h];
    (0..ticks).for_each(|_| w.age_homes());
    before - w.homes.strength[h]
}

/// How many blows its door takes until it gives way.
fn blows(w: &World, h: usize, power: f64) -> usize {
    let mut w = w.clone();
    let needs = (1..).find(|_| {
        w.batter(1, h, power);
        !w.shut(h)
    });
    needs.unwrap()
}

#[test]
fn a_home_that_people_live_in_wears_so_many_times_as_slowly() {
    for (what, times) in [(A_HUT, HUT_STANDS), (A_HOUSE, HOUSE_STANDS)] {
        let (mut w, h) = home(what);
        for weather in [[0, 0], [5, 0]] {
            w.weather = weather;
            w.lasting = false;
            let before = worn(&w, h, 100);
            w.lasting = true;
            assert!(before > 0.0 && (before / worn(&w, h, 100) - w.facts[times]).abs() < 1e-6);
            w.facts[times] = 1.0;
            assert_eq!(worn(&w, h, 100), before, "1 is the weather as it was");
            w.facts[times] = FACTS[times].value;
        }
    }
}

#[test]
fn what_is_given_up_or_not_finished_falls_as_ever() {
    let (mut w, h) = home(A_HUT);
    let before = |w: &World| {
        let mut w = w.clone();
        w.lasting = false;
        worn(&w, h, 100)
    };
    let owner = w.homes.owner[h];
    w.homes.owner[h] = -1;
    assert_eq!(worn(&w, h, 100), before(&w), "nobody owns it");
    (w.homes.owner[h], w.tick) = (owner, w.homes.kept[h] + GIVEN_UP + 1);
    assert_eq!(worn(&w, h, 100), before(&w), "nobody has been there for a day");
    (w.tick, w.homes.strength[h]) = (w.homes.kept[h], HUT - 0.1);
    assert_eq!(worn(&w, h, 100), before(&w), "it isn't finished");
}

#[test]
fn breaking_in_takes_as_many_blows_as_before() {
    for what in [A_HUT, A_HOUSE] {
        for power in [0.5, 1.0, 2.5] {
            let (mut w, h) = home(what);
            let mut old = w.clone();
            old.lasting = false;
            assert_eq!(blows(&w, h, power), blows(&old, h, power), "a new door");
            // Walls that have worn to the same point carry the same door, however long that took.
            let worn_to = w.homes.strength[h] - 0.15;
            for w in [&mut w, &mut old] {
                w.homes.strength[h] = worn_to;
                w.age_homes();
            }
            assert_eq!(blows(&w, h, power), blows(&old, h, power), "a worn door");
            // And the weather never makes one stronger than it was built.
            (0..1000).for_each(|_| w.age_homes());
            assert!(w.homes.door[h] <= w.sound_door(h));
        }
    }
}

#[test]
fn whoever_lives_there_stamps_out_most_sparks() {
    let caught = |lasting: bool, lived_in: bool| {
        let (mut w, h) = home(A_HUT);
        w.lasting = lasting;
        if !lived_in {
            w.homes.owner[h] = -1;
        }
        let t = w.homes.tile[h] as usize;
        let (x, y) = w.map.grid.place(t);
        let beside = [(-1, 0), (0, -1), (2, 0), (0, 2)];
        let fire = beside.iter().filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).find(|&n| w.home_on(n).is_none()).unwrap();
        (w.fires, w.tiles.fire[fire], w.sparks) = (vec![fire as u32], 100, 20.0);
        let mut times = 0;
        for _ in 0..4000 {
            w.burn_on();
            for s in w.tiles_of(w.plot_of(h)).collect::<Vec<_>>() {
                times += (w.tiles.blaze[s] > 0.0) as usize;
            }
            w.tiles.blaze.fill(0.0);
            w.blazes.clear();
            w.homes.strength[h] = SOUND_HUT;
        }
        times
    };
    let (as_ever, kept_up, empty) = (caught(false, true), caught(true, true), caught(true, false));
    assert!(as_ever > 60, "{as_ever}");
    assert_eq!(empty, as_ever, "nobody looks after an empty one");
    let share = kept_up as f64 / as_ever as f64;
    assert!((share - FACTS[HOMES_CATCH].value).abs() < 0.15, "{share}");
}
