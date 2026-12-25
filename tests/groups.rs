//! What the rules about knowing one another, signs on the ground and doors promise.

use isosim_engine::agent::senses::Senses;
use isosim_engine::brain::notebook::Notebook;
use isosim_engine::constants::*;
use isosim_engine::evolution::groups::{groups, land};
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

/// n grown strangers, rested and well, each in the middle of a tile of grass; two blocks apart if
/// `apart`, else all on one tile. The first of the tiles comes back.
fn people(n: usize, apart: usize, without: u32) -> (World, usize) {
    let set = Settings { w: 48, h: 48, founders: 40, parts: EVERYTHING & !without & !WEATHER };
    let mut w = World::new(set, 3);
    w.animals.food.fill(0.0);
    let flat = |w: &World, t: usize| {
        (0..=apart * n.max(1) + 1).all(|k| {
            w.map.grid.tile((t % 48 + k) as i32, (t / 48) as i32).is_some_and(|u| {
                w.map.kind[u] > FRESH && w.map.level[u] == w.map.level[t] && t % 48 % BLOCK == 0
            })
        })
    };
    let t = (0..w.map.kind.len()).find(|&t| flat(&w, t)).unwrap();
    for i in 0..w.agents.len() {
        let a = &mut w.agents;
        (a.line[i], a.mother[i], a.father[i]) = (a.uid[i], -1, -1);
        (a.mother_row[i], a.father_row[i], a.age[i]) = (-1, -1, 25 * LIFE_YEAR);
        (a.x[i], a.y[i]) = w.map.grid.centre(t + apart * i.min(n));
        (a.genes[i], a.frailty[i], a.energy[i]) = ([0.5; N_GENES], 0.0, 0.0);
        for j in 0..i {
            w.known.set(i, j, 0.0);
        }
    }
    for i in 0..n {
        feed(&mut w, i);
    }
    w.step(&vec![REST; w.agents.len()]);
    (w, t)
}

fn feed(w: &mut World, i: usize) {
    w.resize(i);
    w.agents.energy[i] = 0.9 * w.agents.cap[i];
    (w.agents.water[i], w.agents.core[i]) = (WATER_FULL, BODY_TEMPERATURE);
    (w.agents.hurt[i], w.agents.tired[i]) = (0.0, 0.0);
}

/// So many ticks in which the first few do these acts and stay well.
fn go(w: &mut World, ticks: usize, acts: &[u8]) {
    for _ in 0..ticks {
        let mut all = vec![REST; w.agents.len()];
        all[..acts.len()].copy_from_slice(acts);
        w.step(&all);
        (0..acts.len()).for_each(|i| feed(w, i));
    }
}

fn senses(w: &World, i: usize) -> Senses {
    let (mut s, mut heading) = (Senses::default(), 1);
    w.sense(i, &mut s);
    w.sense_places(i, &Notebook::default(), &mut heading, &mut s);
    s
}

#[test]
fn people_get_to_know_whom_they_live_beside_and_forget_whom_they_never_meet() {
    let (mut w, _) = people(2, 0, 0);
    assert!(w.knows(0, 1) < 0.1);
    go(&mut w, 160, &[REST; 2]);
    assert!(w.knows(0, 1) > KNOWN && w.knows(0, 1) == w.knows(1, 0));
    let before = w.knows(0, 1);
    w.agents.x[1] += 9.0;
    go(&mut w, 600, &[REST; 2]);
    assert!((w.knows(0, 1) / before - 0.5).abs() < 0.05, "half is left after 600 ticks");
}

#[test]
fn a_newborn_knows_its_parents_and_nobody_else() {
    let (mut w, _) = people(3, 0, 0);
    w.known.set(0, 2, 1.0);
    (w.agents.female[0], w.agents.pregnant[0], w.agents.sire_row[0]) = (true, 2, 1);
    w.step(&vec![REST; w.agents.len()]);
    w.step(&vec![REST; w.agents.len()]);
    let c = (0..w.agents.len()).find(|&i| w.agents.mother[i] == w.agents.uid[0]).unwrap();
    assert!(w.knows(c, 0) >= 0.9 && w.knows(c, 1) >= 0.9 && w.knows(c, 2) < 0.1);
}

#[test]
fn tracks_say_whose_they_are_only_to_those_who_know_whose_they_are() {
    let (mut w, t) = people(3, 0, 0);
    w.known.set(1, 0, 1.0);
    (1..3).for_each(|i| w.agents.x[i] += 12.0);
    go(&mut w, 80, &[REST; 3]);
    let ((ours, theirs, _), (friend, _, _), (_, stranger, _)) =
        (w.signs_for(0, t), w.signs_for(1, t), w.signs_for(2, t));
    assert!(ours > 0.6 && theirs < 0.2 && friend > 0.5 && stranger > 0.6);
    // They wear off when nobody comes any more.
    w.agents.x[0] += 12.0;
    go(&mut w, 400, &[REST; 3]);
    assert!(w.signs_for(2, t).1 < 0.3 * stranger);
}

#[test]
fn a_mark_takes_work_lasts_longer_than_tracks_and_can_be_torn_down() {
    let (mut w, t) = people(2, 0, 0);
    go(&mut w, 10, &[MARK, REST]);
    assert!(w.events.iter().all(|e| e.kind != Kind::Unmarked));
    let (row, much) = w.mark_at(t).unwrap();
    assert!(row == 0 && much > 0.9);
    (0..2).for_each(|i| w.agents.x[i] += 12.0);
    go(&mut w, 400, &[REST; 2]);
    w.known.set(0, 1, 0.0);
    let (_, theirs, mark) = w.signs_for(1, t);
    assert!(mark > 0.5 && theirs > 0.5);
    w.agents.x[1] -= 12.0;
    let mut torn = false;
    for _ in 0..6 {
        go(&mut w, 1, &[REST, MARK]);
        torn |= w.events.iter().any(|e| e.kind == Kind::Unmarked);
    }
    assert!(torn && w.mark_at(t).is_none_or(|m| m.0 == 1));
}

#[test]
fn the_mark_of_a_dead_man_says_nothing() {
    let (mut w, t) = people(2, 0, 0);
    go(&mut w, 10, &[MARK, REST]);
    w.agents.energy[0] = 0.0;
    assert!(w.mark_at(t).is_none());
}

/// A house of the first on tile t, shut, with the second in front of it.
fn at_home() -> (World, usize) {
    let (mut w, t) = people(3, 0, 0);
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    while w.roof(t) < HOUSE {
        assert!(w.build(0, t) > 0.0);
    }
    let out = [t + 1, t - 1, t + 48, t - 48]
        .into_iter()
        .find(|&u| w.map.level[u] == w.map.level[t] && w.map.kind[u] > FRESH)
        .unwrap();
    let (x, y) = w.map.grid.centre(out);
    (1..3).for_each(|i| (w.agents.x[i], w.agents.y[i]) = (x, y));
    w.look_again();
    (w, t)
}

#[test]
fn only_somebody_inside_opens_the_door_and_only_for_a_while() {
    let (mut w, t) = at_home();
    assert!(!w.may_enter(1, t) && w.possible(0)[OPEN as usize] && !w.possible(1)[OPEN as usize]);
    go(&mut w, 1, &[OPEN, REST, REST]);
    assert!(w.may_enter(1, t) && w.may_enter(2, t), "an open door is open to all");
    go(&mut w, AJAR as usize, &[REST; 3]);
    assert!(!w.may_enter(1, t));
}

#[test]
fn whoever_sleeps_in_the_home_of_others_lives_there_from_then_on() {
    let (mut w, t) = at_home();
    go(&mut w, 1, &[OPEN, REST, REST]);
    (w.agents.x[1], w.agents.y[1]) = w.map.grid.centre(t);
    for _ in 0..SLEEP_CYCLE + 2 {
        w.agents.tired[1] = 0.8;
        let mut all = vec![REST; w.agents.len()];
        all[1] = SLEEP;
        w.step(&all);
        w.agents.tired[1] = 0.8;
    }
    assert_eq!(w.agents.home[1], t as i32);
    assert!(w.agents.home[2] != t as i32 && w.may_enter(1, t) && !w.may_enter(2, t));
}

#[test]
fn a_mind_is_told_who_is_around_and_whose_ground_it_is_on() {
    let (mut w, _) = people(3, 0, 0);
    go(&mut w, 40, &[REST; 3]);
    (0..3).for_each(|i| (0..i).for_each(|j| w.known.set(i, j, (i + j == 1) as u8 as f32)));
    let s = senses(&w, 0);
    assert!((s.me[S_FRIENDS] - 0.2).abs() < 1e-6 && (s.me[S_STRANGERS] - 0.2).abs() < 1e-6);
    assert!(s.places[0][P_OURS] > 0.5 && s.places[0][P_THEIRS] > 0.3);
    let (off, _) = people(3, 0, GROUPS);
    let s = senses(&off, 0);
    assert!((P_KNOWN..=P_THEIRS_WAS).all(|k| s.places[0][k] == 0.0));
}

#[test]
fn a_watcher_sees_two_groups_and_the_land_of_each() {
    let (mut w, t) = people(4, 0, 0);
    (2..4).for_each(|i| w.agents.x[i] += 12.0);
    go(&mut w, 200, &[REST; 4]);
    let of = groups(&w);
    assert!(of[0] == of[1] && of[2] == of[3] && of[0] != of[2]);
    let held = land(&w, &of);
    assert!(held[w.block_of(t)] == of[0] && held[w.block_of(t + 12)] == of[2]);
    assert_eq!(held.iter().filter(|&&h| h >= 0).count(), 2);
}
