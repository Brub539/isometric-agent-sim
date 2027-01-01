//! What the rules about knowing one another, signs on the ground and doors promise.

use isosim_engine::agent::senses::Senses;
use isosim_engine::brain::notebook::Notebook;
use isosim_engine::constants::*;
use isosim_engine::evolution::groups::{groups, land, Watcher, HELD};
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

/// Builds for a tick, with a load of wood on the shoulder.
macro_rules! build {
    ($w:expr, $i:expr, $t:expr) => {{
        ($w.agents.load[$i], $w.agents.rock[$i]) = (1.0, false);
        $w.build($i, $t)
    }};
}

/// People are all alike here, unless a test is about how they differ.
const EVERYTHING: u32 = EVERY_PART & !NATURE;

/// n grown strangers, rested and well, each in the middle of a tile of grass; two blocks apart if
/// `apart`, else all on one tile. The first of the tiles comes back.
fn people(n: usize, apart: usize, without: u32) -> (World, usize) {
    let set = Settings { w: 48, h: 48, founders: 40, parts: EVERYTHING & !without & !WEATHER };
    let mut w = World::new(set, 3);
    w.sizes = std::array::from_fn(|k| isosim_engine::world::squares::usual_size(k, true)); // one square each: how large ones do is in squares.rs
    w.animals.food.fill(0.0);
    let flat = |w: &World, t: usize| {
        (0..=apart * n.max(1) + 1).all(|k| {
            w.map.grid.tile((t % 48 + k) as i32, (t / 48) as i32).is_some_and(|u| {
                w.map.kind[u] > FRESH && w.map.level[u] == w.map.level[t] && t % 48 % BLOCK == 0
            })
        })
    };
    let firm = |t: usize| flat(&w, t) && w.carries_home(t) == HOUSE;
    let all = 0..w.map.kind.len();
    let t = all.clone().find(|&t| firm(t)).or(all.clone().find(|&t| flat(&w, t))).unwrap();
    for i in 0..w.agents.len() {
        let a = &mut w.agents;
        (a.line[i], a.mother[i], a.father[i]) = (a.uid[i], -1, -1);
        a.house[i] = w.next_house;
        w.next_house += 1;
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

/// See `World::every`.
#[test]
fn friends_and_tracks_do_not_depend_on_how_often_one_looks() {
    let [usual, twice] = [1, 2].map(|often| {
        let (mut w, t) = people(3, 0, 0);
        w.often = often;
        w.agents.x[2] += 12.0;
        go(&mut w, 160, &[REST; 3]);
        let met = w.knows(0, 1);
        (0..2).for_each(|i| w.agents.x[i] += 12.0 * (i + 1) as f64);
        go(&mut w, 320, &[REST; 3]);
        [met, w.knows(0, 1), w.signs_for(2, t).1]
    });
    for k in 0..3 {
        assert!((twice[k] / usual[k] - 1.0).abs() < 0.05, "{usual:?} and {twice:?}");
    }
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
    let ((ours, theirs), (friend, _), (_, stranger)) =
        (w.signs_for(0, t), w.signs_for(1, t), w.signs_for(2, t));
    assert!(ours > 0.6 && theirs < 0.2 && friend > 0.5 && stranger > 0.6);
    // They wear off when nobody comes any more.
    w.agents.x[0] += 12.0;
    go(&mut w, 400, &[REST; 3]);
    assert!(w.signs_for(2, t).1 < 0.3 * stranger);
}

#[test]
fn what_stands_there_speaks_for_its_owner_as_long_as_both_are_there() {
    let (mut w, t) = people(2, 0, 0);
    (0..2).for_each(|i| w.agents.x[i] += 12.0);
    go(&mut w, 600, &[REST; 2]);
    w.known.set(0, 1, 0.0);
    assert!(w.signs_for(1, t).1 < 0.2);
    w.pile_up(t, 1.0, 0.0, false, Some(0));
    go(&mut w, 400, &[REST; 2]);
    w.known.set(0, 1, 0.0);
    assert!(w.signs_for(1, t).1 >= STANDS_FOR && w.signs_for(0, t).0 >= STANDS_FOR);
    w.agents.energy[0] = 0.0;
    assert!(w.signs_for(1, t).1 < 0.2, "nobody fears the dead");
}

/// A house of the first on tile t, shut, with the second in front of it.
fn at_home() -> (World, usize) {
    let (mut w, t) = people(3, 0, 0);
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    while w.roof(t) < HOUSE {
        if w.roof(t) >= SOUND_HUT {
            (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
        }
        assert!(build!(w, 0, t) > 0.0);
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

/// The first goes out of its house and stands where the others are.
fn go_out(w: &mut World, t: usize) {
    let (from, to) = ((w.agents.x[0], w.agents.y[0]), (w.agents.x[1], w.agents.y[1]));
    let step = isosim_engine::agent::senses::direction(to.0 - from.0, to.1 - from.1) as u8;
    while w.tile(0) == t {
        go(w, 1, &[step, REST, REST]);
    }
}

#[test]
fn whoever_is_right_behind_slips_in_when_somebody_of_the_house_opens_the_door() {
    let (mut w, t) = at_home();
    assert!(!w.may_enter(1, t) && w.may_enter(0, t));
    go_out(&mut w, t);
    assert!(!w.may_enter(1, t) && w.may_enter(0, t), "it falls shut");
    // All three stand on the doorstep, and the first to act is the one who lives there.
    let (home, out) = (w.map.grid.centre(t), w.map.grid.centre(w.tile(0)));
    let step = isosim_engine::agent::senses::direction(home.0 - out.0, home.1 - out.1) as u8;
    let sill = |home: f64, out: f64| home + 0.51 * (out - home);
    for i in 0..3 {
        (w.agents.x[i], w.agents.y[i]) = (sill(home.0, out.0), sill(home.1, out.1));
    }
    w.tick = 100 * w.agents.len() as i32;
    go(&mut w, 1, &[step, step, REST]);
    assert_eq!((w.tile(0), w.tile(1)), (t, t));
    go(&mut w, 1, &[REST, REST, step]);
    assert_ne!(w.tile(2), t, "too late");
}

#[test]
fn whoever_sleeps_in_the_home_of_strangers_is_a_guest_there() {
    let (mut w, t) = at_home();
    go_out(&mut w, t);
    (w.agents.x[1], w.agents.y[1]) = w.map.grid.centre(t);
    let mut moved = false;
    for _ in 0..SLEEP_CYCLE + 2 {
        w.agents.tired[1] = 0.8;
        let mut all = vec![REST; w.agents.len()];
        all[1] = SLEEP;
        w.step(&all);
        moved |= w.events.iter().any(|e| e.kind == Kind::MovedIn);
        w.agents.tired[1] = 0.8;
    }
    assert_ne!(w.agents.home[1], t as i32);
    assert!(!moved, "it does not become theirs");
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
    stay(&mut w, 4, 2 * DAY);
    let of = groups(&w);
    assert!(of[0] == of[1] && of[2] == of[3] && of[0] != of[2]);
    let held = land(&w, &of);
    let (a, b) = (held[w.block_of(t)], held[w.block_of(t + 12)]);
    assert!((a.group, b.group) == (of[0], of[2]) && a.how > HELD && b.how > HELD);
    assert!((a.rival, b.rival) == (-1, -1) && held.iter().filter(|h| h.group >= 0).count() == 2);
}

#[test]
fn nobody_strikes_back_without_choosing_to() {
    let (mut w, _) = people(4, 0, 0);
    (0..3).for_each(|i| w.agents.meets[i] = w.agents.uid[3]);
    let mut all = vec![REST; w.agents.len()];
    all[..3].fill(HIT);
    w.step(&all);
    let hurt = |i: usize| w.agents.hurt[i] > 0.0;
    assert!(hurt(3) && !(0..3).any(hurt));
}

#[test]
fn a_blow_costs_half_of_a_friendship() {
    let (mut w, _) = people(2, 0, 0);
    w.standing = false;
    w.known.set(0, 1, 0.8);
    go(&mut w, 1, &[HIT, REST]);
    assert!((w.knows(0, 1) - 0.4).abs() < 0.03);
}

#[test]
fn a_group_keeps_its_number_when_people_leave_it_and_the_smaller_part_gets_a_new_one() {
    let (mut w, _) = people(5, 0, 0);
    let mut watcher = Watcher::default();
    let all = |w: &mut World, how: &dyn Fn(usize, usize) -> bool| {
        (0..5).for_each(|i| (0..i).for_each(|j| w.known.set(i, j, how(i, j) as u8 as f32)));
    };
    all(&mut w, &|_, _| true);
    let before = watcher.look(&w).people[0];
    all(&mut w, &|i, j| (i < 2) == (j < 2));
    let after = watcher.look(&w).people;
    assert!(after[2] == before && after[4] == before && after[0] != before && after[0] >= 0);
    all(&mut w, &|_, _| true);
    assert!(watcher.look(&w).people[..5].iter().all(|&g| g == before));
}

/// A family that lands later knows its own people and nobody else, and changes nobody's mind.
#[test]
fn whoever_lands_later_is_a_stranger() {
    let set = Settings { w: 64, h: 64, founders: 40, parts: EVERYTHING };
    let mut p = Population::new(set, 5, vec![], Customs { mind: 7, ..Customs::default() });
    (0..50).for_each(|_| p.tick());
    let first = p.world.agents.len();
    let mind = |p: &Population, i: usize| p.brains[i].as_ref().map(|b| b.genome[..].to_vec());
    let before: Vec<_> = (0..first).map(|i| mind(&p, i)).collect();
    let brain = before.iter().flatten().next().unwrap().clone();
    let from = stock::from_numbers(&[&brain[..], &[f32::NAN; N_GENES], &[7.0]].concat());
    p.more_land(5, from);
    let all = p.world.agents.len();
    assert!(all > first + 1);
    assert!((0..first).all(|i| mind(&p, i) == before[i]));
    assert_eq!(mind(&p, first), Some(brain));
    let new = first..all;
    assert!(new.clone().all(|i| new.clone().all(|j| i == j || p.world.knows(i, j) > KNOWN)));
    assert!(new.clone().all(|i| (0..first).all(|j| p.world.knows(i, j) == 0.0)));
    p.tick();
}

/// How much of the block of tile t the family of person i has.
fn part(w: &World, i: usize, t: usize) -> f32 {
    let family = w.household_of(i);
    w.holds_at(t).iter().find(|h| h.family == family).map_or(0.0, |h| h.how)
}

/// Ticks in which people sleep where they are and want for nothing.
fn stay(w: &mut World, n: usize, ticks: i32) {
    for _ in 0..ticks {
        (0..n).for_each(|i| feed(w, i));
        w.step(&vec![REST; w.agents.len()]);
    }
}

#[test]
fn land_is_taken_slowly_and_lost_slowly() {
    let (mut w, t) = people(1, 0, HOMES);
    stay(&mut w, 1, 40);
    let visit = part(&w, 0, t);
    assert!(visit > 0.0 && visit < 0.05, "a visit takes nothing: {visit}");
    stay(&mut w, 1, 4 * DAY);
    let lived = part(&w, 0, t);
    assert!(lived > HELD, "and living there does: {lived}");
    w.agents.x[0] += 12.0;
    stay(&mut w, 1, DAY / 2);
    let left = part(&w, 0, t);
    assert!(left > 0.6 * lived && left < lived, "it does not fall to others at once: {left}");
}

#[test]
fn a_stranger_who_passes_changes_no_border_and_one_who_stays_disputes_it() {
    let (mut w, t) = people(2, 4, HOMES);
    let b = w.block_of(t);
    let (mine, theirs) = (w.household_of(0), w.household_of(1));
    w.holds.0[b][0] = isosim_engine::world::holds::Hold { family: mine, how: 0.8 };
    w.agents.x[0] += 4.0;
    w.agents.x[1] -= 4.0;
    stay(&mut w, 2, 40);
    let holder = |w: &World| {
        let all = w.holds_at(t);
        all.iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap().family
    };
    assert_eq!(holder(&w), mine);
    stay(&mut w, 2, DAY);
    assert!(part(&w, 1, t) > 0.1 && holder(&w) == mine);
    stay(&mut w, 2, 4 * DAY);
    assert_eq!(holder(&w), theirs);
}

#[test]
fn all_parts_of_a_block_together_are_never_more_than_all_of_it() {
    let mut holds = isosim_engine::world::holds::Holds::new(8, 8);
    let mut dice = isosim_engine::rng::Rng::from_seed(1);
    for _ in 0..5_000 {
        holds.use_land(dice.below(4), dice.below(6) as i32, dice.unit() as f32);
        assert!(holds.0.iter().all(|b| b.iter().map(|h| h.how).sum::<f32>() < 1.001));
        assert!(holds.0.iter().flatten().all(|h| h.how >= 0.0));
    }
}
