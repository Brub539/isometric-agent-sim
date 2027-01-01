//! What the rules about liking and fear, talk, and a master with a helper promise.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

/// n grown strangers, well and awake, beside each other on open grass, and nobody else.
fn people(n: usize) -> World {
    let set = Settings { w: 48, h: 48, founders: 40, parts: EVERY_PART & !WEATHER };
    let mut w = World::new(set, 3);
    w.animals.food.fill(0.0);
    let flat = |w: &World, t: usize| {
        (-1..=1).all(|dy| {
            (-1..=1).all(|dx| {
                w.map.grid.tile((t % 48) as i32 + dx, (t / 48) as i32 + dy).is_some_and(|u| {
                    w.map.kind[u] > FRESH
                        && w.map.kind[u] != SNOW
                        && w.map.kind[u] != ROCK
                        && w.map.level[u] == w.map.level[t]
                })
            })
        })
    };
    let t = (0..48 * 48).find(|&t| flat(&w, t)).unwrap();
    w.tick = DAY / 4;
    for i in 0..w.agents.len() {
        let a = &mut w.agents;
        (a.line[i], a.mother[i], a.father[i], a.mother_row[i], a.father_row[i]) =
            (a.uid[i], -1, -1, -1, -1);
        (a.house[i], a.home[i], a.age[i]) = (w.next_house, -1, 25 * LIFE_YEAR);
        w.next_house += 1;
        (a.x[i], a.y[i]) = w.map.grid.centre(t);
        a.x[i] += 0.3 * (i % 3) as f64;
        (a.genes[i], a.frailty[i], a.practice[i]) = ([0.5; N_GENES], 0.0, [0.0; TRADES]);
        (a.mass[i], a.spear[i], a.gift[i]) = (a.mass[0], 0.0, [0.0; TRADES]);
        a.energy[i] = if i < n { 0.9 * a.cap[i] } else { 0.0 };
        (a.water[i], a.core[i], a.tired[i], a.asleep[i], a.hurt[i]) =
            (WATER_FULL, 37.0, 0.1, 0, 0.0);
        for j in 0..i {
            w.known.set(i, j, 0.0);
            w.regard.set(i, j, 0.0, 0.0);
            w.regard.set(j, i, 0.0, 0.0);
        }
    }
    w.look_around();
    w
}

fn ticks(w: &mut World, n: usize, acts: &[u8]) {
    let mut all = vec![REST; w.agents.len()];
    all[..acts.len()].copy_from_slice(acts);
    (0..n).for_each(|_| w.step(&all));
}

fn feeds(w: &mut World, i: usize, j: usize) {
    (w.agents.held_look[i], w.agents.held[i], w.agents.gut[j]) = (0, 0.4, 0.0);
    w.agents.meets[i] = w.agents.uid[j];
    w.give(i);
}

#[test]
fn a_gift_wins_whoever_was_hungry_and_not_the_giver() {
    let gift = |full: f64| {
        let mut w = people(2);
        (w.agents.energy[1], w.agents.broth[1]) = (full * w.agents.cap[1], 0.0);
        feeds(&mut w, 0, 1);
        assert_eq!(w.likes(0, 1), 0.0);
        w.likes(1, 0)
    };
    assert!(gift(0.2) > 3.0 * gift(0.8) && gift(0.8) > 0.0);
}

#[test]
fn those_who_see_it_think_better_of_whoever_helps_somebody_they_are_fond_of() {
    let mut w = people(4);
    (w.known.set(2, 1, 1.0), w.regard.set(2, 1, 0.8, 0.0));
    w.agents.energy[1] = 0.1 * w.agents.cap[1];
    feeds(&mut w, 0, 1);
    assert!(w.likes(2, 0) > 0.05 && w.likes(3, 0) == 0.0);
}

#[test]
fn a_blow_ends_liking_and_begins_fear() {
    let mut w = people(4);
    w.regard.set(1, 0, 0.9, 0.0);
    (w.known.set(2, 1, 1.0), w.regard.set(2, 1, 0.8, 0.0));
    (w.known.set(3, 1, 1.0), w.regard.set(3, 1, -0.8, 0.0));
    w.agents.meets[0] = w.agents.uid[1];
    w.hit(0);
    assert!(w.likes(1, 0) < 0.0 && w.awe(1, 0) >= FEARS_BLOWS[0] * 0.5);
    assert!(
        w.likes(2, 0) < 0.0 && w.likes(3, 0) > 0.0,
        "a friend and an enemy of whoever was struck"
    );
    assert!(w.fears(2, 0) > 0.0 && w.fears(3, 0) > 0.0 && w.fears(0, 1) == 0.0);
}

#[test]
fn nobody_fears_who_can_do_nothing_and_liking_has_nothing_to_do_with_it() {
    let mut w = people(2);
    w.regard.set(1, 0, 0.7, 0.8);
    let strong = w.awe(1, 0);
    assert!(strong > 0.5);
    w.agents.hurt[0] = 0.8;
    assert!(w.awe(1, 0) < 0.35 * strong);
    (w.agents.hurt[0], w.agents.age[0]) = (0.0, 80 * LIFE_YEAR);
    assert!(w.awe(1, 0) < 0.5 * strong);
    (w.agents.age[0], w.agents.asleep[0]) = (25 * LIFE_YEAR, 10);
    assert_eq!(w.awe(1, 0), 0.0);
    assert_eq!(w.likes(1, 0), 0.7);
}

#[test]
fn fear_is_forgotten_sooner_than_liking() {
    let mut w = people(2);
    w.agents.x[1] += 6.0;
    w.regard.set(1, 0, 0.8, 0.8);
    ticks(&mut w, 640, &[]);
    assert!(w.fears(1, 0) < 0.45 && w.likes(1, 0) > 0.6, "{} {}", w.fears(1, 0), w.likes(1, 0));
}

#[test]
fn talk_brings_the_name_of_somebody_to_one_who_never_met_them() {
    let heard = |trust: f32| {
        let mut w = people(3);
        w.agents.x[2] += 14.0;
        w.regard.set(0, 2, -0.9, 0.6);
        (w.known.set(0, 1, trust), w.regard.set(1, 0, 0.5, 0.0));
        ticks(&mut w, 24, &[]);
        (w.likes(1, 2), w.fears(1, 2))
    };
    let (friend, stranger) = (heard(1.0), heard(0.1));
    assert!(friend.0 < -0.2 && friend.1 > 0.1, "{friend:?}");
    assert!(stranger.0 > 0.5 * friend.0, "whoever is not trusted is hardly believed: {stranger:?}");
}

#[test]
fn a_newborn_does_not_take_over_what_people_felt_for_whoever_had_its_row() {
    let mut w = people(3);
    w.regard.set(1, 0, -0.9, 0.9);
    w.agents.energy[0] = 0.0;
    w.agents.died[0] = LIVING;
    (w.agents.female[1], w.agents.pregnant[1], w.agents.sire[1], w.agents.sire_row[1]) =
        (true, 1, w.agents.uid[2], 2);
    w.agents.unborn[1] = w.agents.genes[1];
    w.deliver();
    let c = (0..w.agents.len()).find(|&c| w.agents.born[c] > 0).expect("a child");
    assert_eq!((w.likes(1, c), w.fears(1, c)), (LOVES_ITS_OWN, 0.0));
}

#[test]
fn one_can_speak_for_all_by_being_liked_or_by_being_feared() {
    let mut w = people(3);
    (0..3).for_each(|i| (0..i).for_each(|j| w.known.set(i, j, 0.8)));
    let plain = w.follows_word_of(2, 0);
    w.regard.set(2, 0, 0.9, 0.0);
    let liked = w.follows_word_of(2, 0);
    w.regard.set(2, 0, -0.6, 0.9);
    let feared = w.follows_word_of(2, 0);
    w.agents.hurt[0] = 0.95;
    assert!(liked > plain && feared > plain && w.follows_word_of(2, 0) < 0.1);
}

/// Two people of whom the first has a trade, and the second goes along with it for a while.
fn at_work(ticks_: usize, begin: impl Fn(&mut World)) -> World {
    let mut w = people(2);
    w.agents.practice[0][WOODWORK] = 0.65;
    begin(&mut w);
    let t = w.tile(0);
    w.begin_goal(0, WALL, t, None);
    w.begin_goal(1, WALL, t, None);
    w.agents.helps[1] = w.agents.uid[0];
    ticks(&mut w, ticks_, &[]);
    w
}

#[test]
fn whoever_goes_along_with_somebody_better_becomes_their_helper() {
    let long = TRIAL as usize + 2 * TALK_EVERY as usize;
    assert_eq!(at_work(long / 3, |_| ()).master_of(1), None);
    assert_eq!(at_work(long, |_| ()).master_of(1), Some(0));
    assert_eq!(
        at_work(long, |w| w.agents.practice[1][WOODWORK] = 0.6).master_of(1),
        None,
        "nothing to learn"
    );
    assert_eq!(at_work(long, |w| w.regard.set(0, 1, -0.5, 0.0)).master_of(1), None, "not wanted");
}

#[test]
fn whoever_works_beside_a_better_one_whom_it_knows_becomes_their_helper() {
    let beside = |known: f32| {
        let mut w = at_work(0, |w| w.known.set(0, 1, known));
        w.agents.helps[1] = -1;
        ticks(&mut w, TRIAL as usize + 2 * TALK_EVERY as usize, &[]);
        w.master_of(1)
    };
    assert_eq!((beside(1.0), beside(0.0)), (Some(0), None));
}

#[test]
fn a_helper_learns_faster_beside_its_master_until_it_knows_the_trade() {
    let mut w = at_work(80, |_| ());
    let alone = {
        let mut w = w.clone();
        w.agents.x[0] += 10.0;
        w.look_around();
        let was = w.agents.practice[1][WOODWORK];
        w.practise(1, WOODWORK);
        w.agents.practice[1][WOODWORK] - was
    };
    let was = w.agents.practice[1][WOODWORK];
    w.practise(1, WOODWORK);
    assert!(w.agents.practice[1][WOODWORK] - was > 1.4 * alone);
    w.agents.practice[1][WOODWORK] = 0.72;
    w.events.clear();
    ticks(&mut w, 1, &[]);
    let mut learnt = false;
    for _ in 0..TALK_EVERY {
        learnt |= w.events.iter().any(|e| e.kind == Kind::Learnt);
        ticks(&mut w, 1, &[]);
    }
    assert!(learnt && w.master_of(1).is_none());
}

#[test]
fn a_tie_ends_by_a_blow_by_going_apart_and_by_death_and_then_the_helper_takes_over() {
    let mut w = at_work(80, |_| ());
    let mut struck = w.clone();
    struck.agents.meets[0] = struck.agents.uid[1];
    struck.hit(0);
    ticks(&mut struck, TALK_EVERY as usize + 1, &[]);
    assert_eq!(struck.master_of(1), None);
    let mut apart = w.clone();
    apart.agents.helps[1] = -1;
    apart.agents.together_at[1] = apart.tick - APART_FOR - 1;
    ticks(&mut apart, TALK_EVERY as usize + 1, &[]);
    assert_eq!(apart.master_of(1), None);
    (w.agents.tool[0], w.agents.iron[0], w.agents.tool[1]) = (0.9, 0.8, 0.1);
    w.die(0, OLD);
    assert_eq!((w.agents.tool[1], w.agents.iron[1], w.agents.master[1]), (0.9, 0.8, -1));
}

#[test]
fn a_master_works_faster_with_a_hand_more_and_a_craft_can_be_learnt_by_handing() {
    let mut w = at_work(80, |_| ());
    assert!(w.with_a_hand(0) > 1.0);
    (w.agents.helps[1], w.agents.goal_at[1]) = (-1, -1);
    assert_eq!(w.with_a_hand(0), 1.0, "at work of its own");
    // A barrel is no work for two, but one can hand the staves.
    w.agents.goal[0] = COOPER;
    assert!(w.may_hand(1, 0) && !w.may_join(1, 0));
    w.join_in(1, 0);
    assert_eq!((w.agents.goal[1], w.agents.helps[1]), (VISIT, w.agents.uid[0]));
    assert!(matches!(w.pursue(1), Do::Act(_)));
    let was = w.agents.practice[1][WOODWORK];
    ticks(&mut w, TALK_EVERY as usize, &[]);
    assert!(w.agents.practice[1][WOODWORK] > was);
}

#[test]
fn a_gift_makes_a_trade_come_sooner_and_half_of_it_is_inherited() {
    let mut w = people(4);
    (w.agents.gift[0][WOODWORK], w.agents.gift[1][WOODWORK]) = (1.0, -1.0);
    (0..3).for_each(|i| w.take_up_trade(i, WOODWORK));
    for _ in 0..40 {
        (0..3).for_each(|i| w.practise(i, WOODWORK));
    }
    let skill = |i: usize| w.agents.practice[i][WOODWORK];
    assert!(skill(0) > 1.5 * skill(2) && skill(2) > 1.5 * skill(1));
    let child = |w: &mut World, gift: f64| {
        (w.agents.gift[0], w.agents.gift[1]) = ([gift; TRADES], [gift; TRADES]);
        (0..100)
            .map(|_| (w.give_nature(3, Some((0, 1))), w.agents.gift[3][FIELDWORK]).1)
            .sum::<f64>()
            / 100.0
    };
    assert!(child(&mut w, 0.8) > 0.3 && child(&mut w, -0.8) < -0.3);
}
