//! What the world promises about fields that ripen all at once at the end of summer.

use isosim_engine::agent::hands::{Food, Source};
use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

fn island() -> (World, usize) {
    let parts = (1u32 << PARTS.len()) - 1;
    let mut w = World::new(Settings { w: 64, h: 64, founders: 8, parts }, 3);
    let grows = |&f: &usize| w.plants.biomass[f] > 0.6 && w.tiles.rich[w.plants.tile[f] as usize] > 0.3;
    let f = (0..w.plants.len()).find(grows).unwrap();
    w.tick = 10;
    (w, f)
}

fn day_of(part: f64) -> i32 {
    // At noon, when everybody sees what grows.
    (part * YEAR as f64) as i32 / DAY * DAY + DAY / 2
}

#[test]
fn grain_can_be_taken_only_once_it_is_ripe_and_falls_after_its_time() {
    let (mut w, f) = island();
    let t = w.plants.tile[f] as usize;
    (w.plants.care[f], w.tiles.tilled[t]) = (1.0, 1.0);
    w.grow(f, 400.0);
    let grain = w.plants.grain[f];
    assert!(grain > 0.5, "{grain}");
    w.agents.x[0] = w.map.grid.place(t).0 as f64 + 0.5;
    w.agents.y[0] = w.map.grid.place(t).1 as f64 + 0.5;
    w.shrink_pile(t, 100.0);
    let sees = |w: &World| match w.within_reach(0, t) {
        Some((Source::Plant(_), food)) => (food.amount, food.dry),
        other => panic!("{other:?}"),
    };
    w.tick = day_of(0.3);
    let leaves = w.leaves(f);
    assert_eq!(sees(&w), (leaves, 0.0));
    w.tick = (RIPE_FROM * YEAR as f64) as i32 + 1;
    assert!(w.is_ripe());
    let ripe = w.food_on(f);
    assert!((ripe - leaves - grain).abs() < 1e-9);
    w.pick_by_hand(f, 0.5 * ripe);
    assert!((w.food_on(f) - 0.5 * ripe).abs() < 1e-9);
    // Nobody comes back for the rest.
    w.tick = (RIPE_TO * YEAR as f64) as i32;
    for _ in 0..DAY {
        w.tend_plants();
        w.tick += 1;
    }
    assert!(w.plants.grain[f] <= WITHERED, "{}", w.plants.grain[f]);
    assert!(!w.is_ripe());
}

/// Ears take from the soil what they hold and give back what falls, and only a field has any.
#[test]
fn grain_comes_out_of_the_soil() {
    let grown = |care: f64, tilled: f64, harvests: bool| {
        let (mut w, f) = island();
        w.harvests = harvests;
        let t = w.plants.tile[f] as usize;
        (w.plants.care[f], w.tiles.tilled[t]) = (care, tilled);
        w.plants.biomass[f] = 1.0;
        let rich = |w: &World| w.tiles.rich.iter().sum::<f64>();
        let (before, had) = (rich(&w), w.plants.biomass[f]);
        w.grow(f, 40.0);
        let leaves = HARVEST_NUTRIENT * (w.plants.biomass[f] - had);
        let took = before - rich(&w) - if harvests { leaves } else { w.nutrients_in(f) * (w.plants.biomass[f] - had) };
        assert!((took - HARVEST_NUTRIENT / CROP_FOOD * w.plants.grain[f]).abs() < 1e-9);
        w.plants.grain[f]
    };
    assert!(grown(0.9, 0.9, true) > 0.0);
    assert_eq!(grown(0.0, 0.9, true), 0.0);
    assert_eq!(grown(0.9, 0.0, true), 0.0);
    assert_eq!(grown(0.9, 0.9, false), 0.0);
}

#[test]
fn dry_grain_keeps_and_leaves_go_first() {
    let left = |dry: f64| {
        let (mut w, _) = island();
        let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && w.tiles.pile_look[t] < 0).unwrap();
        w.lay(t, Food { look: 0, amount: 2.0, toxin: 0.0, bitter: 0.0, dry });
        for _ in 0..DAY / 2 {
            w.rot_piles();
            w.tick += 1;
        }
        (w.tiles.pile[t], w.tiles.pile_dry[t])
    };
    let (leaves, mixed, grain) = (left(0.0), left(0.5), left(1.0));
    assert!(leaves.0 < mixed.0 && mixed.0 < grain.0, "{leaves:?} {mixed:?} {grain:?}");
    assert!(mixed.1 > 0.5 && mixed.1 <= 1.0 && leaves.1 == 0.0);
}
