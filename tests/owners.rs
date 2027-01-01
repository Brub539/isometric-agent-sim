//! What the rules about whose a thing is promise.

use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::owners::{Right, Whose};
use isosim_engine::world::mines::Ware;
use isosim_engine::world::Kind;

const EVERYTHING: u32 = EVERY_PART;
pub const FOOD: Food = Food { look: 0, amount: 1.0, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 };

/// What villages do by custom has tests of its own, in `customs`.
/// n grown people who are no kin, each a family of its own, rested and well, all on one tile of dry ground.
pub fn people(n: usize) -> (World, usize) {
    let set = Settings { w: 48, h: 48, founders: 40, parts: EVERYTHING & !WEATHER & !VILLAGES };
    let mut w = World::new(set, 3);
    w.sizes = std::array::from_fn(|k| isosim_engine::world::squares::usual_size(k, true)); // one square each: how large ones do is in squares.rs
    w.animals.food.fill(0.0);
    let t = (0..w.map.kind.len())
        .find(|&t| w.map.kind[t] == GRASS && w.map.level[t] == w.map.level[t + 1] && w.map.kind[t + 1] == GRASS)
        .unwrap();
    for i in 0..w.agents.len() {
        let a = &mut w.agents;
        (a.line[i], a.house[i], a.mother[i], a.father[i]) = (a.uid[i], i as i32, -1, -1);
        (a.mother_row[i], a.father_row[i], a.age[i]) = (-1, -1, 25 * LIFE_YEAR);
        (a.x[i], a.y[i]) = w.map.grid.centre(t);
        (a.genes[i], a.frailty[i]) = ([0.5; N_GENES], 0.0);
        w.resize(i);
        a_well(&mut w, i);
        if i >= n {
            w.agents.energy[i] = 0.0;
        }
    }
    w.next_house = w.agents.len() as i32;
    w.look_again();
    (w, t)
}

pub fn a_well(w: &mut World, i: usize) {
    w.agents.energy[i] = 0.9 * w.agents.cap[i];
    (w.agents.water[i], w.agents.core[i], w.agents.gut[i]) = (WATER_FULL, BODY_TEMPERATURE, 0.0);
}

pub fn go(w: &mut World, ticks: usize, acts: &[u8]) {
    for _ in 0..ticks {
        let mut all = vec![REST; w.agents.len()];
        all[..acts.len()].copy_from_slice(acts);
        w.step(&all);
        (0..acts.len()).filter(|&i| w.agents.energy[i] > 0.0).collect::<Vec<_>>().into_iter().for_each(|i| a_well(w, i));
    }
}

pub fn hut(w: &mut World, i: usize) {
    let t = w.tile(i);
    for _ in 0..200 {
        (w.agents.load[i], w.agents.rock[i]) = (1.0, false);
        w.build(i, t);
    }
}

fn place(w: &mut World, i: usize, t: usize) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    w.look_around();
}

#[test]
fn a_code_says_whose_it_is() {
    use Whose::*;
    for whose in [Nobody, Person(7), House(0), Village(3), Craft(123_456)] {
        assert_eq!(Whose::from(whose.code()), whose);
    }
}

#[test]
fn food_that_is_put_down_stays_the_familys_and_whoever_else_takes_it_is_noted() {
    let (mut w, t) = people(2);
    w.lay_for(t, FOOD, Whose::House(w.agents.house[0]));
    w.tiles.plant_at[t] = -1;
    assert_eq!(w.right(0, w.whose_heap(t)), Right::OurFamilys);
    assert_eq!(w.right(1, w.whose_heap(t)), Right::Theirs);
    w.take(1, t);
    assert!(w.agents.held[1] > 0.0, "nothing holds a hand back");
    assert!(w.events.iter().any(|e| e.kind == Kind::Pilfered && e.who == w.agents.uid[1]));
    assert_eq!(w.whose_held(1), Whose::House(0), "what was taken is known to be another's");
    // Its own family helps itself and nobody minds.
    let (mut w, t) = people(2);
    w.agents.house[1] = 0;
    w.lay_for(t, FOOD, Whose::House(0));
    w.take(1, t);
    assert!(w.events.is_empty());
    assert_eq!(w.whose_held(1), Whose::Person(w.agents.uid[1]));
}

#[test]
fn whoever_founds_a_home_while_the_old_one_goes_on_begins_a_family_and_takes_the_children_along() {
    let (mut w, t) = people(3);
    hut(&mut w, 0);
    // A grown child and its own small child live there.
    let old = w.agents.house[0];
    (w.agents.house[1], w.agents.home[1]) = (old, t as i32);
    (w.agents.house[2], w.agents.home[2], w.agents.age[2]) = (old, t as i32, 5 * LIFE_YEAR);
    w.agents.mother[2] = w.agents.uid[1];
    let h = w.home_on(t).unwrap();
    assert_eq!(w.homes.house[h], old);
    place(&mut w, 1, t + 1);
    hut(&mut w, 1);
    let new = w.agents.house[1];
    assert_ne!(new, old);
    assert_eq!((w.agents.house[2], w.agents.house[0]), (new, old));
    assert_eq!(w.homes.house[w.home_on(t + 1).unwrap()], new);
}

#[test]
fn a_family_without_a_home_stays_one_when_it_builds() {
    let (mut w, _) = people(2);
    w.agents.house[1] = 0;
    hut(&mut w, 0);
    assert_eq!((w.agents.house[0], w.agents.house[1]), (0, 0));
}

#[test]
fn what_the_dead_had_goes_to_their_family_and_to_nobody_when_that_has_died_out() {
    let (mut w, t) = people(3);
    w.agents.house[1] = 0;
    w.agents.spear[0] = 1.0;
    w.die(0, OLD);
    let k = w.arms_on(t).unwrap();
    assert_eq!(Whose::from(w.arms.whose[k]), Whose::House(0));
    assert_eq!(w.right(1, Whose::House(0)), Right::OurFamilys);
    w.die(1, OLD);
    go(&mut w, ESTATES_EVERY as usize + 1, &[REST, REST, REST]);
    assert_eq!(Whose::from(w.arms.whose[k]), Whose::Nobody);
}

#[test]
fn a_spear_that_somebody_puts_down_is_its_own_until_the_claim_lapses() {
    let (mut w, t) = people(2);
    w.agents.spear[0] = 1.0;
    w.lay_down(0);
    let k = w.arms_on(t).unwrap();
    assert_eq!(w.right(0, Whose::from(w.arms.whose[k])), Right::Mine);
    assert_eq!(w.right(1, Whose::from(w.arms.whose[k])), Right::Theirs);
    w.arms.since[k] = w.tick - CLAIM_LASTS - 1;
    go(&mut w, ESTATES_EVERY as usize + 1, &[REST, REST]);
    assert_eq!(Whose::from(w.arms.whose[k]), Whose::Nobody);
}

#[test]
fn a_home_is_a_familys_until_it_has_stayed_away_for_a_day() {
    let (mut w, t) = people(2);
    hut(&mut w, 0);
    let h = w.home_on(t).unwrap();
    // The door is broken and nobody is in.
    place(&mut w, 0, t + 1);
    w.homes.door[h] = 0.0;
    (w.agents.load[1], w.agents.rock[1]) = (1.0, false);
    assert!(w.may_enter(1, t) && !w.can_build(1, t), "whoever walks in does not own it yet");
    w.homes.kept[h] = w.tick - GIVEN_UP - 1;
    assert!(w.can_build(1, t));
    w.build(1, t);
    assert_eq!(w.homes.house[h], w.agents.house[1]);
    assert_eq!(w.agents.house[0], 0, "those who lost it are still a family");
}

#[test]
fn whoever_is_seen_to_steal_is_less_of_a_friend() {
    for standing in [false, true] {
        let (mut w, t) = people(3);
        w.standing = standing;
        w.tiles.plant_at[t] = -1;
        (0..2).for_each(|j| w.known.set(j, 2, 0.8));
        (0..2).for_each(|j| w.regard.set(j, 2, 0.5, 0.0));
        w.lay_for(t, FOOD, Whose::House(0));
        w.take(2, t);
        let left = [w.knows(0, 2), w.likes(0, 2)];
        let right = if standing { [0.8, 0.5 - 1.5 * HATES_THEFT] } else { [0.8 * AFTER_THEFT, 0.5] };
        assert!((left[0] - right[0]).abs() < 1e-6 && (left[1] - right[1]).abs() < 1e-6, "{left:?}");
        assert_eq!((w.knows(1, 2), w.likes(1, 2)), (0.8, 0.5), "it was not taken from this one");
    }
}

/// n neighbours who trust each other, on one tile, and the first has given its hut there to the village.
pub fn village(n: usize) -> (World, usize, usize) {
    let (mut w, t) = people(n + 2);
    for i in 0..n + 2 {
        (0..i).for_each(|j| w.known.set(i, j, if i < n { 0.9 } else { 0.0 }));
    }
    w.tiles.plant_at[t] = -1;
    hut(&mut w, 0);
    let v = w.dedicate(0).unwrap();
    w.set_passes(false); // everybody knows of every job at once: news of it is for tests/calls.rs
    (w, t, v)
}

#[test]
fn a_village_is_the_families_that_live_near_its_store_and_trust_each_other() {
    let (mut w, t, v) = village(3);
    assert_eq!(w.agents.village[..5], [0, 0, 0, -1, -1], "nobody knows the last two");
    assert_eq!((w.villages.people[v], w.whose_heap(t)), (3, Whose::Village(0)), "whatever lies there is the village's");
    // One link is enough, from one family to the next.
    w.known.set(2, 3, 0.8);
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; 5]);
    assert_eq!(w.agents.village[3], 0);
    // Whoever goes to live far away is out.
    let far = (0..w.map.kind.len()).find(|&n| {
        let ((x, y), (tx, ty)) = (w.map.grid.place(n), w.map.grid.place(t));
        w.map.kind[n] == GRASS && ((x - tx).pow(2) + (y - ty).pow(2)) as f64 > (VILLAGE_REACH + 3.0).powi(2)
    });
    place(&mut w, 3, far.unwrap());
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; 5]);
    assert_eq!(w.agents.village[3], -1);
}

#[test]
fn whoever_is_hungry_may_draw_a_ration_a_day_and_more_than_that_is_theft() {
    let (mut w, t, v) = village(2);
    w.tick = YEAR / 20;
    (w.agents.held_look[0], w.agents.held[0]) = (0, 1.4);
    for _ in 0..5 {
        w.store(0, t);
        (w.agents.held_look[0], w.agents.held[0]) = (0, 1.4);
    }
    assert!((w.stored(v) - 7.0).abs() < 1e-9 && (w.agents.given[0] - 7.0).abs() < 1e-9);
    w.villages.keep[v] = 0.0;
    assert_eq!(w.allowance(1, v), 0.0, "nobody who is full is due anything");
    w.agents.energy[1] = 0.3 * w.agents.cap[1];
    w.agents.broth[1] = 0.0;
    assert_eq!(w.allowance(1, v), RATION);
    w.take(1, t);
    assert!((w.agents.held[1] - RATION).abs() < 1e-9, "it takes its due and no more");
    assert!(w.events.iter().all(|e| e.kind != Kind::Pilfered));
    assert_eq!((w.allowance(1, v), w.whose_held(1)), (0.0, Whose::Person(w.agents.uid[1])));
    // Once that is gone it can only steal, and the other one sees it.
    let before = w.likes(0, 1);
    w.take(1, t);
    assert!(w.events.iter().any(|e| e.kind == Kind::Pilfered));
    assert!(w.likes(0, 1) < before && w.villages.robbed[v] > 0.0);
}

#[test]
fn what_is_kept_for_the_winter_is_for_the_starving_until_the_frost_comes() {
    let (mut w, t, v) = village(2);
    w.lay(t, Food { amount: 2.0, ..FOOD });
    w.villages.keep[v] = 2.0;
    (w.agents.energy[1], w.agents.broth[1]) = (0.4 * w.agents.cap[1], 0.0);
    w.tick = (0.4 * YEAR as f64) as i32;
    assert_eq!(w.allowance(1, v), 1.0, "in summer half of a small store is kept back");
    w.agents.energy[1] = 0.1 * w.agents.cap[1];
    assert_eq!(w.allowance(1, v), RATION, "but nobody has to starve beside it");
    w.agents.energy[1] = 0.4 * w.agents.cap[1];
    w.tick = (0.9 * YEAR as f64) as i32;
    assert_eq!(w.allowance(1, v), RATION, "late in winter most of it may be used");
}

#[test]
fn a_store_is_shut_to_strangers_who_have_to_break_in() {
    let (mut w, t, v) = village(2);
    w.lay(t, Food { amount: 3.0, ..FOOD });
    let h = w.storehouse(v).unwrap();
    assert!(w.may_enter(1, t) && !w.may_enter(2, t));
    assert!(!w.can_build(2, t), "nor can they make it theirs");
    (0..2).for_each(|i| place(&mut w, i, t + 1));
    w.homes.door[h] = 0.0;
    place(&mut w, 2, t);
    w.take(2, t);
    assert_eq!(w.whose_held(2), Whose::Village(w.villages.number[v]));
    assert!(w.villages.robbed[v] > 1.0);
}

#[test]
fn a_village_without_people_is_no_more_and_its_store_is_anybodys() {
    let (mut w, t, _) = village(2);
    (0..2).for_each(|i| w.die(i, OLD));
    go(&mut w, VILLAGE_EVERY as usize + 1, &[REST; 4]);
    let h = w.home_on(t).unwrap();
    assert_eq!((w.homes.village[h], w.homes.owner[h], w.villages.number[0]), (-1, -1, -1));
    assert!(w.can_build(2, t) || w.agents.x[2] != w.agents.x[0]);
}

#[test]
fn stone_and_ore_go_into_the_store_and_so_does_wood() {
    let (mut w, t, v) = village(2);
    let h = w.storehouse(v).unwrap();
    (w.agents.load[1], w.agents.rock[1], w.agents.ore[1]) = (1.0, true, true);
    w.put_down(1);
    assert_eq!((w.heap_of(Ware::Ore, t), w.agents.load[1]), (1.0, 0.0));
    (w.agents.load[1], w.agents.rock[1], w.agents.ore[1]) = (1.0, false, false);
    let before = w.homes.wood[h];
    w.store(1, t);
    assert!(w.homes.wood[h] > before);
}

#[test]
fn whoever_watches_can_have_a_family_give_its_hut_to_the_village() {
    let (mut w, t) = people(2);
    assert!(!w.shape_by_hand(6, t), "no home is there");
    hut(&mut w, 0);
    assert!(w.shape_by_hand(6, t) && !w.shape_by_hand(6, t), "once is enough");
    assert_eq!(w.agents.village[0], 0);
}
