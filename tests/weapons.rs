//! What the rules of spears, bows and shields promise.

use isosim_engine::agent::weapons::Craft;
use isosim_engine::brain::WHOLE;
use isosim_engine::constants::*;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

/// An island with n grown strangers in the middle of open, level ground, a tile apart from west to
/// east, and nobody else. Returns the tile of the first.
fn field(n: usize, without: u32) -> (World, usize) {
    let parts = EVERYTHING & !(without | NIGHT | WEATHER | CLIMATE | DISEASE | TEMPERATURE);
    let set = Settings { w: 32, h: 32, founders: 30, parts };
    let mut w = World::new(set, 3);
    w.animals.food.fill(0.0);
    w.map.woody.fill(false);
    w.tiles.trees.fill(0.0);
    w.map.kind.fill(GRASS);
    w.map.level.fill(1);
    // All its waters shrink to one far corner.
    (w.map.flowx.fill(0.0), w.map.flowy.fill(0.0));
    let corner = 31 * 32 + 31;
    w.map.pools.iter_mut().for_each(|pool| pool.tiles = vec![corner]);
    w.map.kind[corner as usize] = FRESH;
    w.map.pool.fill(0);
    w.weather = [0, 0];
    w = level(w);
    let t = 10 * 32 + 10;
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    for i in 0..w.agents.len() {
        (w.agents.line[i], w.agents.mother[i], w.agents.father[i]) = (w.agents.uid[i], -1, -1);
        (w.agents.mother_row[i], w.agents.father_row[i]) = (-1, -1);
        (w.agents.x[i], w.agents.y[i]) = (10.5 + i.min(n) as f64, 10.5);
        w.agents.genes[i] = [0.5; N_GENES];
        w.agents.age[i] = 25 * LIFE_YEAR;
        w.agents.frailty[i] = 0.0;
        w.resize(i);
        w.agents.energy[i] = if i < n { 0.9 * w.agents.cap[i] } else { 0.0 };
        w.agents.water[i] = WATER_FULL;
        w.agents.held_look[i] = -1;
        // They landed together, but are to be strangers.
        (0..i).for_each(|j| w.known.set(i, j, 0.0));
    }
    w.step(&vec![REST; w.agents.len()]);
    (w, t)
}

fn level(mut w: World) -> World {
    w.look_again();
    w
}

fn acts(w: &World, some: &[u8]) -> Vec<u8> {
    let mut all = vec![REST; w.agents.len()];
    all[..some.len()].copy_from_slice(some);
    all
}

fn count(w: &World, kind: Kind) -> usize {
    w.events.iter().filter(|e| e.kind == kind).count()
}

fn place(w: &mut World, i: usize, x: f64, y: f64) {
    (w.agents.x[i], w.agents.y[i]) = (x, y);
    w.look_again();
}

fn archer(w: &mut World, i: usize) {
    (w.agents.bow[i], w.agents.arrows[i]) = (1.0, QUIVER);
}

/// A grazer at a point, that neither moves nor eats.
fn beast(w: &mut World, x: f64, y: f64) {
    let a = 0;
    (w.animals.x[a], w.animals.y[a], w.animals.kind[a]) = (x, y, GRAZER);
    (w.animals.food[a], w.animals.hurt[a], w.animals.age[a]) = (50.0, 0.0, GROWN_AT);
    w.look_again_quick();
}

/// Lets trees or reeds stand on a tile.
fn grows(w: &mut World, t: usize, kind: u8) {
    (w.map.kind[t], w.map.woody[t]) = (kind, true);
}

#[test]
fn the_material_says_what_is_made() {
    let (mut w, t) = field(1, 0);
    w.map.woody.fill(false);
    w.agents.tool[0] = 1.0;
    assert_eq!(w.craft(0, t), None, "nothing to work with");
    grows(&mut w, t, FOREST);
    assert_eq!(w.craft(0, t), Some(Craft::Spear));
    grows(&mut w, t, MARSH);
    assert_eq!(w.craft(0, t), Some(Craft::Bow));
    (w.agents.held_look[0], w.agents.held[0]) = (MEAT as i8, 0.5);
    assert_eq!(w.craft(0, t), Some(Craft::Shield), "a kill has a hide");
    w.agents.held_look[0] = -1;
    w.agents.load[0] = 1.0;
    assert_eq!(w.craft(0, t), Some(Craft::Bucket), "a log");
    w.agents.load[0] = 0.0;
    w.map.kind[t] = ROCK;
    w.agents.tool[0] = 0.05;
    assert_eq!(w.craft(0, t), Some(Craft::Tool));
    grows(&mut w, t, FOREST);
    assert_eq!(w.craft(0, t), None, "a blunt stone carves nothing");
}

#[test]
fn a_tick_of_work_makes_a_poor_weapon() {
    let (mut w, t) = field(1, 0);
    grows(&mut w, t, MARSH);
    w.agents.tool[0] = 1.0;
    for _ in 0..4 {
        w.step(&acts(&w, &[MAKE]));
    }
    assert!((w.agents.bow[0] - 4.0 * BOW_WORK).abs() < 0.01);
    assert_eq!(w.agents.arrows[0], 4.0 * FLETCHED);
    assert!(w.agents.tool[0] < 1.0, "carving blunts");
}

#[test]
fn without_the_switch_there_are_none() {
    let (mut w, t) = field(2, WEAPONS);
    for kind in [FOREST, MARSH] {
        grows(&mut w, t, kind);
        w.agents.tool[0] = 1.0;
        assert!(!w.possible(0)[MAKE as usize]);
    }
}

#[test]
fn a_spear_strikes_from_beyond_the_reach_of_bare_hands() {
    let (mut w, _) = field(2, 0);
    place(&mut w, 1, 12.5, 10.5);
    assert!(!w.possible(0)[HIT as usize]);
    w.agents.spear[0] = 1.0;
    w.step(&acts(&w, &[HIT]));
    assert_eq!(w.agents.hurt[0], 0.0, "nobody strikes back from that far");
    assert!((w.agents.hurt[1] - BLOW * w.agents.mass[0] * (1.0 + SPEAR_BLOW)).abs() < 0.03);
    w.agents.spear[1] = 1.0;
    w.step(&acts(&w, &[HIT]));
    assert!(w.agents.hurt[0] > 0.1, "another spear does");
}

#[test]
fn arrows_hit_less_often_from_further_off_and_run_out() {
    let hits = |far: f64| {
        let (mut w, _) = field(2, 0);
        place(&mut w, 1, 10.5 + far, 10.5);
        let mut hits = 0;
        for _ in 0..300 {
            archer(&mut w, 0);
            w.agents.nocks[0] = 0;
            w.agents.energy[0] = 50.0;
            w.agents.hurt[1] = 0.0;
            w.step(&acts(&w, &[HIT]));
            hits += count(&w, Kind::Pierced);
        }
        hits as f64 / 300.0
    };
    let odds = |far: f64| AIM / (1.0 + (far / AIM_HALF).powi(2));
    let (near, far) = (hits(2.0), hits(4.5));
    assert!((near - odds(2.0)).abs() < 0.08, "{near}");
    assert!((far - odds(4.5)).abs() < 0.08, "{far}");
    let (mut w, _) = field(2, 0);
    archer(&mut w, 0);
    place(&mut w, 1, 15.6, 10.5);
    assert!(!w.possible(0)[HIT as usize], "too far");
    place(&mut w, 1, 13.5, 10.5);
    w.agents.arrows[0] = 2.0;
    let mut shots = 0;
    for _ in 0..12 {
        w.agents.hurt[1] = 0.0;
        w.step(&acts(&w, &[HIT]));
        shots += count(&w, Kind::Pierced) + count(&w, Kind::Missed);
    }
    assert_eq!(shots, 2);
}

#[test]
fn arrows_spare_the_family_and_stop_at_hills_and_closed_doors() {
    let (mut w, _) = field(2, 0);
    archer(&mut w, 0);
    place(&mut w, 1, 13.5, 10.5);
    assert_eq!(w.target(0), Some(1));
    w.agents.line[1] = w.agents.line[0];
    w.known.set(0, 1, 1.0);
    assert_eq!(w.target(0), None);
    w.agents.line[1] = w.agents.uid[1];
    w.known.set(0, 1, 0.0);
    w.map.level[10 * 32 + 12] = 4;
    w.look_again();
    assert_eq!(w.target(0), None, "a hill stands between them");
    w.map.level[10 * 32 + 12] = 1;
    w.look_again();
    let t = 10 * 32 + 13;
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    while w.roof(t) < HOUSE {
        (w.agents.load[1], w.agents.rock[1]) = (1.0, false);
        w.build(1, t);
    }
    assert!(w.target(0).is_none(), "the door is shut");
    assert!(w.shut(w.home_on(t).unwrap()));
}

#[test]
fn a_shield_covers_the_front_and_nothing_else() {
    let stopped = |side: f64, turned: bool| {
        let (mut w, _) = field(2, 0);
        place(&mut w, 1, 10.5 + side, 10.5);
        let mut n = 0;
        for _ in 0..200 {
            w.agents.shield[1] = 1.0;
            w.agents.energy[0] = 50.0;
            w.agents.facing[1] = if turned { 5 } else { 1 };
            w.agents.hurt[1] = 0.0;
            w.agents.hurt[0] = 0.0;
            w.step(&acts(&w, &[HIT]));
            n += count(&w, Kind::Blocked);
        }
        n as f64 / 200.0
    };
    let front = stopped(1.0, true);
    assert!((front - COVERS).abs() < 0.1, "{front}");
    assert_eq!(stopped(1.0, false), 0.0, "it looks the other way");
}

#[test]
fn two_on_two_sides_get_past_a_shield() {
    let wounds = |second: f64| {
        let (mut w, _) = field(3, 0);
        place(&mut w, 1, 9.5, 10.5);
        place(&mut w, 2, second, 10.5);
        let mut sum = 0.0;
        for _ in 0..100 {
            w.agents.shield[0] = 1.0;
            w.agents.hurt.fill(0.0);
            // Both are nearest to the first one, who only stands there.
            w.agents.line[2] = w.agents.line[1];
            w.known.set(1, 2, 1.0);
            w.step(&acts(&w, &[REST, HIT, HIT]));
            sum += w.agents.hurt[0];
        }
        sum
    };
    assert!(wounds(11.5) > 2.5 * wounds(9.4), "{} {}", wounds(11.5), wounds(9.4));
}

#[test]
fn whoever_shoots_has_no_shield_up() {
    let (mut w, _) = field(2, 0);
    archer(&mut w, 0);
    w.agents.shield[0] = 1.0;
    place(&mut w, 1, 13.5, 10.5);
    w.turn_to(0, (13.5, 10.5));
    assert!(w.covered(0, (13.5, 10.5)));
    w.step(&acts(&w, &[HIT]));
    assert!(!w.covered(0, (13.5, 10.5)));
}

#[test]
fn weapons_slow_and_fill_the_hands() {
    let (mut w, _) = field(1, 0);
    let (pace, room) = (w.unburdened(0), w.arms_full(0));
    assert_eq!((pace, room), (1.0, HANDS * w.agents.mass[0]));
    (w.agents.spear[0], w.agents.shield[0]) = (1.0, 1.0);
    assert!((w.unburdened(0) - 0.83).abs() < 1e-9);
    assert!((w.arms_full(0) / room - 0.4).abs() < 1e-9);
}

#[test]
fn a_bow_takes_both_hands() {
    let (mut w, t) = field(1, 0);
    grows(&mut w, t, MARSH);
    (w.agents.tool[0], w.agents.spear[0], w.agents.shield[0]) = (1.0, 1.0, 0.7);
    w.step(&acts(&w, &[MAKE]));
    assert!(w.agents.bow[0] > 0.0);
    assert_eq!((w.agents.spear[0], w.agents.shield[0]), (0.0, 0.0));
    let k = w.arms_on(t).unwrap();
    assert!(w.arms.spear[k] > 0.9 && w.arms.shield[k] > 0.6);
    grows(&mut w, t, FOREST);
    w.step(&acts(&w, &[MAKE]));
    assert_eq!(w.agents.bow[0], 0.0);
    w.step(&acts(&w, &[TAKE]));
    assert!(w.agents.spear[0] > 0.9 && w.agents.shield[0] > 0.6);
}

#[test]
fn a_wall_hides_from_arrows_and_a_tower_sees_over_it() {
    let (mut w, t) = field(2, 0);
    archer(&mut w, 0);
    place(&mut w, 1, 14.5, 10.5);
    let open = w.odds_at_person(0, 1);
    w.pile_up(t + 3, 2.0, 0.0, false, None);
    w.look_again();
    assert_eq!(w.odds_at_person(0, 1), 0.0, "right behind a wall");
    w.pile_up(t, 4.0, 0.0, false, None);
    w.look_again();
    assert!(w.odds_at_person(0, 1) > 0.0, "{open}, from above");
}

#[test]
fn a_grazer_kicks_whoever_is_close_and_not_a_spear() {
    let (mut w, _) = field(1, 0);
    beast(&mut w, 11.5, 10.5);
    w.step(&acts(&w, &[HUNT]));
    assert!(w.agents.hurt[0] > 0.5 * FIGHTS_BACK[1], "kicked");
    w.agents.hurt[0] = 0.0;
    w.agents.spear[0] = 1.0;
    beast(&mut w, 12.6, 10.5);
    w.step(&acts(&w, &[HUNT]));
    assert_eq!(w.agents.hurt[0], 0.0);
    assert!(w.animals.hurt[0] > 0.9);
}

#[test]
fn an_archer_brings_a_grazer_down_from_afar() {
    let (mut w, _) = field(1, 0);
    archer(&mut w, 0);
    let mut hunted = 0;
    for _ in 0..30 {
        if w.animals.food[0] > 0.0 {
            (w.animals.x[0], w.animals.y[0], w.animals.kind[0]) = (14.0, 10.5, GRAZER);
        } else if hunted == 0 {
            beast(&mut w, 14.0, 10.5);
        }
        w.step(&acts(&w, &[HUNT]));
        hunted += count(&w, Kind::Hunted);
    }
    assert_eq!(hunted, 1);
    assert_eq!(w.agents.hurt[0], 0.0);
}

#[test]
fn the_dead_leave_their_weapons_to_whoever_comes() {
    let (mut w, t) = field(2, 0);
    archer(&mut w, 0);
    w.agents.spear[0] = 0.8;
    w.agents.hurt[0] = 2.0;
    w.step(&acts(&w, &[REST]));
    assert_eq!(w.agents.energy[0], 0.0);
    assert!(w.arms_on(t).is_some());
    place(&mut w, 1, 10.5, 10.5);
    w.step(&acts(&w, &[REST, TAKE]));
    assert!(w.agents.bow[1] > 0.9 && w.agents.arrows[1] >= 10.0, "the soundest first");
    assert!(w.arms.spear[w.arms_on(t).unwrap()] > 0.7, "the spear still lies here");
    w.arms.spear.fill(0.0);
    w.step(&acts(&w, &[]));
    assert!(w.arms_on(t).is_none(), "nothing is left");
}

#[test]
fn one_body_strikes_back_at_one() {
    let (mut w, _) = field(3, 0);
    place(&mut w, 1, 9.5, 10.5);
    place(&mut w, 2, 11.5, 10.5);
    w.agents.line[2] = w.agents.line[1];
    (w.agents.meets[1], w.agents.meets[2]) = (w.agents.uid[0], w.agents.uid[0]);
    w.step(&acts(&w, &[REST, HIT, HIT]));
    assert!((w.agents.hurt[1] > 0.0) != (w.agents.hurt[2] > 0.0));
}

#[test]
fn weapons_are_laid_down_at_home() {
    let (mut w, t) = field(1, 0);
    w.map.woody.fill(false);
    while w.roof(t) < HUT {
        w.build(0, t);
    }
    w.agents.spear[0] = 1.0;
    assert!(w.possible(0)[LAY_BY as usize]);
    w.step(&acts(&w, &[LAY_BY]));
    assert_eq!(w.agents.spear[0], 0.0);
    assert!(w.arms_on(t).is_some());
}

/// Someone who has just chosen to strike a grazer a tile away, in the middle of a field, with a
/// stranger so many tiles off.
fn hunter_and(stranger: f64) -> (Population, usize) {
    let (w, _) = field(2, 0);
    let mut p = Population::new(w.set, 3, vec![], Customs { mind: WHOLE, ..Customs::default() });
    p.world = w;
    let w = &mut p.world;
    w.agents.x[1] = w.agents.x[0] + stranger;
    let a = 0;
    beast(w, w.agents.x[0] + 1.0, w.agents.y[0]);
    w.agents.spear[0] = 0.5;
    w.agents.stalks[0] = w.animals.uid[a];
    w.look_again();
    let began = (w.agents.hurt[0], w.dangers_near(0));
    let b = p.brains[0].as_mut().unwrap();
    (b.prey, b.job, b.busy, b.began) = (a as i32, HUNT, 39, began);
    (p, a)
}

#[test]
fn a_hunt_is_gone_on_with_until_the_animal_is_down() {
    let (mut p, a) = hunter_and(9.0);
    let mut blows = 0;
    while p.world.animals.food[a] > 0.0 {
        p.think();
        assert!(!p.thought[0], "stopped to think after {blows} blows");
        blows += (p.actions[0] == HUNT) as i32;
        p.act();
    }
    assert!(blows > 1);
    p.think();
    assert!(p.thought[0], "went on after it was down");
}

#[test]
fn a_stranger_who_comes_close_or_a_bad_wound_makes_a_hunter_think() {
    let (mut p, _) = hunter_and(9.0);
    p.world.agents.x[1] = p.world.agents.x[0] + 2.0;
    p.world.look_again();
    p.think();
    assert!(p.thought[0], "did not look up");
    let (mut p, _) = hunter_and(9.0);
    p.world.agents.hurt[0] += 0.3;
    p.world.agents.felt[0] = p.world.agents.hurt[0];
    p.think();
    assert!(p.thought[0], "did not mind its wounds");
    // Who was there from the start is no news.
    let (mut p, _) = hunter_and(2.0);
    p.think();
    assert!(!p.thought[0]);
}
