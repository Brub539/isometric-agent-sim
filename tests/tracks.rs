//! What the world promises about carts and tracks: what they cost, what they bring for one walk, and who they are in the way of.

use super::teams::{meadow, team};
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::owners::Whose;
use isosim_engine::world::squares::Why;
use isosim_engine::world::tracks::{Cart, Line, A_HOLE, WITH_A_TRACK, WITH_RAILS};

/// The meadow, whose home is the store of a village by now, with a mine of that village 14 tiles further on.
fn village() -> (World, usize, impl Fn(i32, i32) -> usize) {
    let (mut w, i, at) = meadow();
    (w.tracks, w.miners) = (true, true);
    w.villages.push();
    let store = at(3, 2);
    (w.villages.number[0], w.villages.tile[0]) = (1, store as u32);
    let h = w.home_on(store).unwrap();
    (w.homes.village[h], w.agents.village[i]) = (0, 0);
    w.lines.push(Line { mouth: at(17, 3) as u32, village: 1, out: 9.0, ..Line::default() });
    (w, i, at)
}

/// Its cart and its track, all of it.
fn finished(w: &mut World) {
    let path = w.way_for_track(w.lines[0].mouth as usize, w.villages.tile[0] as usize);
    for &t in &path {
        w.tiles.rails[t as usize] = 1.0;
    }
    w.lines[0].path = path;
    w.lines[0].cart = Cart { made: 1.0, ..Cart::default() };
}

fn keep_well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    (a.energy[i], a.water[i], a.core[i], a.tired[i], a.hurt[i], a.asleep[i]) = (a.cap[i], WATER_FULL, BODY_TEMPERATURE, 0.0, 0.0, 0);
}

/// i goes on until it is done. Ticks that it took.
fn work(w: &mut World, i: usize, most: i32, mut see: impl FnMut(&World)) -> Option<i32> {
    for t in 0..most {
        keep_well(w, i);
        let act = match w.pursue(i) {
            Do::Act(act) => act,
            Do::Done => return Some(t),
            Do::Stuck => return None,
        };
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = act;
        w.step(&acts);
        see(w);
    }
    None
}

fn at_store(w: &World) -> f64 {
    w.amount(Good::Iron, Spot::Home(w.villages.tile[0] as usize))
}

/// So many loads of iron at the entrance, and i on its way for one.
fn heap(w: &mut World, i: usize, loads: f64) {
    let mouth = w.lines[0].mouth as usize;
    w.lay_ore(IRONSTONE, mouth, loads, Whose::Village(1));
    w.begin_goal(i, MINE, mouth, None);
    (w.agents.seam[i], w.agents.sent[i]) = (-2 - (IRONSTONE - FIRST_LODE) as i32, true);
}

#[test]
fn a_cart_brings_a_heap_home_for_one_walk() {
    let (mut w, i, _) = village();
    finished(&mut w);
    assert_eq!(w.mine_step(0), WITH_A_TRACK);
    heap(&mut w, i, 4.0);
    let (mut seen, mut last, mut leaps) = (0, 0.0, 0);
    let took = work(&mut w, i, 900, |w| {
        let c = &w.lines[0].cart;
        leaps += ((c.along - last).abs() > LONGEST_STRIDE) as i32;
        seen += (c.load > 0.0 && c.along > 1.0) as i32;
        last = c.along;
    });
    assert!(took.is_some_and(|t| t < 500), "{took:?}");
    assert_eq!(at_store(&w), 4.0);
    assert!(seen > 20 && leaps == 0, "it is seen on its way: {seen} {leaps}");
    assert_eq!((w.lines[0].hauled, w.lines[0].cart.load, w.lines[0].cart.by), (4.0, 0.0, -1));
    // Without one the same walk brings a single load.
    let (mut b, i, _) = village();
    heap(&mut b, i, 4.0);
    let alone = work(&mut b, i, 900, |_| ()).unwrap();
    assert!(at_store(&b) <= 1.0 && took.unwrap() < 2 * alone, "{took:?} {alone}");
}

#[test]
fn an_ox_draws_more_than_one_can_push() {
    let (mut w, i, _) = village();
    finished(&mut w);
    let (p, a) = team(&mut w, i);
    w.lines[0].cart.along = w.lines[0].path.len() as f64 - 1.0;
    heap(&mut w, i, 8.0);
    let mut led = 0;
    let took = work(&mut w, i, 1200, |w| led += (w.agents.leads[i] == p as i32 && w.lines[0].cart.load > 5.0) as i32);
    assert!(took.is_some(), "{} {} at the store", w.lines[0].cart.along, at_store(&w));
    assert!(led > 20, "{led}");
    assert_eq!(at_store(&w), 8.0);
    assert!(w.animals.spent[a] > 0.0 && w.agents.leads[i] < 0, "the ox worked, and was let go");
}

#[test]
fn a_cart_and_a_track_are_made_of_wood_and_work() {
    let (mut w, i, at) = village();
    let mouth = w.lines[0].mouth as usize;
    assert_eq!(w.mine_step(0), A_HOLE);
    for t in [at(16, 5), at(4, 5)] {
        w.set_trees(t, 1.0);
    }
    w.look_again();
    w.begin_goal(i, LAY_TRACK, mouth, None);
    w.agents.sent[i] = true;
    work(&mut w, i, 600, |_| ()).unwrap();
    assert_eq!(w.mine_step(0), WITH_RAILS);
    let cart = w.lines[0].wood;
    assert!((cart - CART_WOOD).abs() < 1e-6, "{cart}");
    while w.lines[0].path.is_empty() {
        w.step(&vec![REST; w.agents.len()]);
        keep_well(&mut w, i);
    }
    let n = w.lines[0].path.len();
    assert!((12..=17).contains(&n), "{n}");
    w.begin_goal(i, LAY_TRACK, mouth, None);
    w.agents.sent[i] = true;
    let took = work(&mut w, i, 4000, |_| ());
    assert!(took.is_some() && w.is_whole(0), "{took:?}");
    let wood = w.lines[0].wood - cart;
    // Nobody finishes what is good enough for a cart.
    assert!(wood > 0.4 * TRACK_WOOD * n as f64 && wood < 1.1 * TRACK_WOOD * n as f64, "{wood} for {n} tiles");
}

#[test]
fn nobody_builds_on_a_track_and_a_worn_one_is_mended() {
    let (mut w, i, _) = village();
    finished(&mut w);
    let t = w.lines[0].path[7] as usize;
    assert_eq!(w.why_not(A_HUT, t, None), Why::Lane);
    assert!(!w.vacant(t));
    assert_eq!(w.what_tracks_want(0), vec![]);
    w.tiles.rails[t] = 0.3;
    assert!(w.is_whole(0), "it still carries a cart");
    assert_eq!(w.what_tracks_want(0), vec![(LAY_TRACK, w.lines[0].mouth as usize, -1)]);
    w.tiles.rails[t] = 0.1;
    assert!(!w.is_whole(0));
    // A cart that somebody was pushing stays where it is, with what is in it.
    w.lines[0].cart = Cart { made: 1.0, along: 3.0, lode: IRONSTONE, load: 2.0, by: w.agents.uid[i], ..Cart::default() };
    w.agents.rolls[i] = 0;
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!((w.agents.rolls[i], w.lines[0].cart.by, w.lines[0].cart.load), (-1, -1, 2.0));
}

#[test]
fn a_cart_goes_in_empty_and_comes_out_full() {
    let (mut w, mouth) = super::below::miner(COAL, 0);
    w.tracks = true;
    // A store that no track leads to, somewhere.
    let (grid, (x, y)) = (w.map.grid, w.map.grid.place(mouth));
    let far = (0..w.map.kind.len()).filter(|&t| grid.place(t).0.abs_diff(x).max(grid.place(t).1.abs_diff(y)) > 20);
    let store = { far }
        .find(|&t| {
            let plot = w.plot_for(A_HUT, t, 0);
            w.put_up(A_HUT, plot).is_ok()
        })
        .unwrap();
    let h = w.home_on(store).unwrap();
    w.villages.push();
    (w.villages.number[0], w.villages.tile[0], w.homes.village[h], w.agents.village[0]) = (1, w.homes.tile[h], 0, 0);
    (w.homes.owner[h], w.homes.house[h], w.agents.home[0]) = (7, 0, store as i32);
    w.lines.push(Line { mouth: mouth as u32, village: 1, cart: Cart { made: 1.0, ..Cart::default() }, ..Line::default() });
    // Rails wherever it digs.
    std::sync::Arc::make_mut(&mut w.below.done).iter_mut().for_each(|d| *d |= RAILS);
    let (mut deep, mut most) = (0, 0.0f64);
    work(&mut w, 0, 3000, |w| {
        let c = &w.lines[0].cart;
        deep += (c.cell >= 0) as i32;
        most = most.max(c.load);
    });
    assert!(deep > 10, "the cart was below for {deep} ticks");
    assert!(most >= 2.0, "{most} loads in it");
    // There is no track yet, so it lies at the entrance.
    assert_eq!(w.lines[0].cart.load, 0.0);
    assert!(w.ore_at(COAL, mouth) >= most, "{} of {most}", w.ore_at(COAL, mouth));
    // Somebody has left it below, with ore in it: whoever is sent for the ore brings it out.
    let first = (0..w.below.out.len()).find(|&c| w.below.out[c] == 0 && w.below.opens_to(&w.map, c) == Some(mouth)).unwrap();
    w.lines[0].path = vec![mouth as u32];
    w.tiles.rails[mouth] = 1.0;
    (w.lines[0].cart.cell, w.lines[0].cart.load, w.lines[0].cart.lode) = (first as i32, 2.0, COAL);
    let coal = (MINE, mouth, -2 - (COAL - FIRST_LODE) as i32);
    assert_eq!(w.what_tracks_want(0), vec![coal]);
    w.begin_goal(0, MINE, mouth, None);
    (w.agents.seam[0], w.agents.sent[0]) = (coal.2, true);
    work(&mut w, 0, 400, |_| ());
    assert!(w.lines[0].cart.cell < 0 && w.lines[0].cart.load == 0.0, "{:?}", w.lines[0].cart);
    // Under a fallen roof it is lost.
    std::sync::Arc::make_mut(&mut w.below.out)[first] = u8::MAX;
    (w.lines[0].cart, w.tick) = (Cart { made: 1.0, cell: first as i32, ..Cart::default() }, 0);
    w.see_to_tracks();
    assert_eq!(w.lines[0].cart.made, 0.0);
}

#[test]
fn maintainers_mend_a_worn_track() {
    let (mut w, _, at) = village();
    finished(&mut w);
    w.maintains = true;
    let mouth = w.lines[0].mouth as usize;
    assert!(!w.worn_track(0));
    w.tiles.rails[at(9, 3)] = 0.3;
    assert!(w.lines[0].path.contains(&(at(9, 3) as u32)) && w.worn_track(0));
    assert_eq!(w.what_tracks_want(0), vec![(LAY_TRACK, mouth, -1)], "without a maintainer others do it");
    w.agents.trade[0] = UPKEEP as i8;
    assert_eq!(w.what_tracks_want(0), vec![]);
}

#[test]
fn a_track_crosses_a_river_on_a_bridge_that_carries_people_too() {
    let (mut w, i, at) = village();
    for y in -2..18 {
        for x in [9, 10] {
            w.map.kind[at(x, y)] = FRESH;
        }
    }
    w.look_again();
    let path = w.way_for_track(w.lines[0].mouth as usize, w.villages.tile[0] as usize);
    let wet = path.iter().filter(|&&t| w.map.kind[t as usize] == FRESH).count();
    assert_eq!(wet, 2, "the shortest way across: {path:?}");
    for &t in &path {
        w.tiles.rails[t as usize] = if w.map.kind[t as usize] == FRESH { PEGGED } else { 1.0 };
    }
    w.lines[0].path = path.clone();
    w.lines[0].cart = Cart { made: 1.0, ..Cart::default() };
    w.set_trees(at(12, 5), 1.0);
    w.set_trees(at(13, 5), 1.0);
    w.look_again();
    w.begin_goal(i, LAY_TRACK, w.lines[0].mouth as usize, None);
    w.agents.sent[i] = true;
    assert!(work(&mut w, i, 3000, |_| ()).is_some() && w.is_whole(0));
    assert!(path.iter().all(|&t| w.map.kind[t as usize] != FRESH || w.map.floored(t as usize)));
    assert!((w.lines[0].wood - 2.0 * BRIDGE_WOOD).abs() < 1.0, "{}", w.lines[0].wood);
}

#[test]
fn a_track_goes_through_the_gate_of_a_wall() {
    let (mut w, _, _) = village();
    let (mouth, store) = (w.lines[0].mouth as usize, w.villages.tile[0] as usize);
    let free = w.way_for_track(mouth, store);
    // A wall that is only staked out, right across that way, with a gate two squares beside it.
    let mid = free[free.len() / 2] as usize;
    let (x, y) = w.map.grid.place(mid);
    let gate = w.map.grid.tile(x, y + 2).unwrap();
    w.ring_at = vec![NO_RING; w.map.kind.len()];
    for v in 0..w.map.grid.h as i32 {
        w.ring_at[w.map.grid.tile(x, v).unwrap()] = RING_WALL;
    }
    assert!(w.way_for_track(mouth, store).is_empty(), "no way around it");
    w.ring_at[gate] = RING_GATE;
    let path = w.way_for_track(mouth, store);
    assert!(path.contains(&(gate as u32)), "{path:?}");
}
