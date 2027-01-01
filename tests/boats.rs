//! The winds of a year, and boats: what they are made of, what moves them, what they carry and what can go wrong.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::boats::{able, most_of};
use isosim_engine::world::owners::Whose;
use isosim_engine::world::Kind;

/// An island with one grown person left on it.
pub fn alone(seed: u64) -> (World, usize) {
    let set = Settings { w: 64, h: 64, founders: 6, parts: EVERY_PART };
    let mut w = World::new(set, seed);
    w.boating = true;
    w.animals.food.fill(0.0);
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    (0..w.agents.len()).filter(|&j| j != i).for_each(|j| w.agents.energy[j] = 0.0);
    (w, i)
}

/// A boat of these parts by the shore nearest to i, tied up, with i beside it.
pub fn with_boat(seed: u64, parts: [f64; BOAT_KINDS]) -> (World, usize, usize) {
    let (mut w, i) = alone(seed);
    let here = w.tile(i);
    let near = (0..w.shores.landings.len()).filter_map(|b| w.landing_near(b as i32, here));
    let l = near.min_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    let b = w.lay_keel(i, l.land as usize);
    (w.boats.parts[b], w.boats.makes[b]) = (parts, -1);
    w.launch(b);
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(l.land as usize);
    (w, i, b)
}

pub fn well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    (a.water[i], a.tired[i], a.core[i]) = (90.0, 0.2, 37.0);
    (a.energy[i], a.broth[i]) = (0.7 * a.cap[i], 0.0);
}

pub fn act(w: &mut World, i: usize, act: u8) {
    well(w, i);
    let mut acts = vec![REST; w.agents.len()];
    acts[i] = act;
    w.step(&acts);
}

/// Goes after a goal to its end. Whether it was reached.
pub fn does(w: &mut World, i: usize, goal: u8, at: usize) -> bool {
    w.order(i, goal, at, None);
    for _ in 0..1500 {
        well(w, i);
        let next = match w.pursue(i) {
            Do::Act(next) => next,
            Do::Done => return true,
            Do::Stuck => return false,
        };
        act(w, i, next);
    }
    false
}

/// A steady wind, whatever the season.
pub fn wind(w: &mut World, x: f64, y: f64) {
    (w.air.now, w.air.steady) = ([x, y], true);
}

/// Out on the open sea, some tiles from any shore, with i at the helm and somewhere to go a few tiles east.
pub fn at_sea(parts: [f64; BOAT_KINDS]) -> (World, usize, usize) {
    let (mut w, i, b) = with_boat(2, parts);
    w.agents.vessel[i] = w.boats.number[b];
    act(&mut w, i, BOARD);
    assert_eq!(w.agents.boat[i], b as i32);
    let sea = w.shores.basin[w.boat_tile(b)];
    let n = w.map.kind.len();
    let open = |t: usize| w.shores.basin[t] == sea && w.shores.out[t] >= 3;
    let from = (0..n - 6).find(|&t| (0..6).all(|k| open(t + k) && t % 64 < 58)).unwrap();
    (w.boats.x[b], w.boats.y[b]) = w.map.grid.centre(from);
    (w.agents.x[i], w.agents.y[i]) = (w.boats.x[b], w.boats.y[b]);
    (w.boats.tied[b], w.boats.helm[b], w.boats.to[b]) = (false, i as i32, from as i32 + 5);
    (w, i, b)
}

/// Tiles east and energy spent in ten ticks of an act with a wind.
fn ten_ticks(parts: [f64; BOAT_KINDS], blows: f64, act: u8, wood: f64) -> (f64, f64) {
    let (mut w, i, b) = at_sea(parts);
    w.boats.wood[b] = wood;
    let (x, mut spent) = (w.boats.x[b], 0.0);
    for _ in 0..10 {
        well(&mut w, i);
        wind(&mut w, blows, 0.0);
        let had = w.agents.energy[i];
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = act;
        w.step(&acts);
        spent += had - w.agents.energy[i];
    }
    (w.boats.x[b] - x, spent)
}

pub const PLAIN: [f64; BOAT_KINDS] = [1.0, 0.0, 0.0, 0.0, 0.0];
const SAILER: [f64; BOAT_KINDS] = [1.0, 0.0, 1.0, 0.0, 0.0];

#[test]
fn the_wind_of_autumn_blows_against_that_of_spring() {
    for seed in 0..3 {
        let (w, _) = alone(seed);
        let along = |a: (f64, f64), b: (f64, f64)| a.0 * b.0 + a.1 * b.1;
        let spring = w.wind_of(0);
        for year in 0..3 {
            let at = |quarter: i32| w.wind_of(year * YEAR + quarter * YEAR / 4);
            assert!(along(at(0), spring) > 0.9);
            assert!(along(at(2), spring) < -0.9);
            for (one, other) in [(1, 3), (3, 1)] {
                assert!(along(at(one), at(other)) < -0.4 && along(at(one), spring).abs() < 0.1);
            }
        }
    }
}

#[test]
fn gusts_come_on_top_and_the_season_still_shows() {
    let (mut w, i) = alone(1);
    let (mut sum, mut least, mut most) = (0.0, f64::MAX, f64::MIN);
    let spring = w.wind_of(0);
    for _ in 0..DAY {
        act(&mut w, i, REST);
        let now = w.air.now[0] * spring.0 + w.air.now[1] * spring.1;
        (sum, least, most) = (sum + now, least.min(now), most.max(now));
    }
    assert!(sum / DAY as f64 > 0.4, "{}", sum / DAY as f64);
    assert!(most - least > 0.3, "{least} to {most}");
}

#[test]
fn what_a_boat_can_do_follows_from_its_parts() {
    let plain = able(&PLAIN);
    assert_eq!((plain.room, plain.seats, plain.oars, plain.sails), (4.0, 2, 1, 0.0));
    let ship = able(&[3.0, 2.0, 2.0, 3.0, 0.0]);
    assert!(ship.room > 4.0 * plain.room && ship.seats == 8 && ship.oars == 7 && ship.dry > 0.3);
    assert!(most_of(MAST, 1.0) < most_of(MAST, 4.0));
    for (part, p) in BOAT_PARTS.iter().enumerate() {
        assert!(most_of(part, 9.0) == p.most as f64 && p.wood > 0.0 && p.work > 0.0, "{}", p.name);
    }
}

#[test]
fn before_the_wind_a_sail_carries_whoever_rests() {
    let (sailed, spent) = ten_ticks(SAILER, 1.0, REST, 0.0);
    let (rowed, rower) = ten_ticks(PLAIN, 0.0, ROW, 0.0);
    assert!(sailed > 2.5 && rowed > 2.0, "{sailed} {rowed}");
    let (_, idle) = ten_ticks(PLAIN, 0.0, REST, 0.0);
    assert!((spent - idle).abs() < 0.02 && rower > idle + 0.3, "{spent} {rower} {idle}");
}

#[test]
fn the_wind_helps_or_hinders_whoever_rows() {
    let far = |blows| ten_ticks(PLAIN, blows, ROW, 0.0).0;
    assert!(far(1.0) > 1.2 * far(0.0));
    assert!(far(-1.0) < 0.95 * far(0.0));
    assert!(ten_ticks(SAILER, -1.0, REST, 0.0).0 < 0.0);
    assert!(ten_ticks(PLAIN, 0.0, ROW, 4.0).0 < 0.9 * far(0.0));
}

#[test]
fn a_boat_that_nobody_tied_up_drifts_off() {
    for tied in [true, false] {
        let (mut w, i, b) = with_boat(2, PLAIN);
        let (x, y) = (w.boats.x[b], w.boats.y[b]);
        let t = w.boat_tile(b);
        let (px, py) = w.map.grid.centre(w.quay(i, b).unwrap());
        let (dx, dy) = (x - px, y - py);
        w.boats.tied[b] = tied;
        for _ in 0..100 {
            wind(&mut w, dx.signum() * (dx.abs() > 0.3) as u8 as f64, dy.signum() * (dy.abs() > 0.3) as u8 as f64);
            act(&mut w, i, REST);
        }
        assert_eq!(w.boat_tile(b) == t, tied);
    }
}

#[test]
fn somebody_builds_a_boat_sails_it_and_brings_goods_home() {
    let (mut w, i) = alone(3);
    let start = w.tile(i);
    let (at, _) = w.place_for(i, BUILD_BOAT).unwrap();
    assert!(does(&mut w, i, BUILD_BOAT, at));
    let b = w.boat_for(i).unwrap();
    assert_eq!((w.boats.parts[b], w.boats.tied[b], w.boats.len()), (PLAIN, true, 1));
    assert!(w.floats(w.boat_tile(b)));
    let (land, _) = w.place_for(i, SAIL).unwrap();
    assert!(does(&mut w, i, SAIL, land));
    assert!(w.agents.boat[i] < 0 && w.boats.tied[b]);
    w.boats.wood[b] = 3.0;
    let sea = w.shores.basin[w.boat_tile(b)];
    let back = w.landing_near(sea, start).unwrap().0.land as usize;
    assert!(does(&mut w, i, SAIL, back));
    assert_eq!(w.cargo(b), 3.0);
    let here = w.tile(i);
    let lay: f64 = w.tiles.heap_wood.iter().sum();
    assert!(does(&mut w, i, UNLOAD_BOAT, here));
    assert_eq!(w.cargo(b), 0.0);
    assert!(w.tiles.heap_wood.iter().sum::<f64>() > lay + 2.9);
}

#[test]
fn whoever_goes_along_comes_aboard_and_rows_too() {
    let (mut w, i, b) = with_boat(2, [1.0, 1.0, 0.0, 0.0, 0.0]);
    let j = (0..w.agents.len()).find(|&j| j != i && w.agents.age[j] >= ADULT).unwrap();
    (w.agents.energy[j], w.agents.died[j]) = (0.7 * w.agents.cap[j], LIVING);
    (w.agents.x[j], w.agents.y[j]) = (w.agents.x[i], w.agents.y[i]);
    w.known.set(i, j, 0.9);
    w.look_around();
    let (land, _) = w.place_for(i, SAIL).unwrap();
    w.order(i, SAIL, land, None);
    w.order(j, JOIN, w.tile(i), Some(i));
    wind(&mut w, 0.0, 0.0);
    let (mut most, mut both) = (0, 0);
    for _ in 0..600 {
        let mut acts = vec![REST; w.agents.len()];
        for k in [i, j] {
            well(&mut w, k);
            if let Do::Act(next) = w.pursue(k) {
                acts[k] = next;
            }
        }
        both += (acts[i] == ROW && acts[j] == ROW) as i32;
        w.step(&acts);
        most = most.max(w.boats.crew[b]);
        if w.agents.boat[i] < 0 && most > 0 {
            break;
        }
    }
    assert_eq!(most, 2);
    assert!(both > 20, "{both}");
    assert!(w.agents.boat[j] < 0, "still aboard");
}

#[test]
fn a_boat_grows_by_the_part_that_its_people_missed() {
    for part in [BENCH, MAST, HOLD_BELOW, ROOF, HULL] {
        let (mut w, i, b) = with_boat(2, PLAIN);
        assert_eq!(w.next_part(b), None);
        w.boats.missed[b][part] = 1.0;
        let at = w.tile(i);
        assert!(does(&mut w, i, BUILD_BOAT, at), "{part}");
        assert_eq!(w.boats.parts[b][part], PLAIN[part] + 1.0);
        assert_eq!(w.next_part(b), None);
    }
    // Two masts don't fit on so short a hull, so it has to grow longer first.
    let (mut w, _, b) = with_boat(2, SAILER);
    w.boats.missed[b][MAST] = 1.0;
    assert_eq!(w.next_part(b), Some(HULL));
}

#[test]
fn barrels_hold_more_food_in_the_same_room_and_keep_it() {
    let kept = |barrels: f64| {
        let (mut w, i, b) = with_boat(2, PLAIN);
        w.boats.barrels[b] = barrels;
        let mut held = 0.0;
        w.agents.vessel[i] = w.boats.number[b];
        for _ in 0..40 {
            let some = w.arms_full(i);
            (w.agents.held_look[i], w.agents.held[i]) = (0, some);
            act(&mut w, i, STOW);
            held = w.boats.food[b];
        }
        (0..DAY).for_each(|_| act(&mut w, i, REST));
        (held, w.boats.food[b] / held)
    };
    let (loose, some) = kept(0.0);
    let (more, most) = kept(6.0);
    assert!(more > 1.4 * loose, "{loose} {more}");
    assert!(1.0 - most < 0.6 * (1.0 - some), "{some} {most}");
}

#[test]
fn a_storm_fills_a_full_boat_and_spares_one_with_little_in_it() {
    let sinks = |wood: f64, parts| {
        let (mut w, i, b) = at_sea(parts);
        w.boats.wood[b] = wood;
        for tick in 0..400 {
            (w.weather[0], w.agents.asleep[i]) = (100, 0);
            wind(&mut w, 1.3, 1.3);
            w.boats.to[b] = w.boat_tile(b) as i32;
            act(&mut w, i, REST);
            if w.boats.number[b] < 0 {
                assert!(w.agents.boat[i] < 0 && w.events.iter().any(|e| e.kind == Kind::Sank));
                return Some(tick);
            }
        }
        None
    };
    let full = sinks(4.0, PLAIN);
    assert!(full.is_some());
    let light = sinks(0.0, PLAIN);
    assert!(light.is_none_or(|t| t > 2 * full.unwrap()), "{full:?} {light:?}");
    assert!(sinks(4.0, [3.0, 0.0, 0.0, 2.0, 0.0]).is_none_or(|t| t > 2 * full.unwrap()));
}

#[test]
fn whoever_takes_the_boat_of_others_is_a_thief() {
    for theirs in [false, true] {
        let (mut w, i, b) = with_boat(2, PLAIN);
        if theirs {
            w.boats.whose[b] = Whose::House(w.agents.house[i] + 1000).code();
        }
        w.agents.vessel[i] = w.boats.number[b];
        act(&mut w, i, BOARD);
        assert_eq!(w.agents.boat[i], b as i32);
        assert_eq!(w.events.iter().any(|e| e.kind == Kind::Pilfered), theirs);
    }
}

#[test]
fn nobody_swims_out_to_sea_after_a_boat_that_left() {
    for goal in [FISHING, LOAD_BOAT] {
        let (mut w, i, b) = with_boat(2, PLAIN);
        let at = w.tile(i);
        w.order(i, goal, at, None);
        assert!(w.vessel(i) == Some(b));
        // Off it goes, with nobody in it.
        let sea = w.shores.basin[w.boat_tile(b)];
        let out = |t: usize| w.shores.basin[t] == sea && w.shores.out[t] >= 5;
        let far = (0..w.map.kind.len()).find(|&t| out(t)).unwrap();
        (w.boats.x[b], w.boats.y[b]) = w.map.grid.centre(far);
        w.agents.held[i] = 1.0;
        for _ in 0..400 {
            well(&mut w, i);
            let Do::Act(next) = w.pursue(i) else { break };
            act(&mut w, i, next);
            assert!(!w.in_water(i, w.tile(i)));
        }
        assert!(matches!(w.pursue(i), Do::Stuck));
    }
}

#[test]
fn nobody_thinks_of_going_out_in_a_boat_that_others_are_out_in_or_about_to_take() {
    let (mut w, i, b) = with_boat(2, PLAIN);
    let j = (0..w.agents.len()).find(|&j| j != i).unwrap();
    (w.agents.energy[j], w.agents.age[j], w.agents.house[j]) = (0.7 * w.agents.cap[j], ADULT, w.agents.house[i]);
    (w.agents.x[j], w.agents.y[j]) = (w.agents.x[i], w.agents.y[i]);
    w.boats.whose[b] = isosim_engine::world::owners::Whose::House(w.agents.house[i]).code();
    assert!(w.boat_for(i) == Some(b) && w.seat_for(i, b) && !w.boat_is_out(i));
    // As many as there are seats are on their way to it.
    w.boats.crew[b] = w.able(b).seats - 1;
    let at = w.tile(j);
    w.order(j, FISHING, at, None);
    assert!(w.seats_left(b) == 1 && !w.seat_for(i, b) && w.seat_for(j, b));
    // Out it goes.
    let sea = w.shores.basin[w.boat_tile(b)];
    let far = (0..w.map.kind.len()).find(|&t| w.shores.basin[t] == sea && w.shores.out[t] >= 5).unwrap();
    (w.boats.x[b], w.boats.y[b]) = w.map.grid.centre(far);
    assert!(w.boat_for(i).is_none());
    assert!(w.boat_is_out(i) || (w.boats.x[b] - w.agents.x[i]).hypot(w.boats.y[b] - w.agents.y[i]) > KNOWS_BOATS);
}

#[test]
fn a_boat_that_nobody_came_back_for_is_anybodys() {
    let (mut w, i, b) = with_boat(2, PLAIN);
    let house = Whose::House(w.agents.house[i]).code();
    act(&mut w, i, REST);
    assert_eq!(w.boats.whose[b], house);
    w.boats.kept[b] -= BOAT_LEFT + 1;
    act(&mut w, i, REST);
    assert_eq!(w.boats.whose[b], Whose::Nobody.code());
}

#[test]
fn an_island_without_boats_has_none_and_a_steady_wind() {
    let (mut w, i) = alone(2);
    w.boating = false;
    assert!(w.place_for(i, BUILD_BOAT).is_none());
    let was = w.air.now;
    (0..50).for_each(|_| act(&mut w, i, REST));
    assert_eq!(w.air.now, was);
}

#[test]
fn a_boat_reaches_an_isle_that_nobody_can_swim_to() {
    let set = Settings { w: 192, h: 192, founders: 12, parts: EVERY_PART };
    let mut found = 0;
    for seed in 0..6 {
        let mut w = World::new(set, seed);
        w.animals.food.fill(0.0);
        let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
        (0..w.agents.len()).filter(|&j| j != i).for_each(|j| w.agents.energy[j] = 0.0);
        let home = w.map.isle[w.tile(i)];
        let here = w.tile(i);
        let sea = (0..w.shores.landings.len()).max_by_key(|&k| w.shores.landings[k].len()).unwrap();
        let near = |w: &World, t: usize| {
            let ((x, y), (u, v)) = (w.map.grid.place(t), w.map.grid.place(here));
            (x - u).pow(2) + (y - v).pow(2)
        };
        let all = w.shores.landings[sea].clone();
        let from = all.iter().filter(|l| w.map.isle[l.land as usize] == home).min_by_key(|l| near(&w, l.land as usize));
        let other = all.iter().filter(|l| w.map.isle[l.land as usize] != home).min_by_key(|l| near(&w, l.land as usize));
        let (Some(from), Some(other)) = (from, other) else { continue };
        let b = w.lay_keel(i, from.land as usize);
        (w.boats.parts[b], w.boats.makes[b]) = (SAILER, -1);
        w.launch(b);
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(from.land as usize);
        assert!(does(&mut w, i, SAIL, other.land as usize), "island {seed}");
        assert!(w.map.isle[w.tile(i)] != home && w.agents.spent[i] == 0.0);
        found += 1;
    }
    assert!(found >= 3, "only {found} with other isles");
}

#[test]
fn a_sea_current_carries_a_boat_that_nobody_rows() {
    let mut w = World::new(Settings { w: 192, h: 192, founders: 6, parts: EVERY_PART }, 1);
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    let fast = |t: &usize| w.map.driftx[*t].hypot(w.map.drifty[*t]);
    let open = (0..w.map.driftx.len()).filter(|&t| w.shores.basin[t] >= 0 && w.shores.out[t] >= 4);
    let t = open.max_by(|a, b| fast(a).total_cmp(&fast(b))).unwrap();
    let (fx, fy) = (w.map.driftx[t], w.map.drifty[t]);
    let b = w.lay_keel(i, t);
    (w.boats.parts[b], w.boats.makes[b], w.boats.sound[b], w.boats.tied[b]) = (PLAIN, -1, 1.0, false);
    let (x, y) = (w.boats.x[b], w.boats.y[b]);
    for _ in 0..40 {
        wind(&mut w, 0.0, 0.0);
        w.step(&vec![REST; w.agents.len()]);
    }
    let along = ((w.boats.x[b] - x) * fx + (w.boats.y[b] - y) * fy) / fx.hypot(fy);
    assert!(along > 0.8, "{along} tiles in 40 ticks");
}
