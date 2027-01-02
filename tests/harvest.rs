//! What the world promises about fields that ripen all at once at the end of summer.

use isosim_engine::agent::hands::{Food, Source};
use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

fn island() -> (World, usize) {
    let parts = EVERY_PART;
    let mut w = World::new(Settings { w: 64, h: 64, founders: 8, parts }, 3);
    let grows = |&f: &usize| w.plants.biomass[f] > 0.6 && w.tiles.rich[w.plants.tile[f] as usize] > 0.3;
    let f = (0..w.plants.len()).find(grows).unwrap();
    w.tick = 10;
    w.harvests = true;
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
    w.grow(f, 800.0);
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
        let took = before - rich(&w) - w.nutrients_in_leaves(f) * (w.plants.biomass[f] - had);
        assert!((took - HARVEST_NUTRIENT / CROP_FOOD / w.yields * w.plants.grain[f]).abs() < 1e-9);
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
        w.lay(t, Food { look: 0, amount: 2.0, toxin: 0.0, bitter: 0.0, dry, foul: 0.0 });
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

/// Food in the home of others is theirs: no meal and no gathering for whoever comes by, only a raid. A small child eats there when it
/// starves, and where families don't look after their children, always.
#[test]
fn nobody_eats_by_the_way_in_the_home_of_others() {
    let (mut w, _) = island();
    let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && w.shape_by_hand(5, t)).unwrap();
    let h = w.home_on(t).unwrap();
    let t = w.homes.tile[h] as usize;
    let owner = 0;
    (w.homes.owner[h], w.agents.home[owner]) = (w.agents.uid[owner], t as i32);
    w.lay(t, Food { look: 0, amount: 2.0, toxin: 0.0, bitter: 0.0, dry: 1.0, foul: 0.0 });
    let stranger = (0..w.agents.len()).find(|&i| !w.belongs(i, h)).unwrap();
    w.agents.age[stranger] = ADULT;
    assert!(w.others_larder(stranger, t));
    assert!(!w.others_larder(owner, t));
    w.agents.age[stranger] = 3 * LIFE_YEAR;
    (w.agents.energy[stranger], w.agents.broth[stranger]) = (w.agents.cap[stranger], 0.0);
    assert!(w.others_larder(stranger, t));
    w.care.table = false;
    assert!(!w.others_larder(stranger, t));
    w.care.table = true;
    w.agents.energy[stranger] = 0.2 * w.agents.cap[stranger];
    assert!(!w.others_larder(stranger, t));
    w.agents.age[stranger] = ADULT;
    w.larders = false;
    assert!(!w.others_larder(stranger, t));
}

/// Two homes of others in sight: only one with food in it is worth a raid, and it catches the eye even if it is farther off.
#[test]
fn nobody_sets_out_to_rob_a_home_of_nothing() {
    use isosim_engine::agent::{places::THEIRS_AT, senses::Senses};
    use isosim_engine::brain::notebook::Notebook;
    let (mut w, _) = island();
    let g = w.map.grid;
    let found = (0..w.map.kind.len()).find_map(|t| {
        let (x, y) = g.place(t);
        let [near, far] = [g.tile(x + 2, y)?, g.tile(x + 5, y)?];
        let flat = [t, near, far].iter().all(|&n| w.map.kind[n] == GRASS && w.home_on(n).is_none());
        (flat && w.shape_by_hand(5, near) && w.shape_by_hand(5, far)).then_some((t, near, far))
    });
    let (t, near, far) = found.unwrap();
    let homes = [near, far].map(|n| w.home_on(n).unwrap());
    for (h, owner) in homes.into_iter().zip([1, 2]) {
        w.homes.owner[h] = w.agents.uid[owner];
        w.agents.home[owner] = w.homes.tile[h] as i32;
    }
    (w.agents.x[0], w.agents.y[0]) = g.centre(t);
    (w.agents.age[0], w.agents.asleep[0], w.agents.home[0]) = (2 * ADULT, 0, -1);
    (w.agents.father[0], w.agents.mother[0]) = (-1, -1);
    w.tick = DAY / 2;
    w.look_around();
    let offered = |w: &World| {
        let mut out = Senses::default();
        w.sense(0, &mut out);
        w.sense_places(0, &Notebook::default(), &mut 1, &mut out);
        let at = out.goals[THEIRS_AT];
        (at, at >= 0 && w.worth_robbing(at as usize))
    };
    let sees = offered(&w);
    assert!(sees.0 >= 0 && !sees.1, "empty homes are seen and not worth it");
    let full = w.homes.tile[homes[1]] as usize;
    w.lay(full, Food { look: 0, amount: 2.0, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 });
    w.look_around();
    assert_eq!(offered(&w), (full as i32, true));
}

/// A field feeds whoever keeps it all summer too, but most of what care gains comes as grain at the end.
#[test]
fn a_field_gives_some_leaves_all_summer_and_most_as_grain() {
    let (mut w, f) = island();
    assert_eq!(w.summer, LEAVES_IN_SUMMER);
    let t = w.plants.tile[f] as usize;
    let wild = w.nutrients_in_leaves(f);
    (w.plants.care[f], w.tiles.tilled[t]) = (1.0, 1.0);
    let kept = w.nutrients_in_leaves(f);
    assert!(w.nutrients_in(f) < kept && kept < wild, "{kept} {wild}");
    w.tick = day_of(0.1);
    w.grow(f, 800.0);
    let had = w.plants.biomass[f];
    let grain = w.plants.grain[f];
    assert!(had > 0.6 && grain > 0.5, "{had} {grain}");
    w.summer = 0.0;
    w.plants.grain[f] = 0.0;
    w.grow(f, 800.0);
    assert!(w.plants.grain[f] > grain, "{}", w.plants.grain[f]);
}
