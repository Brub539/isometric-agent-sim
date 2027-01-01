//! Fish in open water, and how people catch, cut, salt and bring them home. And what roofs and long boats are good for.

use super::boats::{act, alone, at_sea, well, wind, with_boat, PLAIN};
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;
use isosim_engine::world::boats::able;

/// Only one shoal of this kind, right under the boat of i, which lies out at sea with rods and bait in it.
fn over(kind: usize) -> (World, usize, usize) {
    let (mut w, i, b) = at_sea(PLAIN);
    wind(&mut w, 0.0, 0.0);
    w.agents.vessel[i] = w.boats.number[b];
    (w.boats.lots[b][LOT_RODS], w.boats.lots[b][LOT_BAIT]) = (3.0, 6.0);
    let (x, y, t) = (w.boats.x[b], w.boats.y[b], w.boat_tile(b));
    let v = &mut w.fishery.shoals;
    v.full.fill(0.0);
    (v.x[0], v.y[0], v.to[0], v.kind[0]) = (x, y, t as i32, kind as u8);
    (v.full[0], v.fish[0]) = (FISH_KINDS[kind].shoal, FISH_KINDS[kind].shoal);
    (w, i, b)
}

/// Fishes on one spot for so long.
fn fishes(w: &mut World, i: usize, b: usize, ticks: i32) {
    for _ in 0..ticks {
        w.boats.to[b] = w.boat_tile(b) as i32;
        (w.boats.helm[b], w.agents.asleep[i]) = (i as i32, 0);
        let v = &mut w.fishery.shoals;
        (v.x[0], v.y[0]) = (w.boats.x[b], w.boats.y[b]);
        act(w, i, ANGLE);
    }
}

#[test]
fn shoals_keep_out_of_reach_of_the_shore_for_years() {
    for seed in 0..3 {
        let (mut w, _) = alone(seed);
        assert!(w.fishery.shoals.len() > 8, "{}", w.fishery.shoals.len());
        let start: Vec<usize> = (0..w.fishery.shoals.len()).map(|s| w.shoal_tile(s)).collect();
        for _ in 0..3000 {
            w.step(&vec![REST; w.agents.len()]);
        }
        let mut moved = 0;
        for (s, &from) in start.iter().enumerate() {
            let t = w.shoal_tile(s);
            assert!(w.shores.out[t] >= 3, "{} tiles out", w.shores.out[t]);
            moved += (t != from) as usize;
        }
        assert!(2 * moved > start.len());
    }
}

#[test]
fn a_shoal_that_was_fished_out_grows_back_in_some_years() {
    let (mut w, _, _) = over(MIDDLING);
    let full = w.fishery.shoals.full[0];
    w.fishery.shoals.fish[0] = 0.3 * full;
    let mut after = vec![];
    for tick in 1..=2 * YEAR {
        w.move_shoals();
        if tick % YEAR == 0 {
            after.push(w.fishery.shoals.fish[0] / full);
        }
    }
    assert!(after[0] > 0.45 && after[0] < 0.8 && after[1] > after[0], "{after:?}");
    w.fishery.shoals.fish[0] = 0.0;
    (0..YEAR).for_each(|_| w.move_shoals());
    assert!((0.01..0.1).contains(&(w.fishery.shoals.fish[0] / full)));
}

#[test]
fn nobody_catches_fish_without_a_boat_or_a_rod() {
    let (mut w, i, b) = over(SMALL);
    w.boats.lots[b][LOT_RODS] = 0.0;
    fishes(&mut w, i, b, 100);
    assert_eq!(w.boats.food[b], 0.0);
    w.boats.lots[b][LOT_RODS] = 1.0;
    w.agents.boat[i] = -1;
    for _ in 0..100 {
        (w.agents.x[i], w.agents.y[i]) = (w.boats.x[b], w.boats.y[b]);
        act(&mut w, i, ANGLE);
    }
    assert_eq!(w.boats.food[b], 0.0);
}

#[test]
fn bait_brings_several_times_as_many() {
    let caught = |bait: f64| {
        let (mut w, i, b) = over(SMALL);
        let had = w.fishery.shoals.fish[0];
        for _ in 0..300 {
            w.boats.lots[b][LOT_BAIT] = bait;
            w.fishery.shoals.fish[0] = had;
            fishes(&mut w, i, b, 1);
        }
        w.boats.food[b]
    };
    let (none, some) = (caught(0.0), caught(5.0));
    assert!(some > 2.5 * none && none > 0.0, "{none} {some}");
}

#[test]
fn large_fish_have_to_be_cut_up_before_anybody_can_carry_or_eat_them() {
    let (mut w, i, b) = over(LARGE);
    (w.boats.look[b], w.boats.food[b]) = (A_FISH as i8, 0.2); // for the hook
    while w.boats.whole[b] == 0.0 {
        (w.boats.lots[b][LOT_RODS], w.boats.food[b]) = (3.0, 0.2);
        fishes(&mut w, i, b, 1);
    }
    assert!((w.boats.whole[b] - FISH_KINDS[LARGE].food).abs() < 0.01);
    (w.boats.food[b], w.boats.look[b]) = (0.0, -1);
    act(&mut w, i, UNSTOW);
    assert_eq!(w.agents.held[i], 0.0);
    let ticks = |w: &World, edge: f64| {
        let mut w = w.clone();
        (w.agents.tool[i], w.agents.iron[i]) = (edge, 0.0);
        let mut n = 0;
        while w.boats.whole[b] > 0.0 {
            act(&mut w, i, GUT_FISH);
            n += 1;
        }
        assert!(w.boats.food[b] > 0.9 * FISH_KINDS[LARGE].food);
        act(&mut w, i, UNSTOW);
        assert!(w.agents.held[i] > 0.5 && w.agents.held_look[i] == A_FISH as i8);
        n
    };
    let (sharp, blunt) = (ticks(&w, 1.0), ticks(&w, 0.0));
    assert!(blunt > 2 * sharp, "{sharp} {blunt}");
}

#[test]
fn with_somebody_to_help_fewer_large_fish_get_away() {
    let lost = |crew: i32| {
        let (mut w, i, b) = over(LARGE);
        let (mut n, mut off) = (0, 0);
        for _ in 0..6000 {
            (w.boats.look[b], w.boats.food[b], w.boats.lots[b][LOT_RODS], w.boats.whole[b]) = (A_FISH as i8, 1.0, 2.0, 0.0);
            w.boats.crew[b] = crew;
            w.fishery.shoals.fish[0] = 9.0;
            w.agents.boat[i] = b as i32;
            w.use_boat(i, ANGLE);
            n += (w.boats.whole[b] > 0.0) as i32;
            off += (w.boats.lots[b][LOT_RODS] < 1.6) as i32;
            w.boats.lines[b] = 0;
        }
        off as f64 / (n + off) as f64
    };
    let (one, three) = (lost(1), lost(3));
    assert!(one > 0.3 && three < 0.6 * one, "{one} {three}");
}

#[test]
fn a_barrel_keeps_bait_fresh_and_salt_dry_and_takes_no_room() {
    let after = |barrels: f64| {
        let (mut w, i, b) = at_sea(PLAIN);
        (w.boats.barrels[b], w.boats.lots[b][LOT_RODS], w.boats.lots[b][LOT_BAIT], w.boats.lots[b][LOT_SALT]) = (barrels, 2.0, 6.0, 1.0);
        wind(&mut w, 0.0, 0.0);
        let free = w.cargo(b);
        for _ in 0..400 {
            act(&mut w, i, REST);
        }
        (w.boats.lots[b][LOT_BAIT], w.boats.lots[b][LOT_SALT], free)
    };
    let (loose, dry) = (after(0.0), after(2.0));
    assert!(loose.0 < 0.5 * dry.0 && loose.1 < 0.4 && dry.1 > 0.99, "{loose:?} {dry:?}");
    let (mut w, _, b) = with_boat(2, PLAIN);
    (w.boats.lots[b][LOT_RODS], w.boats.lots[b][LOT_SALT], w.boats.barrels[b]) = (2.0, 1.0, 3.0);
    let c = w.casks(b);
    assert_eq!((c.food, c.gear, c.salt), (1.0, true, true));
    // With one barrel there is room for no more than the rods.
    (w.boats.food[b], w.boats.look[b], w.boats.barrels[b]) = (1.0, 0, 1.0);
    let c = w.casks(b);
    assert_eq!((c.food, c.gear, c.salt), (0.0, true, false));
}

#[test]
fn salted_food_of_any_kind_keeps_for_days_and_its_salt_goes_along() {
    let kept = |salt: f64, look: i8| {
        let (mut w, i, b) = with_boat(2, PLAIN);
        w.agents.vessel[i] = w.boats.number[b];
        act(&mut w, i, BOARD);
        (w.boats.food[b], w.boats.look[b], w.boats.lots[b][LOT_SALT]) = (4.0, look, salt);
        (0..20).for_each(|_| act(&mut w, i, GUT_FISH));
        (0..DAY).for_each(|_| act(&mut w, i, REST));
        let left = w.boats.food[b] / 4.0;
        (w.agents.held[i], w.agents.held_look[i]) = (0.0, -1);
        act(&mut w, i, UNSTOW);
        (left, w.agents.brine[i])
    };
    for look in [A_FISH as i8, MEAT as i8, 0] {
        let (fresh, salted) = (kept(0.0, look), kept(1.0, look));
        assert!(fresh.0 < 0.4 && salted.0 > 0.9, "{fresh:?} {salted:?}");
        assert!(fresh.1 == 0.0 && salted.1 > 0.1);
    }
}

#[test]
fn somebody_goes_out_for_fish_by_itself_and_brings_them_home() {
    let (mut trips, mut home, mut tied) = (0, vec![], 0);
    for seed in 0..12 {
        if trips == 3 {
            break;
        }
        let (mut w, i, b) = with_boat(seed, PLAIN);
        wind(&mut w, 0.2, 0.0);
        w.weather = [0, 0];
        w.agents.tool[i] = 0.8;
        // A hut a few steps inland.
        let t = w.tile(i);
        let h = w.homes.push();
        let (x, y) = w.map.grid.place(t);
        let dry = |n: &usize| w.map.kind[*n] > FRESH && w.landing_on(*n).is_none() && w.tiles.home[*n] < 0;
        let Some(site) = (1..6).flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)]).filter_map(|(u, v)| w.map.grid.tile(x + u, y + v)).find(dry) else { continue };
        (w.homes.tile[h], w.homes.strength[h], w.homes.owner[h], w.homes.house[h]) = (site as u32, HUT, w.agents.uid[i], w.agents.house[i]);
        (w.homes.kept[h], w.homes.barrels[h]) = (w.tick, 1.0);
        (w.tiles.home[site], w.agents.home[i]) = (h as i32, site as i32);
        let Some((at, _)) = w.place_for(i, FISHING) else { continue };
        trips += 1;
        w.order(i, FISHING, at, None);
        let mut done = false;
        for _ in 0..1500 {
            (w.weather[0], w.agents.asleep[i]) = (0, 0);
            well(&mut w, i);
            match w.pursue(i) {
                Do::Act(next) => act(&mut w, i, next),
                end => {
                    done = end == Do::Done;
                    break;
                }
            }
        }
        assert!(done, "seed {seed}, step {} stage {} aboard {} held {} cask {} food {} in the boat, barrels {}, rods {}, away {:.1}, act {}, stuck {}", w.agents.goal_step[i], w.agents.seeks[i], w.agents.boat[i], w.agents.held[i], w.agents.cask[i], w.boats.food[b], w.boats.barrels[b], w.boats.lots[b][LOT_RODS], (w.boats.x[b] - w.agents.x[i]).hypot(w.boats.y[b] - w.agents.y[i]), w.agents.last_action[i], w.tick);
        assert!(w.boats.lots[b][LOT_RODS] > 0.0 && w.agents.boat[i] < 0);
        // One trip in eleven ends with the boat left untied, with or without any other rule.
        tied += w.boats.tied[b] as i32;
        home.push((w.tiles.pile[site], w.tiles.pile_look[site]));
    }
    let brought = home.iter().filter(|k| k.0 > 1.5 && k.1 == A_FISH as i8).count();
    assert!(trips == 3 && brought >= 2 && tied >= 2, "{home:?} {tied}");
}

/// A hut of i on dry ground a few steps from tile t.
fn hut_near(w: &mut World, i: usize, t: usize) -> usize {
    let (x, y) = w.map.grid.place(t);
    let dry = |n: &usize| w.map.kind[*n] > FRESH && w.landing_on(*n).is_none() && w.tiles.home[*n] < 0;
    let around = (1..6).flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)]);
    let site = around.filter_map(|(u, v)| w.map.grid.tile(x + u, y + v)).find(dry).unwrap();
    let h = w.homes.push();
    (w.homes.tile[h], w.homes.strength[h], w.homes.owner[h], w.homes.house[h]) = (site as u32, HUT, w.agents.uid[i], w.agents.house[i]);
    (w.homes.kept[h], w.tiles.home[site], w.agents.home[i]) = (w.tick, h as i32, site as i32);
    (w.tiles.pile[site], w.tiles.pile_look[site]) = (0.0, -1);
    site
}

#[test]
fn whoever_goes_out_for_fish_eats_and_drinks_first() {
    let mut went = 0;
    for seed in 0..12 {
        let (mut w, i, _) = with_boat(seed, PLAIN);
        wind(&mut w, 0.0, 0.0);
        let t = w.tile(i);
        let home = hut_near(&mut w, i, t);
        (w.tiles.pile[home], w.tiles.pile_look[home]) = (6.0, A_FISH as i8);
        let near = w.place_for(i, WATER).is_some_and(|k| w.gap_to(i, k.0) <= 8.0);
        let Some((at, _)) = w.place_for(i, FISHING).filter(|_| near) else { continue };
        let a = &mut w.agents;
        (a.water[i], a.gut[i], a.energy[i], a.tired[i], a.tool[i]) = (70.0, 0.0, 0.5 * a.cap[i], 0.1, 0.8);
        w.order(i, FISHING, at, None);
        while w.agents.boat[i] < 0 && w.tick < 600 {
            (w.weather[0], w.agents.asleep[i], w.agents.core[i]) = (0, 0, 37.0);
            let Do::Act(next) = w.pursue(i) else { break };
            let mut acts = vec![REST; w.agents.len()];
            acts[i] = next;
            w.step(&acts);
        }
        // Some find milk or berries on the way, and then the fish at home can wait.
        let a = &w.agents;
        let (water, fed) = (a.water[i], (a.energy[i] + a.broth[i]) / a.cap[i] + a.gut[i] / (GUT * a.mass[i]));
        assert!(a.boat[i] >= 0 && water > 80.0 && fed > 0.7, "seed {seed}: water {water:.0} fed {fed:.2} aboard {}", a.boat[i]);
        went += 1;
    }
    assert!(went >= 3, "{went}");
}

#[test]
fn out_on_a_lake_one_drinks_over_the_side_and_at_sea_out_of_a_bucket() {
    for (lake, pail, next) in [(true, 0.0, true), (false, 0.8, true), (false, 0.0, false)] {
        let (mut w, i, b) = over(SMALL);
        let t = w.boat_tile(b);
        w.tiles.wet[t] = lake;
        (w.agents.bucket[i], w.agents.pail[i], w.agents.water[i]) = (1.0, pail, 55.0);
        (w.agents.gut[i], w.boats.tied[b]) = (1.0, false);
        w.order(i, FISHING, t, None);
        w.agents.vessel[i] = w.boats.number[b];
        assert_eq!(matches!(w.pursue(i), Do::Act(DRINK_UP)), next, "lake {lake}, pail {pail}");
    }
}

#[test]
fn a_salted_catch_fills_the_store_once_there_is_enough_at_home() {
    for full in [true, false] {
        let (mut w, i, b) = with_boat(2, PLAIN);
        wind(&mut w, 0.0, 0.0);
        let shore = w.tile(i);
        let store = hut_near(&mut w, i, shore);
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(store);
        let v = w.dedicate(i).unwrap();
        let home = hut_near(&mut w, i, shore);
        if full {
            (w.tiles.pile[home], w.tiles.pile_look[home]) = (9.0, A_FISH as i8);
        }
        (w.boats.food[b], w.boats.look[b], w.boats.cured[b]) = (2.5, A_FISH as i8, 0.4);
        w.order(i, FISHING, shore, None);
        w.agents.seeks[i] = 22; // ashore again
        for _ in 0..300 {
            (w.weather, w.agents.asleep[i]) = ([0, 0], 0);
            well(&mut w, i);
            let Do::Act(next) = w.pursue(i) else { break };
            act(&mut w, i, next);
        }
        let salt = |w: &World, t: usize| w.homes.salt[w.tiles.home[t] as usize];
        let (there, here) = if full { (store, home) } else { (home, store) };
        assert!(w.boats.food[b] < 0.1 && w.tiles.pile[there] > 1.5 && w.agents.village[i] == v as i32, "{} {} {}", w.boats.food[b], w.tiles.pile[store], w.tiles.pile[home]);
        assert!(salt(&w, there) > 0.0 && salt(&w, here) == 0.0, "its salt goes along");
        assert!(full || w.tiles.pile[store] == 0.0);
        assert!(!full || w.agents.owed[i] > 1.0, "four fifths stay whoever's it was who brought it");
    }
}

#[test]
fn a_roof_on_a_boat_keeps_the_rain_off() {
    let wet = |roofs: f64| {
        let (mut w, i, b) = with_boat(2, [2.0, 0.0, 0.0, 0.0, roofs]);
        w.agents.vessel[i] = w.boats.number[b];
        act(&mut w, i, BOARD);
        for _ in 0..30 {
            w.weather[0] = 50;
            act(&mut w, i, REST);
        }
        (w.agents.soaked[i], w.boats.missed[b][ROOF], w.feels(i, w.tile(i), 0.0))
    };
    let (open, under) = (wet(0.0), wet(1.0));
    assert!(open.0 > 0.5 && under.0 < 0.1, "{open:?} {under:?}");
    assert!(open.1 > 0.5 && under.1 == 0.0 && under.2 > open.2 + 3.0);
}

#[test]
fn longer_boats_with_full_benches_are_faster_and_there_is_a_longest() {
    let mut last = (0.0, 0);
    for long in 1..=BOAT_PARTS[HULL].most as i32 {
        let has = able(&[long as f64, long as f64, 0.0, 0.0, 0.0]);
        let weight = has.weight + BODY_LOAD * has.oars as f64;
        let speed = World::under_oars(weight, has.oars as f64).min(HULL_SPEED * (long as f64).sqrt());
        assert!(speed > last.0 && has.seats > last.1, "{long}: {speed} after {}", last.0);
        last = (speed, has.seats);
    }
    assert!(last.1 == 15);
    let (mut w, _, b) = with_boat(2, [5.0, 5.0, 3.0, 5.0, 3.0]);
    w.boats.missed[b] = [9.0; BOAT_KINDS];
    assert_eq!(w.next_part(b), None);
}
