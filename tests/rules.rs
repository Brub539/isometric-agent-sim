//! What the rules of the world promise.

use isosim_engine::brain::{genome, WHOLE};
use isosim_engine::constants::*;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::planner::Planner;
use isosim_engine::rng::Rng;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

fn world(founders: usize, without: u32) -> World {
    let set = Settings { w: 32, h: 32, shape: 0, founders, parts: EVERYTHING & !without };
    World::new(set, 3)
}

/// Puts the first few foragers on one tile of grass, grown, full and well, and everyone else out of
/// the world.
fn meet(w: &mut World, n: usize) -> usize {
    w.animals.food.fill(0.0);
    let t = (0..w.map.kind.len())
        .find(|&t| w.map.kind[t] == GRASS && w.map.level[t] == w.map.level[t + 1])
        .unwrap();
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    for i in 0..w.agents.len() {
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
        w.agents.genes[i] = [0.5; N_GENES];
        w.agents.age[i] = 25 * LIFE_YEAR;
        w.agents.frailty[i] = 0.0;
        w.resize(i);
        w.agents.energy[i] = if i < n { 0.9 * w.agents.cap[i] } else { 0.0 };
        w.agents.water[i] = WATER_FULL;
        w.agents.held_look[i] = -1;
    }
    w.step(&vec![REST; w.agents.len()]);
    t
}

fn hold(w: &mut World, i: usize, amount: f64) {
    (w.agents.held_look[i], w.agents.held[i]) = (0, amount);
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_same_seed_gives_the_same_history() {
    let live = |seed: u64| {
        let set = Settings { w: 32, h: 32, shape: 0, founders: 30, parts: EVERYTHING };
        let mut planner = Planner::new(seed, [u32::MAX; 2], 1.0);
        let (mut w, mut acts) = (World::new(set, seed), vec![]);
        for _ in 0..600 {
            planner.decide(&w, &mut acts);
            w.step(&acts);
        }
        (w.agents.energy, w.plants.biomass, w.tiles.moist, w.next_uid)
    };
    assert_eq!(live(4), live(4));
    assert_ne!(live(4), live(5));
}

#[test]
fn bodies_stay_within_their_limits() {
    let mut dice = Rng::from_seed(1);
    let mut w = world(40, 0);
    for _ in 0..2000 {
        let acts: Vec<u8> = (0..w.agents.len())
            .map(|i| {
                let can = w.possible(i);
                Some(dice.below(N_ACTIONS)).filter(|&a| can[a]).unwrap_or(0) as u8
            })
            .collect();
        w.step(&acts);
        let a = &w.agents;
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
            assert!(a.energy[i] <= a.cap[i] + 1e-9 && a.hurt[i] < 1.0 && a.age[i] < MAX_AGE);
            assert!(
                (0.0..=WATER_FULL).contains(&a.water[i]) && a.gut[i] <= GUT * a.mass[i] + HANDFUL
            );
            assert!(
                (0..w.set.w).contains(&(a.x[i] as usize))
                    && (0..w.set.h).contains(&(a.y[i] as usize))
            );
        }
    }
}

#[test]
fn every_need_can_kill() {
    type Harm = fn(&mut World);
    let deaths: [(u8, Harm); 5] = [
        (STARVED, |w| w.agents.energy[0] = 0.01),
        (THIRST, |w| (w.agents.water[0], w.agents.hurt[0]) = (0.0, 0.995)),
        (EXPOSURE, |w| (w.agents.core[0], w.agents.hurt[0]) = (30.0, 0.995)),
        (POISONED, |w| (w.agents.poison[0], w.agents.hurt[0]) = (3.0, 0.995)),
        (ILLNESS, |w| (w.agents.sick[0], w.agents.hurt[0]) = (100, 0.9995)),
    ];
    for (why, harm) in deaths {
        let mut w = world(1, AGEING);
        meet(&mut w, 1);
        harm(&mut w);
        w.step(&[REST]);
        assert_eq!(w.agents.died[0], why);
    }
}

#[test]
fn nobody_outlives_the_oldest_age() {
    let mut w = world(1, 0);
    meet(&mut w, 1);
    w.agents.age[0] = MAX_AGE - 1;
    w.step(&[REST]);
    assert_eq!(w.agents.died[0], OLD);
}

#[test]
fn every_direction_is_equally_fast() {
    for a in 1..9 {
        let mut w = world(1, 0);
        w.map.level.fill(1);
        w.map.kind.fill(GRASS);
        w.tiles.wet.fill(false);
        meet(&mut w, 1);
        let start = (16.5, 16.5);
        (w.agents.x[0], w.agents.y[0]) = start;
        w.step(&[a]);
        let (dx, dy) = (w.agents.x[0] - start.0, w.agents.y[0] - start.1);
        let there = |d: f64, step: i32| (d * step as f64 > 0.0) || step == 0 && d.abs() < 1e-9;
        assert!(there(dx, STEP_X[a as usize]) && there(dy, STEP_Y[a as usize]));
        assert!((w.agents.moved[0] - (dx * dx + dy * dy).sqrt()).abs() < 1e-3);
    }
}

#[test]
fn food_is_never_made_by_handling_it() {
    let mut w = world(2, AGEING);
    let t = meet(&mut w, 2);
    let all = |w: &World| {
        w.agents.held.iter().sum::<f64>() + w.agents.gut.iter().sum::<f64>() + w.tiles.pile[t]
    };
    hold(&mut w, 0, 0.8);
    w.agents.energy[1] *= 0.2;
    let before = all(&w);
    w.give(0);
    assert!(
        near(all(&w), before) && w.agents.gut[1] > 0.0 && w.agents.helped[1] == w.agents.uid[0]
    );
    w.hit(1);
    assert!(near(all(&w), before) && w.agents.held[1] > 0.0 && w.agents.held[0] == 0.0);
    assert!(
        w.agents.hurt[0] > w.agents.hurt[1] && w.agents.hurt[1] > 0.0,
        "the struck strikes back"
    );
    w.drop_held(1);
    assert!(near(all(&w), before) && w.tiles.pile[t] > 0.0);
}

#[test]
fn a_child_gets_its_genes_from_two_parents_who_pay() {
    let mut w = world(2, AGEING | DISEASE);
    meet(&mut w, 2);
    (w.agents.female[0], w.agents.female[1]) = (true, false);
    (w.agents.genes[0], w.agents.genes[1]) = ([0.45; N_GENES], [0.55; N_GENES]);
    (w.agents.pregnant[0], w.agents.pregnant[1]) = (0, 0);
    (w.agents.rest[0], w.agents.rest[1]) = (0, 0);
    w.court();
    let before = w.agents.energy[1];
    w.conceive();
    assert_eq!(w.agents.pregnant[0], PREGNANCY);
    assert!(near(before - w.agents.energy[1], FATHER_COST));
    w.agents.pregnant[0] = 1;
    w.deliver();
    let c = w.agents.born.iter().position(|&b| b == 1).unwrap();
    let a = &w.agents;
    assert_eq!((a.mother[c], a.father[c], a.line[c], a.age[c]), (a.uid[0], a.uid[1], a.line[0], 0));
    assert!(a.genes[c].iter().filter(|&&g| g == 0.45 || g == 0.55).count() >= 4);
}

#[test]
fn a_home_is_built_warms_shelters_and_passes_to_a_child() {
    let mut w = world(2, AGEING | WEATHER);
    let t = meet(&mut w, 2);
    (w.agents.mother[1], w.agents.line[1]) = (w.agents.uid[0], w.agents.line[0]);
    let outside = w.feels(0, t, 0.0);
    for _ in 0..200 {
        w.build(0, t);
    }
    let h = w.home_on(t).unwrap();
    assert_eq!(w.homes.strength[h], HOUSE);
    assert!(w.feels(0, t, 0.0) - outside >= 0.9 * HOME_WARMTH * HOUSE);
    assert!(!w.can_build(0, t + 1), "one home for each household");
    w.die(0, STARVED);
    assert_eq!(w.homes.owner[h], w.agents.uid[1]);
    assert!(w.events.iter().any(|e| e.kind == Kind::Inherited));
}

#[test]
fn strangers_must_break_in() {
    let mut w = world(2, AGEING);
    let t = meet(&mut w, 2);
    w.shelter(0, HOUSE);
    assert!(w.may_enter(0, t) && !w.may_enter(1, t));
    w.agents.x[1] += 1.0;
    let h = w.strange_home(1).unwrap();
    while w.homes.strength[h] >= HUT {
        w.batter(1, h, 1.0);
    }
    w.agents.energy[0] = 0.0;
    assert!(w.may_enter(1, t), "a broken home without a guard is open");
}

#[test]
fn a_store_keeps_food_longer_than_the_ground() {
    let left = |home: bool| {
        let mut w = world(1, AGEING | WEATHER);
        let t = meet(&mut w, 1);
        if home {
            w.shelter(0, HOUSE);
        }
        hold(&mut w, 0, 1.0);
        w.drop_held(0);
        for _ in 0..DAY {
            w.rot_piles();
            w.tick += 1;
        }
        w.tiles.pile[t]
    };
    assert!(left(true) > left(false));
}

#[test]
fn winter_is_colder_and_grows_less_than_summer() {
    let mut w = world(1, CLIMATE);
    let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS).unwrap();
    let year: Vec<(f64, f64)> = (0..YEAR)
        .map(|tick| {
            w.tick = tick;
            (w.air(t, 0.5), w.growing_warmth(t))
        })
        .collect();
    let (low, high) = year.iter().fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(y.0), h.max(y.0)));
    assert!(high - low > 1.9 * SEASON_SWING);
    let coldest = year.iter().find(|y| y.0 == low).unwrap();
    let warmest = year.iter().find(|y| y.0 == high).unwrap();
    assert!(coldest.1 < 0.5 * warmest.1);
}

#[test]
fn a_people_without_brains_of_their_own_gets_newcomers_only_when_asked() {
    let live = |least: usize| {
        let set = Settings { w: 32, h: 32, shape: 0, founders: 8, parts: EVERYTHING };
        let stock =
            vec![isosim_engine::evolution::stock::one(&genome::random(&mut Rng::from_seed(2)))];
        let customs = Customs { mind: WHOLE, frozen: true, least, ..Customs::default() };
        let mut p = Population::new(set, 1, stock, customs);
        (0..4000).for_each(|_| p.tick());
        p.world.alive()
    };
    assert!(live(8) >= 8);
    assert!(live(0) < 8);
}
