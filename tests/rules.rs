//! What the rules of the world promise.

use isosim_engine::agent::hands::Source;
use isosim_engine::agent::senses::Senses;
use isosim_engine::constants::*;
use isosim_engine::planner::Planner;
use isosim_engine::rng::Rng;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::climate::climate_of;
use isosim_engine::world::plants::{Seed, FIRST, SOWN};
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

fn world(founders: usize, without: u32) -> World {
    let set = Settings { w: 32, h: 32, founders, parts: EVERYTHING & !without };
    let mut w = World::new(set, 3);
    w.sizes = std::array::from_fn(|k| isosim_engine::world::squares::usual_size(k, true)); // one square each: how large ones do is in squares.rs
    w
}

/// Puts the first few foragers on one tile of grass, grown, full and well, and everyone else out of
/// the world.
fn meet(w: &mut World, n: usize) -> usize {
    w.animals.food.fill(0.0);
    let t = (0..w.map.kind.len())
        .find(|&t| {
            let firm = w.carries_home(t) == HOUSE;
            firm && w.map.kind[t] == GRASS && w.map.level[t] == w.map.level[t + 1]
        })
        .unwrap();
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    for i in 0..w.agents.len() {
        (w.agents.line[i], w.agents.mother[i], w.agents.father[i]) = (w.agents.uid[i], -1, -1);
        (w.agents.mother_row[i], w.agents.father_row[i]) = (-1, -1);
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

/// What everyone does when only the first forager does anything.
fn alone(w: &World, act: u8) -> Vec<u8> {
    let mut acts = vec![REST; w.agents.len()];
    acts[0] = act;
    acts
}

fn act_for(w: &mut World, ticks: usize, acts: &[u8]) {
    for _ in 0..ticks {
        w.step(acts);
    }
}

fn hold(w: &mut World, i: usize, amount: f64) {
    (w.agents.held_look[i], w.agents.held[i]) = (0, amount);
}

/// No sun, and an air so cold that walls and bedding are worth all they can be.
fn by_a_cold_night(w: &mut World) {
    w.tick = DAY - 1;
    w.map.warmth.fill(0.0);
}

/// The first forager builds until a house stands on tile t.
fn house(w: &mut World, t: usize) {
    while w.roof(t) < HOUSE - 1e-6 {
        lay_up(w, t);
    }
}

/// Builds for a tick with whatever the next stage takes: wood, or blocks cut from stone.
fn lay_up(w: &mut World, t: usize) {
    let blocks = w.roof(t) >= SOUND_HUT;
    (w.agents.load[0], w.agents.rock[0], w.agents.ore[0]) = (1.0, blocks, false);
    w.agents.cut[0] = blocks as u8 as f64;
    assert!(
        w.build(0, t) > 0.0,
        "stuck at {} of {HOUSE}, on {} with a home at {} and {}",
        w.roof(t),
        w.map.kind[t],
        w.agents.home[0],
        w.agents.load[0]
    );
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The same moment is asked about twice, see `moments`.
#[test]
fn a_copy_goes_on_as_the_world_itself() {
    let mut w = world(24, 0);
    let walk = |w: &mut World| {
        for t in 0..60 {
            let acts: Vec<u8> = (0..w.agents.len()).map(|i| ((t + i) % 9) as u8).collect();
            w.step(&acts);
        }
    };
    walk(&mut w);
    let mut copy = w.clone();
    walk(&mut w);
    walk(&mut copy);
    assert_eq!((&w.agents.x, &w.agents.energy), (&copy.agents.x, &copy.agents.energy));
    assert_eq!((&w.plants.biomass, &w.animals.x), (&copy.plants.biomass, &copy.animals.x));
}

#[test]
fn the_same_seed_gives_the_same_history() {
    let live = |seed: u64| {
        let set = Settings { w: 32, h: 32, founders: 30, parts: EVERYTHING };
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
        w.step(&alone(&w, REST));
        assert_eq!(w.agents.died[0], why);
    }
}

#[test]
fn nobody_outlives_the_oldest_age() {
    let mut w = world(1, 0);
    meet(&mut w, 1);
    w.agents.age[0] = MAX_AGE - 1;
    w.step(&alone(&w, REST));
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
        w.step(&alone(&w, a));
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
    w.agents.gut[1] = 0.5;
    let before = all(&w);
    w.give(0);
    assert!(
        near(all(&w), before) && w.agents.gut[1] > 0.5 && w.agents.helped[1] == w.agents.uid[0]
    );
    w.hit(1);
    assert!(near(all(&w), before) && w.agents.held[1] > 0.0 && w.agents.held[0] == 0.0);
    assert!(w.agents.hurt[0] > 0.0, "the blow hurts");
    assert_eq!(w.agents.hurt[1], 0.0, "whether to strike back is up to the struck");
    w.drop_held(1);
    assert!(near(all(&w), before) && w.tiles.pile[t] > 0.0);
}

#[test]
fn by_night_nothing_can_be_picked_and_what_lies_there_can_be_eaten() {
    let mut w = world(1, AGEING | WEATHER);
    let t = meet(&mut w, 1);
    if w.tiles.plant_at[t] < 0 {
        w.sprout(t, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 1.0, SOWN);
    }
    let eats = |w: &mut World| {
        w.agents.gut[0] = 0.0;
        let source = w.within_reach(0, t).map(|(from, _)| from);
        w.eat(0, t);
        (source, w.agents.gut[0] > 0.0)
    };
    w.tick = DAY * 9 / 10;
    assert_eq!(eats(&mut w), (None, false));
    hold(&mut w, 0, 0.2);
    w.drop_held(0);
    assert_eq!(eats(&mut w), (Some(Source::Pile), true));
}

#[test]
fn a_full_body_lasts_from_one_noon_to_the_next() {
    for years in [4, 7, 30] {
        let mut w = world(1, WEATHER | TEMPERATURE);
        meet(&mut w, 1);
        w.agents.age[0] = years * LIFE_YEAR;
        w.resize(0);
        w.agents.energy[0] = w.agents.cap[0];
        w.tick = DAY / 3;
        for _ in 0..DAY {
            w.agents.water[0] = WATER_FULL;
            w.step(&alone(&w, REST));
        }
        assert_eq!(w.agents.died[0], LIVING, "aged {years}");
    }
}

#[test]
fn children_come_when_there_is_enough() {
    // At 60% full two people have none, unless the island is told that it will do. Nearly full is enough.
    for (full, asks, children) in [(0.6, BIRTH_FULL, false), (0.6, 0.55, true), (0.95, BIRTH_FULL, true)] {
        let mut w = world(2, AGEING | DISEASE);
        meet(&mut w, 2);
        w.birth_full = asks;
        (w.agents.female[0], w.agents.female[1]) = (true, false);
        for i in 0..2 {
            (w.agents.genes[i], w.agents.pregnant[i], w.agents.rest[i]) = ([0.5; N_GENES], 0, 0);
            w.agents.energy[i] = full * w.agents.cap[i];
        }
        w.court();
        (0..2).for_each(|i| w.woo(i));
        w.conceive();
        assert_eq!(w.agents.pregnant[0] > 0, children, "{full} full, where {asks} is asked for");
    }
}

#[test]
fn a_child_gets_its_genes_from_two_parents_who_pay() {
    let mut w = world(2, AGEING | DISEASE);
    meet(&mut w, 2);
    (w.agents.female[0], w.agents.female[1]) = (true, false);
    (w.agents.genes[0], w.agents.genes[1]) = ([0.45; N_GENES], [0.55; N_GENES]);
    (w.agents.pregnant[0], w.agents.pregnant[1]) = (0, 0);
    (w.agents.rest[0], w.agents.rest[1]) = (0, 0);
    (0..2).for_each(|i| w.agents.energy[i] = w.agents.cap[i]);
    w.court();
    w.woo(0);
    w.conceive();
    assert_eq!(w.agents.pregnant[0], 0, "it takes two who want a child");
    w.woo(1);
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
fn a_home_is_built_warms_shelters_and_stays_with_who_lives_there() {
    let mut w = world(2, AGEING | WEATHER);
    let t = meet(&mut w, 2);
    by_a_cold_night(&mut w);
    let outside = w.feels(0, t, 0.0);
    for _ in 0..200 {
        build!(w, 0, t);
    }
    let h = w.home_on(t).unwrap();
    assert_eq!(w.homes.strength[h], HOUSE);
    assert!(w.feels(0, t, 0.0) - outside >= 0.9 * HOME_WARMTH[3]);
    w.agents.home[1] = t as i32;
    w.die(0, STARVED);
    assert_eq!(w.homes.owner[h], w.agents.uid[1]);
    assert!(w.events.iter().any(|e| e.kind == Kind::Inherited));
}

#[test]
fn walls_warm_only_while_it_is_cold() {
    let mut w = world(2, AGEING | WEATHER);
    let t = meet(&mut w, 2);
    by_a_cold_night(&mut w);
    let warmer = |w: &mut World, air: f64| {
        w.map.warmth[t] += air - w.air(t, 0.0);
        let open = w.feels(0, t, 0.0);
        house(w, t);
        let more = w.feels(0, t, 0.0) - open;
        w.homes.strength.fill(0.0);
        more
    };
    assert!(warmer(&mut w, 0.0) > 0.9 * HOME_WARMTH[3]);
    assert!(warmer(&mut w, 30.0) <= 0.0, "a house is no hotter than the shade on a hot day");
}

#[test]
fn only_sleep_makes_up_for_being_awake() {
    let mut w = world(2, AGEING | WEATHER | TEMPERATURE);
    meet(&mut w, 2);
    w.agents.tired.fill(0.5);
    w.agents.hurt.fill(0.3);
    let acts = alone(&w, SLEEP);
    act_for(&mut w, 1, &acts);
    let rest = vec![REST; w.agents.len()];
    act_for(&mut w, 2 * SLEEP_CYCLE as usize, &rest);
    assert!(w.agents.asleep[0] > 0, "one sleeps on until one has slept enough");
    assert!(w.agents.tired[0] < 0.3 && w.agents.tired[1] > 0.5);
    assert!(w.agents.hurt[0] < 0.1 && w.agents.hurt[1] > 0.2, "sleep heals");
    let before = w.agents.hurt[1];
    w.hit(1);
    assert!(w.agents.asleep[0] == 0 && w.agents.hurt[1] == before, "a sleeper can't strike back");
    w.agents.tired[1] = 1.0;
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.agents.asleep[1] > 0, "whoever is tired out falls asleep on the spot");
    w.agents.tired[1] = 0.001;
    act_for(&mut w, 1, &rest);
    assert_eq!(w.agents.asleep[1], 0, "nobody sleeps on who is rested");
}

#[test]
fn a_storm_soaks_whoever_has_no_roof() {
    let mut w = world(2, AGEING);
    let t = meet(&mut w, 2);
    by_a_cold_night(&mut w);
    w.weather[0] = 100;
    let rest = vec![REST; w.agents.len()];
    act_for(&mut w, 40, &rest);
    assert!(w.agents.soaked[0] == 1.0);
    let wet = w.feels(0, t, 0.0);
    // Nobody builds in the snow that such a storm leaves.
    w.map.kind[t] = GRASS;
    house(&mut w, t);
    w.weather[0] = 0;
    act_for(&mut w, 160, &rest);
    w.weather[0] = 100;
    act_for(&mut w, 40, &rest);
    assert!(w.agents.soaked[0] == 0.0, "a roof keeps dry");
    assert!(w.feels(0, t, 0.0) - wet > HOME_WARMTH[3] + WIND_CHILL);
}

/// Two strangers: the first at home in a house, the second before its door.
fn siege() -> (World, usize, usize) {
    let mut w = world(2, AGEING);
    let t = meet(&mut w, 2);
    house(&mut w, t);
    w.agents.x[1] += 1.0;
    w.step(&vec![REST; w.agents.len()]);
    let h = w.home_on(t).unwrap();
    (w, t, h)
}

fn break_in(w: &mut World, h: usize) {
    let blows = (0..100).take_while(|_| {
        w.batter(1, h, 1.0);
        w.shut(h)
    });
    assert!(blows.count() > 10, "a sound door holds for a while");
}

#[test]
fn strangers_must_break_in() {
    let (mut w, t, h) = siege();
    assert!(w.may_enter(0, t) && !w.may_enter(1, t));
    assert_eq!(w.strange_home(1), Some(h));
    break_in(&mut w, h);
    assert!(w.may_enter(1, t), "nothing but a door keeps anyone out");
    assert!(!w.can_build(1, t), "it is not theirs while a grown-up of the household is in");
}

#[test]
fn whoever_moves_into_the_home_of_others_keeps_it_and_no_reward_is_dealt_out_for_it() {
    let (mut w, t, h) = siege();
    w.tiles.pile_look[t] = 0;
    w.tiles.pile[t] = 5.0;
    break_in(&mut w, h);
    w.agents.x[0] += 5.0;
    let before = w.comfort(1);
    assert_eq!(build!(w, 1, t), 0.0, "its family may come back");
    w.homes.kept[h] = w.tick - GIVEN_UP - 1;
    assert!(build!(w, 1, t) > 0.0);
    assert_eq!((w.homes.owner[h], w.agents.home[0]), (w.agents.uid[1], -1));
    assert!(w.reward(1, before).abs() < 1e-9, "only eating what is there does it good");
    assert!(!w.may_enter(0, t) || w.guards(h) == 0);
}

#[test]
fn a_bar_takes_wood_and_somebody_inside() {
    let (mut w, t, h) = siege();
    let sound = w.homes.door[h];
    build!(w, 0, t);
    assert_eq!(w.homes.door[h], sound, "no wood, no bar");
    w.homes.wood[h] = WOODPILE;
    for _ in 0..100 {
        build!(w, 0, t);
    }
    assert!(near(w.homes.door[h], sound + BAR) && near(w.homes.wood[h], WOODPILE - BAR * BAR_WOOD));
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.homes.door[h] > sound);
    w.agents.x[0] += 5.0;
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.homes.door[h] <= sound, "nobody holds it");
}

#[test]
fn a_blow_out_of_the_door_is_not_returned() {
    let (mut w, _, _) = siege();
    assert!(w.reaches(0, 1) && !w.reaches(1, 0));
    w.hit(0);
    assert!(w.agents.hurt[1] > 0.0 && w.agents.hurt[0] == 0.0);
}

#[test]
fn a_home_that_nobody_owns_stands_open() {
    let (mut w, t, h) = siege();
    w.agents.line[1] += 1;
    w.die(0, STARVED);
    assert_eq!(w.homes.owner[h], -1);
    assert!(w.may_enter(1, t) && w.can_build(1, t));
}

#[test]
fn a_mind_knows_whom_its_hands_would_reach() {
    let mut w = world(3, AGEING);
    meet(&mut w, 3);
    w.agents.mother[2] = w.agents.uid[0];
    w.agents.energy[2] = 0.2 * w.agents.cap[2];
    hold(&mut w, 0, 0.5);
    let load = 0.5 * HANDS * w.agents.mass[1];
    hold(&mut w, 1, load);
    w.agents.x[2] += 0.5;
    let mut s = Senses::default();
    w.sense(0, &mut s);
    assert_eq!((s.feeds, s.faces), (1, 1), "the nearest");
    w.agents.line[2] = w.agents.line[0];
    w.agents.meets[0] = w.agents.uid[2];
    w.sense(0, &mut s);
    assert_eq!((s.feeds, s.faces), (2, 2), "whoever it walked up to");
    assert!(s.me[S_FEEDS] > 0.7 && s.me[S_FEEDS_KIN] == 1.0);
    assert!(s.me[S_FACES] == 0.0 && s.me[S_FACES_KIN] == 1.0);
    w.give(0);
    assert_eq!(w.agents.helped[2], w.agents.uid[0]);
}

/// Does someone with a sharp tool who runs after the nearest grazer for a day bring it down? `many` go together. `stands`: do
/// the animals fight back?
fn hunt_for_a_day(seed: u64, many: usize, stands: bool) -> bool {
    let set = Settings { w: 64, h: 64, founders: 45, parts: EVERYTHING };
    let mut w = World::new(set, seed);
    (w.spares, w.stands) = (false, stands);
    let who: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] > ADULT).take(many).collect();
    let away = |w: &World, a: usize| {
        (w.animals.x[a] - w.agents.x[who[0]]).hypot(w.animals.y[a] - w.agents.y[who[0]])
    };
    let prey = (0..w.animals.len()).filter(|&a| w.animals.kind[a] == GRAZER);
    let prey = prey.min_by(|&a, &b| away(&w, a).total_cmp(&away(&w, b))).unwrap();
    // Close enough to see it.
    for &i in &who {
        (w.agents.x[i], w.agents.y[i]) = (w.animals.x[prey] + 2.0, w.animals.y[prey]);
    }
    for _ in 0..DAY {
        let mut acts = vec![REST; w.agents.len()];
        for &i in &who {
            w.agents.tool[i] = 1.0;
            let near = w.wild_neighbour(i) == Some(prey);
            acts[i] = match w.quarry(i, prey) {
                _ if near => HUNT,
                Some(t) => w.step_towards(i, t).unwrap_or(REST),
                None => REST,
            };
        }
        w.step(&acts);
        if w.animals.food[prey] <= 0.0 {
            let hunted = w.events.iter().find(|e| e.kind == Kind::Hunted);
            let meat = |t: u32| w.tiles.pile_look[t as usize] == MEAT as i8;
            assert!(hunted.is_none_or(|e| meat(e.tile)), "it leaves meat");
            return hunted.is_some();
        }
    }
    false
}

#[test]
fn whoever_keeps_after_prey_mostly_brings_it_down() {
    let caught = (1..=20).filter(|&seed| hunt_for_a_day(seed, 1, false)).count();
    assert!(caught >= 10, "{caught} of 20, though some get away into the forest");
}

/// A herd that stands by its own is often too much for one, and not for three.
#[test]
fn company_helps_against_a_herd_that_stands() {
    let caught = |many: usize| (1..=40).filter(|&seed| hunt_for_a_day(seed, many, true)).count();
    let (one, three) = (caught(1), caught(3));
    assert!(three > one + 6, "three {three} of 40, one {one}");
}

#[test]
fn a_store_keeps_food_longer_than_the_ground() {
    let left = |home: bool| {
        let mut w = world(1, AGEING | WEATHER);
        let t = meet(&mut w, 1);
        if home {
            house(&mut w, t);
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

/// However hard the winter, what lies in the ground stays, and it is little.
#[test]
fn frost_takes_the_leaves_and_leaves_the_roots() {
    let from = |tick: i32| {
        let mut w = world(0, CLIMATE);
        (w.tick, w.winter) = (tick, HARD);
        for _ in 0..YEAR / 5 {
            w.tick += 1;
            w.tend_plants();
        }
        w
    };
    let fed = |w: &World| (0..w.plants.len()).map(|f| w.leaves(f)).sum::<f64>();
    let (w, summer) = (from(3 * YEAR / 4), from(YEAR / 4));
    assert!(fed(&w) < 0.9 * fed(&summer), "{} and {}", fed(&w), fed(&summer));
    // Some coasts never freeze, and on a mild island nearly nothing does.
    let froze = |f: &usize| w.growing_warmth(w.plants.tile[*f] as usize) <= 0.0;
    let most = (0..w.plants.len()).filter(froze).fold(0.0f64, |m, f| m.max(w.plants.biomass[f]));
    assert!(most <= ROOTS + FROSTPROOF + 0.05, "the best plant still holds {most}");
}

#[test]
fn one_winter_in_five_is_hard() {
    let mut w = world(0, 0);
    let mut hard = 0;
    for _ in 0..300 {
        w.tick = YEAR / 4;
        w.change_weather();
        hard += (w.winter > 1.0) as i32;
        w.tick = 0;
        w.change_weather();
        assert_eq!(w.winter, 1.0, "it ends in spring");
    }
    assert!((40..=80).contains(&hard), "{hard} of 300");
}

/// The same warmth in spring and in autumn, and yet anybody can tell which it is, and that a hard
/// winter lies ahead.
#[test]
fn the_days_tell_what_season_comes_next() {
    let mut w = world(8, 0);
    let mut feel = |tick, winter| {
        (w.tick, w.winter) = (tick, winter);
        let mut s = Senses::default();
        w.sense(0, &mut s);
        [s.me[S_SEASON], s.me[S_TURNS]]
    };
    let (spring, autumn, before_a_hard_one) =
        (feel(100, 1.0), feel(YEAR / 2 - 100, 1.0), feel(YEAR / 2 - 100, HARD));
    assert!((spring[0] - autumn[0]).abs() < 1e-6 && spring[1] > 0.5 && autumn[1] < -0.5);
    assert!(before_a_hard_one[0] < autumn[0] - 0.1);
}

/// Every valley can feed people, also on the dry side of an island.
#[test]
fn rivers_water_their_banks() {
    for seed in 1..=8 {
        let set = Settings { w: 96, h: 96, founders: 0, parts: EVERYTHING };
        let map = World::new(set, seed).map;
        for t in (0..map.kind.len()).filter(|&t| map.kind[t] == FRESH) {
            map.grid.sides(t, |n| assert!(map.kind[n] <= FRESH || map.rain[n] >= BANKS[0]));
        }
    }
}

#[test]
fn a_wounded_hunter_keeps_away_from_people() {
    let met = |wound: f64| {
        let mut w = world(4, 0);
        let t = meet(&mut w, 1);
        let open = |&(dx, dy): &(i32, i32)| {
            let (x, y) = w.map.grid.place(t);
            (1..=2).all(|k| {
                let n = w.map.grid.tile(x + k * dx, y + k * dy);
                n.is_some_and(|n| w.map.kind[n] > FRESH && w.map.level[n] == w.map.level[t])
            })
        };
        let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().find(open).unwrap();
        let (dx, dy) = (2.0 * dx as f64, 2.0 * dy as f64);
        let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == HUNTER).unwrap();
        (w.animals.food[a], w.animals.hurt[a], w.animals.age[a]) = (0.5 * HUNGRY, wound, GROWN_AT);
        (w.animals.x[a], w.animals.y[a]) = (w.agents.x[0] + dx, w.agents.y[0] + dy);
        w.tick = DAY * 4 / 5; // hunters are out by night
        let mut closest = f64::MAX;
        for _ in 0..12 {
            w.step(&vec![REST; w.agents.len()]);
            let (ex, ey) = (w.animals.x[a] - w.agents.x[0], w.animals.y[a] - w.agents.y[0]);
            closest = closest.min(ex.hypot(ey));
        }
        closest
    };
    assert!(met(0.0) < 1.0, "a healthy one comes for them");
    assert!(met(2.0 * WARY) > 1.5);
}

/// Lives on under hand-written rules, and looks at the world before and after every tick.
fn live(size: usize, people: usize, ticks: usize, mut look: impl FnMut(&World, &World)) -> World {
    let set = Settings { w: size, h: size, founders: people, parts: EVERYTHING };
    let mut planner = Planner::new(7, [u32::MAX; 2], 1.0);
    let (mut w, mut before, mut acts) = (World::new(set, 7), World::new(set, 7), vec![]);
    for _ in 0..ticks {
        planner.decide(&w, &mut acts);
        w.step(&acts);
        look(&before, &w);
        before.step(&acts);
    }
    w
}

#[test]
fn everything_alive_has_a_parent_or_was_here_first() {
    let (mut people, mut animals, mut born) = (0, 0, [0; 3]);
    live(48, 30, 3000, |before, now| {
        (people, animals) = (before.next_uid, before.next_uid);
        for i in (0..now.agents.len()).filter(|&i| now.agents.uid[i] >= people) {
            assert!(now.agents.mother[i] >= 0 && now.agents.father[i] >= 0);
            assert_eq!(now.agents.age[i], 0, "nobody arrives grown up");
            born[0] += 1;
        }
        for a in (0..now.animals.len()).filter(|&a| now.animals.uid[a] >= animals) {
            assert!(now.animals.mother[a] >= 0 && now.animals.age[a] <= 1);
            born[1] += 1;
        }
        for f in (0..now.plants.len()).filter(|&f| now.plants.biomass[f] > 0.0) {
            let here_before = f < before.plants.len()
                && before.plants.biomass[f] > 0.0
                && before.plants.tile[f] == now.plants.tile[f]
                && before.plants.from[f] == now.plants.from[f];
            if !here_before {
                let from = now.plants.from[f];
                // The parent may have come up in this very tick.
                let grew = |w: &World| w.tiles.plant_at[from as usize] >= 0;
                assert!(from == SOWN || from >= 0 && (grew(before) || grew(now)));
                born[2] += 1;
            }
        }
    });
    assert!(born.iter().all(|&n| n > 0), "people, animals and plants all had young: {born:?}");
}

#[test]
fn numbers_change_only_by_birth_and_death() {
    live(48, 30, 2000, |before, now| {
        let count = |f: &dyn Fn(usize) -> bool| (0..now.agents.len()).filter(|&i| f(i)).count();
        let births = count(&|i| now.agents.born[i] > 0);
        let deaths = count(&|i| now.agents.died[i] != LIVING);
        assert_eq!(now.alive() + deaths, before.alive() + births);
    });
}

#[test]
fn nothing_grows_where_nothing_can() {
    let mut w = world(0, 0);
    for _ in 0..YEAR {
        for f in (0..w.plants.len()).filter(|&f| w.plants.biomass[f] > 0.0) {
            let ground = w.map.kind[w.plants.tile[f] as usize] as usize;
            assert!(GROWTH[ground] > 0.0);
        }
        w.step(&[]);
    }
    assert!(w.plants.from.iter().any(|&from| from != FIRST), "seedlings came up");
}

#[test]
fn an_empty_island_stays_empty() {
    let mut w = world(20, 0);
    w.agents.energy.fill(0.0);
    let kinds: Vec<u8> = (0..3).collect();
    w.animals.food.fill(0.0);
    for _ in 0..3000 {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert_eq!(w.alive(), 0);
    let animals = |kind: u8| {
        (0..w.animals.len())
            .filter(|&a| w.animals.kind[a] == kind && w.animals.food[a] > 0.0)
            .count()
    };
    assert!(kinds.into_iter().all(|k| animals(k) == 0));
}

#[test]
fn bands_land_apart_near_water_and_food() {
    for seed in 0..20 {
        let w = World::new(Settings { w: 64, h: 64, founders: 45, parts: EVERYTHING }, seed);
        let a = &w.agents;
        assert!((30..=70).contains(&a.len()));
        let far = |i: usize, (x, y): (f64, f64)| (x - a.x[i]).hypot(y - a.y[i]);
        for i in 0..a.len() {
            let near = |t: usize| far(i, w.map.grid.centre(t)) < 10.0;
            assert!((0..64 * 64).any(|t| w.tiles.wet[t] && near(t)), "island {seed} is dry");
            let band = (0..a.len()).filter(|&j| far(i, (a.x[j], a.y[j])) < 10.0).count();
            assert!((6..=50).contains(&band));
            let food = (0..w.plants.len()).filter(|&f| near(w.plants.tile[f] as usize));
            assert!(food.map(|f| w.plants.biomass[f]).sum::<f64>() > 0.4 * band as f64);
        }
        assert!((0..a.len()).any(|j| far(0, (a.x[j], a.y[j])) > 15.0), "island {seed}: one band");
        assert!(a.age.iter().any(|&age| age < ADULT) && a.age.iter().any(|&age| age > ADULT));
        let children = (0..a.len()).filter(|&i| a.father[i] >= 0);
        assert!(children.clone().count() > 5);
        assert!(children.into_iter().all(|i| a.age[a.mother_row[i] as usize] > a.age[i] + ADULT));
    }
}

/// On how many of 20 islands without people both kinds are there after six years.
fn lasting(decays: bool) -> usize {
    let there = |w: &World, kind: u8| {
        let all = 0..w.animals.len();
        all.filter(|&b| w.animals.food[b] > 0.0 && w.animals.kind[b] == kind).count()
    };
    let one = |seed: u64| {
        let mut w = World::new(Settings { w: 64, h: 64, founders: 0, parts: EVERYTHING }, seed);
        w.decays = decays;
        w.switch_circle(false);
        for _ in 0..6 * YEAR {
            w.step(&[]);
        }
        (there(&w, HUNTER) > 0 && there(&w, GRAZER) > 0) as usize
    };
    std::thread::scope(|s| {
        let halves = [0..10, 10..20].map(|seeds| s.spawn(move || seeds.map(one).sum::<usize>()));
        halves.into_iter().map(|half| half.join().unwrap()).sum()
    })
}

#[test]
fn hunters_and_grazers_last_beside_each_other() {
    let lasting = lasting(false);
    assert!(lasting >= 14, "six years on, hunters and grazers live on {lasting} of 20 islands");
}

/// Illness costs some of that, 57 of 80 islands against 62, but it is no plague that ends a kind.
#[test]
fn they_last_with_an_illness_among_them() {
    let lasting = lasting(true);
    assert!(lasting >= 12, "six years on, hunters and grazers live on {lasting} of 20 islands");
}

/// Whatever a child brought its parents by being conceived and born, its death takes back, however
/// short or hungry its life was. So nobody gains by having many who die, or loses by one that lived.
#[test]
fn a_child_is_worth_the_life_it_has_and_nothing_more() {
    use isosim_engine::evolution::population::{Customs, Population};
    let parts = EVERY_PART;
    let set = Settings { w: 48, h: 48, founders: 60, parts };
    let mut done = vec![];
    for seed in 1..135 {
        let mut p = Population::new(set, seed, vec![], Customs { mind: 7, ..Customs::default() });
        // So that enough children are born, and die: births at half full, and hunger and thirst twice as fast as usual.
        (p.world.birth_full, p.world.burns, p.world.dries) = (0.55, 1.0, 1.0);
        // For each child: what it was paid in all, by the tick for being alive and well, and how much
        // its relatives counted last. It is paid for those by themselves.
        let mut sums: std::collections::BTreeMap<i32, [f64; 3]> = Default::default();
        for _ in 0..900 {
            p.tick();
            let (w, a, family) = (&p.world, &p.world.agents, p.family());
            for i in 0..a.len() {
                let kin = 2.0 * family[i][0] as f64;
                // A child that has none itself is paid for itself alone.
                if a.born[i] > 0 {
                    sums.insert(a.uid[i], [1.0 + w.comfort(i), 0.0, kin]);
                } else if let Some(sum) = sums.get_mut(&a.uid[i]) {
                    sum[0] += p.rewards[i] as f64;
                    if a.died[i] != LIVING {
                        done.push(sums.remove(&a.uid[i]).unwrap());
                    } else {
                        sum[1] += 0.002 * (1.0 + w.comfort(i));
                        sum[0] -= kin - sum[2];
                        sum[2] = kin;
                    }
                }
            }
        }
    }
    assert!(done.len() > 10, "only {} children died", done.len());
    for [left, lived, _] in done {
        assert!(left.abs() < 1e-3, "{left} is left over");
        assert!(lived >= 0.0, "a life was worth {lived}");
    }
}

/// Training may begin where people have lived for a while: some have a home, some food in it, and
/// some neither. Some have a fence around plants, and some wood on their shoulders.
#[test]
fn a_place_that_is_lived_in_has_homes_with_and_without_food() {
    let set = Settings { w: 48, h: 48, founders: 60, parts: EVERY_PART };
    let (mut full, mut empty, mut homeless, mut fenced, mut laden) = (0, 0, 0, 0, 0);
    for seed in 0..6 {
        let mut w = World::new(set, seed);
        w.begin_lived_in(YEAR / 4, YEAR * 11 / 20);
        for h in 0..w.homes.len() {
            let t = w.homes.tile[h] as usize;
            // Nobody lives in a core building, nor in the hut that was the store before there was a granary.
            let core = w.homes.what[h] > 0 || w.homes.owner[h] < 0 && (0..w.homes.len()).any(|g| w.is_sound(g, 0));
            assert!(w.homes.strength[h] > 0.0 && (core || w.store_of(h).is_some() || w.agents.home.contains(&(t as i32))));
            if w.tiles.pile[t] > 0.0 {
                full += 1;
            } else {
                empty += 1;
            }
        }
        fenced += w.works.gate.iter().filter(|&&gate| gate).count();
        laden += w.agents.load.iter().filter(|&&load| load > 0.0).count();
        homeless += w.agents.home.iter().filter(|&&t| t < 0).count();
        for _ in 0..50 {
            w.step(&vec![REST; w.agents.len()]);
        }
    }
    assert!(
        full > 5 && empty > 2 && homeless > 5,
        "{full} full, {empty} empty, {homeless} without"
    );
    assert!(fenced > 5 && laden > 5, "{fenced} fences and {laden} loads");
}

/// How many ticks somebody with bare hands builds on tile t until its home is so strong, with a load
/// on the shoulder whenever one is needed.
fn building(w: &mut World, t: usize, strength: f64) -> usize {
    let mut ticks = 0;
    while w.roof(t) < strength {
        w.agents.tool[0] = 0.0;
        lay_up(w, t);
        ticks += 1;
    }
    ticks
}

#[test]
fn a_windbreak_is_quick_a_hut_takes_wood_and_a_house_takes_load_after_load() {
    let mut w = world(2, AGEING | WEATHER);
    let t = meet(&mut w, 2);
    by_a_cold_night(&mut w);
    let here = |w: &World| w.feels(0, t, 0.0);
    let open = here(&w);
    let quick = building(&mut w, t, WINDBREAK);
    assert!((10..40).contains(&quick), "{quick} ticks");
    let h = w.home_on(t).unwrap();
    assert!(!w.shut(h) && here(&w) > open + 3.0, "warmer, and open to all");
    let hut = building(&mut w, t, SOUND_HUT);
    assert!((60..200).contains(&hut) && w.shut(h), "{hut} ticks");
    let (door, warm) = (w.homes.door[h], here(&w));
    w.agents.load[0] = 0.0;
    let house = building(&mut w, t, HOUSE - 1e-9);
    assert!(house >= 90, "{house} ticks of setting stones");
    assert!(w.homes.door[h] > 4.0 * door && here(&w) > warm + 5.0);
    assert!(w.fireproof(t) > 0.7 && w.homes.rock[h] > 11.0);
}

#[test]
fn the_weather_does_not_undo_a_home_as_fast_as_one_builds() {
    let mut w = world(2, AGEING | WEATHER);
    let t = meet(&mut w, 2);
    let mut ticks = 0;
    while w.roof(t) < SOUND_HUT - SLIGHT {
        w.agents.tool[0] = 0.0;
        assert!(build!(w, 0, t) > 0.0);
        w.age_homes();
        ticks += 1;
        assert!(ticks < 100, "it never becomes a hut");
    }
}

#[test]
fn a_shelter_stands_beside_a_plant_or_a_neighbour_and_one_can_move_on() {
    let mut w = world(3, AGEING | WEATHER);
    let t = meet(&mut w, 3);
    let u = [t + 1, t - 1, t + 48, t - 48].into_iter().find(|&u| w.map.kind[u] > FRESH).unwrap();
    if w.tiles.plant_at[u] < 0 {
        w.sprout(u, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 0.5, SOWN);
    }
    building(&mut w, t, WINDBREAK);
    assert!(w.tiles.plant_at[u] >= 0, "what grows beside it goes on growing");
    building(&mut w, u, WINDBREAK);
    assert!(w.tiles.plant_at[u] < 0, "a home has its square to itself");
    assert_eq!(w.agents.home[0], u as i32);
    let old = w.home_on(t).unwrap();
    assert!(w.homes.owner[old] < 0 && w.may_enter(1, t), "what one leaves stands open");
}

#[test]
fn islands_differ_in_climate_and_drift_around_their_own() {
    let climates: Vec<[f64; 2]> = (0..200).map(climate_of).collect();
    for v in 0..2 {
        let mean = climates.iter().map(|c| c[v]).sum::<f64>() / 200.0;
        let widest = climates.iter().map(|c| c[v].abs()).fold(0.0, f64::max);
        assert!(mean.abs() < CLIMATES[v] / 5.0, "one way more often than the other: {mean}");
        assert!(widest > 0.9 * CLIMATES[v] && widest <= CLIMATES[v]);
    }
    let mut coldest: Vec<u64> = (0..200).collect();
    coldest.sort_by(|&a, &b| climate_of(a)[0].total_cmp(&climate_of(b)[0]));
    let (mut sum, mut own) = (0.0, 0.0);
    let ticks = 10 * YEAR;
    for &cold in &coldest[..4] {
        let mut w = World::new(Settings { w: 48, h: 48, founders: 0, parts: EVERYTHING }, cold);
        for _ in 0..ticks {
            w.step(&[]);
            sum += w.climate[0] / ticks as f64;
        }
        own += climate_of(cold)[0];
    }
    assert!(sum < own / 2.0, "cold islands stay colder than others: {sum} of {own}");
}
