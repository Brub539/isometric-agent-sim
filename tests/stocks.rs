//! What the world promises about water that is carried and fire that gets away.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

/// Dry level grass, five by five, with somebody in the middle and nobody else anywhere.
fn meadow(without: u32) -> (World, usize) {
    (1..).find_map(|seed| meadow_on(seed, without)).unwrap()
}

fn meadow_on(seed: u64, without: u32) -> Option<(World, usize)> {
    let set = Settings { w: 64, h: 64, founders: 8, parts: EVERYTHING & !without };
    let mut w = World::new(set, seed);
    let square = |w: &World, t: usize| -> Vec<Option<usize>> {
        let (x, y) = w.map.grid.place(t);
        let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy)));
        around.map(|(x, y)| w.map.grid.tile(x, y)).collect()
    };
    let flat = |&t: &usize| {
        square(&w, t)
            .iter()
            .all(|n| n.is_some_and(|n| w.map.kind[n] == GRASS && w.map.level[n] == w.map.level[t]))
    };
    let t = (0..w.map.kind.len()).find(flat)?;
    for n in square(&w, t).into_iter().flatten() {
        (w.tiles.grass[n], w.tiles.moist[n]) = (1.0, 0.0);
    }
    for i in 0..w.agents.len() {
        w.agents.energy[i] = if i == 0 { w.agents.cap[0] } else { 0.0 };
    }
    for a in 0..w.animals.len() {
        w.animals.food[a] = 0.0;
    }
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    w.agents.age[0] = ADULT + 1;
    w.weather = [0, 0];
    w.look_again();
    Some((w, t))
}

fn burnt(w: &World) -> usize {
    w.blazes.len()
}

#[test]
fn dry_grass_carries_a_fire_and_wet_ground_and_rain_do_not() {
    let spreads = |without: u32, moist: f64, storm: i32| {
        let (mut w, t) = meadow(without);
        w.tiles.moist.fill(moist);
        w.weather[0] = storm;
        w.set_ablaze(t);
        (0..15).for_each(|_| w.burn_on());
        burnt(&w)
    };
    assert!(spreads(0, 0.0, 0) > 1);
    assert_eq!((spreads(0, 0.7, 0), spreads(0, 0.0, 10)), (0, 0));
    // Without this part of the world no fire gets away from a hearth.
    let (mut w, t) = meadow(STOCKS);
    w.tiles.fire[t] = 400;
    w.fires.push(t as u32);
    (0..400).for_each(|_| w.burn_on());
    assert_eq!(w.blazes.len(), 0);
}

#[test]
fn a_pail_of_water_puts_out_one_tile_and_keeps_it_from_burning() {
    let (mut w, t) = meadow(0);
    w.set_ablaze(t);
    (0..5).for_each(|_| w.burn_on());
    assert!(w.tiles.blaze[t] > 0.3);
    let others = w.blazes.len() - 1;
    (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
    assert!(w.possible(0)[POUR as usize]);
    w.pour(0, t);
    assert_eq!(w.agents.pail[0], 0.0);
    (0..10).for_each(|_| w.burn_on());
    assert_eq!(w.tiles.blaze[t], 0.0);
    assert!(w.dryness(t) < 0.6 && w.dryness(t) < 0.7 * w.dryness(t + 2));
    // It does nothing for the tiles beside it.
    assert!(others == 0 || !w.blazes.is_empty());
    assert!(!w.possible(0)[POUR as usize]);
}

#[test]
fn a_fire_takes_grass_leaves_ash_and_burns_whoever_stands_in_it() {
    let (mut w, t) = meadow(0);
    let (grass, rich) = (w.tiles.grass[t], w.tiles.rich[t]);
    w.set_ablaze(t);
    while w.tiles.blaze[t] > 0.0 {
        w.burn_on();
    }
    assert!(w.tiles.grass[t] < 0.4 * grass && w.tiles.rich[t] > rich);
    assert!(w.agents.hurt[0] > 0.1);
}

#[test]
fn a_home_burns_down_unless_somebody_pours() {
    let left = |pails: usize| {
        let (mut w, t) = meadow(0);
        w.agents.home[0] = t as i32;
        while w.roof(t) < HOUSE {
            w.build(0, t);
        }
        w.set_ablaze(t);
        for k in 0..200 {
            if k % 10 == 5 && k / 10 < pails {
                (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
                w.pour(0, t);
            }
            w.burn_on();
        }
        w.roof(t)
    };
    assert!(left(0) < 0.1);
    assert!(left(3) > 0.6 * HOUSE);
}

#[test]
fn water_is_heavy_and_nobody_fills_a_pail_it_does_not_have() {
    let (mut w, t) = meadow(0);
    let can = w.possible(0);
    assert!(!can[DIP as usize] && !can[POUR as usize] && !can[HOLLOW as usize]);
    let light = w.stride(0, GRASS);
    (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
    assert!(w.stride(0, GRASS) < 0.95 * light);
    // It can be drunk far from any water.
    w.agents.water[0] = 50.0;
    assert!(w.possible(0)[DRINK_UP as usize]);
    w.drink(0, t);
    assert!(w.agents.water[0] > 50.0 && w.agents.pail[0] < 1.0);
}

#[test]
fn water_over_a_wall_saves_its_wood_from_a_fire_outside() {
    let left = |poured: bool| {
        let (mut w, t) = meadow(0);
        let (x, y) = w.map.grid.place(t);
        let (wall, fire) = (w.map.grid.tile(x + 1, y).unwrap(), w.map.grid.tile(x + 2, y).unwrap());
        w.pile_up(wall, 2.0, 0.0, false, None);
        w.tiles.grass.fill(0.0);
        w.tiles.fire[fire] = 400;
        w.fires.push(fire as u32);
        w.tick = 1; // no weather meanwhile
        for k in 0..100 {
            if poured && k == 0 {
                (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
                assert_eq!(w.pours_at(t), wall);
                w.pour(0, t);
            }
            w.age_works();
        }
        w.works.wood[0]
    };
    assert!(left(false) < 1.1);
    assert!(left(true) > 1.6);
}
