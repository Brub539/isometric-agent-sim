//! What people set out to do is carried out by the body, breaks when something comes up, and stays in the world.

use isosim_engine::constants::*;
use isosim_engine::goals::{Do, JobEnd};
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::posts::Post;
use isosim_engine::world::Kind;

const ALL: u32 = EVERY_PART;

/// A spring morning on an island where people have homes, and some grown people who live in one.
fn morning(seed: u64) -> (World, Vec<usize>) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: ALL }, seed);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 60;
    w.look_around();
    let some = (0..w.agents.len())
        .filter(|&i| w.agents.age[i] >= ADULT && w.agents.home[i] >= 0)
        .collect();
    (w, some)
}

fn well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    a.energy[i] = a.energy[i].max(0.6 * a.cap[i]);
    a.water[i] = a.water[i].max(50.0);
}

/// i does nothing else until it is done, or not. The ticks it took.
fn told(w: &mut World, i: usize, goal: u8, most: i32) -> Option<i32> {
    let (at, who) = w.place_for(i, goal)?;
    w.order(i, goal, at, who);
    for t in 0..most {
        well(w, i);
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => return Some(t),
            Do::Stuck => return None,
        }
        w.step(&acts);
    }
    None
}

/// Of some people on a few islands, the share that gets it done.
fn share(goal: u8, before: fn(&mut World, usize), there: fn(&World, usize) -> bool) -> f64 {
    let (mut done, mut all) = (0, 0);
    for seed in 40..46 {
        let (w, some) = morning(seed);
        for &i in some.iter().step_by(3) {
            let mut w = w.clone();
            before(&mut w, i);
            all += 1;
            if told(&mut w, i, goal, 600).is_some() {
                assert!(
                    there(&w, i),
                    "{} is said to be done and is not there",
                    GOAL_KINDS[goal as usize].0
                );
                done += 1;
            }
        }
    }
    done as f64 / all as f64
}

#[test]
fn whoever_is_told_to_make_a_barrel_or_an_iron_edge_mostly_gets_there_from_nothing() {
    let bare = |w: &mut World, i: usize| {
        let a = &mut w.agents;
        (a.load[i], a.held[i], a.held_look[i], a.iron[i], a.tool[i]) = (0.0, 0.0, -1, 0.0, 0.0);
        let h = w.home_on(w.agents.home[i] as usize).unwrap();
        w.homes.strength[h] = SOUND_HUT;
        (w.homes.barrels[h], w.homes.wood[h]) = (0.0, 0.0);
    };
    let barrels =
        |w: &World, i: usize| w.homes.barrels[w.home_on(w.agents.home[i] as usize).unwrap()] > 0.9;
    let barrel = share(COOPER, bare, barrels);
    assert!(barrel > 0.6, "barrels {barrel}");
    let iron = share(SMITH, bare, |w, i| w.agents.iron[i] > 0.0);
    assert!(iron > 0.4, "iron {iron}");
}

#[test]
fn a_load_that_is_put_down_lies_there_and_somebody_else_takes_it_up() {
    let (mut w, some) = morning(41);
    let (i, j) = (some[0], some[1]);
    let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && !w.map.wood_at(t)).unwrap();
    for k in [i, j] {
        (w.agents.x[k], w.agents.y[k]) = w.map.grid.centre(t);
        (w.agents.load[k], w.agents.held[k], w.agents.pail[k]) = (0.0, 0.0, 0.0);
    }
    (w.agents.load[i], w.agents.rock[i]) = (1.0, false);
    (w.agents.earth[i], w.agents.ore[i], w.agents.coal[i], w.agents.lode[i]) = (false, false, false, 0);
    let mut acts = vec![REST; w.agents.len()];
    acts[i] = PUT_DOWN;
    w.step(&acts);
    assert_eq!(w.agents.load[i], 0.0);
    assert!(w.tiles.heap_wood[t] > 0.95);
    (acts[i], acts[j]) = (REST, HEW);
    w.step(&acts);
    assert!(w.agents.load[j] > 0.95 && w.tiles.heap_wood[t] < 0.05);
}

#[test]
fn hunger_makes_one_look_up_and_who_was_told_goes_on() {
    let (mut w, some) = morning(42);
    let i = some[0];
    well(&mut w, i);
    let t = w.tile(i);
    w.begin_goal(i, TOOL, t, None);
    w.settle_mind(i, DONE);
    assert_eq!(w.stirred(i), None, "nothing has changed");
    w.agents.energy[i] = 0.3 * w.agents.cap[i];
    w.agents.broth[i] = 0.0;
    assert_eq!(w.stirred(i), Some(IN_NEED));
    w.order(i, TOOL, t, None);
    assert_eq!(w.stirred(i), None, "it was told to");
    w.agents.energy[i] = 0.05 * w.agents.cap[i];
    assert_eq!(w.stirred(i), Some(IN_NEED), "but not to die for it");
}

#[test]
fn whoever_posts_a_job_hears_how_it_ends() {
    let (mut w, some) = morning(43);
    let i = some[0];
    let t = w.tile(i);
    w.begin_job(i, 7, TOOL, t, None);
    w.job_ends(i, true);
    assert_eq!(w.job_ends, [JobEnd { job: 7, who: i, uid: w.agents.uid[i], done: true }]);
    w.job_ends.clear();
    w.begin_job(i, 8, TOOL, t, None);
    w.begin_goal(i, WATER, t, None);
    assert!(w.job_ends.len() == 1 && !w.job_ends[0].done, "left for something else");
}

#[test]
fn practice_makes_quick_and_is_forgotten() {
    let (mut w, some) = morning(40);
    let i = some[0];
    w.agents.practice[i] = [0.0; TRADES];
    let slow = w.pace_at(i, WOODWORK);
    w.agents.practice[i][WOODWORK] = 1.0;
    let quick = w.pace_at(i, WOODWORK);
    assert!(quick > 1.5 * slow, "{quick} and {slow}");
    let rest = vec![REST; w.agents.len()];
    for _ in 0..400 {
        well(&mut w, i);
        w.step(&rest);
    }
    assert!(w.agents.practice[i][WOODWORK] < 0.98);
}

/// Everybody else is out of the way, and i stands on open ground of nobody.
fn alone(seed: u64) -> (World, usize, usize) {
    let (mut w, some) = morning(seed);
    let i = some[0];
    let t = (0..w.map.kind.len()).find(|&t| w.may_post(i, t) && w.map.trees_at(t)).unwrap();
    let (x, y) = w.map.grid.centre(t);
    for j in (0..w.agents.len()).filter(|&j| j != i) {
        w.agents.energy[j] = 0.0;
    }
    (w.agents.x[i], w.agents.y[i], w.agents.home[i]) = (x, y, -1);
    w.look_around();
    (w, i, t)
}

#[test]
fn people_can_mark_land_as_theirs() {
    let theirs = |w: &World, i: usize| {
        let at = w.agents.goal_at[i] as usize;
        w.post_at(at).is_some_and(|p| p.family == w.household_of(i) && p.sound >= 0.95)
    };
    assert!(share(MARK_LAND, |_, _| {}, theirs) > 0.9);
}

#[test]
fn a_post_keeps_land_while_nobody_is_there_until_it_falls() {
    let (mut w, i, t) = alone(41);
    let family = w.household_of(i);
    let far = (0..w.posts.len()).find(|&b| b != w.block_of(t) && w.posts[b].family < 0).unwrap();
    w.agents.energy[i] = 0.0;
    for b in [w.block_of(t), far] {
        w.holds.use_land(b, family, 0.6);
    }
    let b = w.block_of(t);
    w.posts[b] = Post { tile: t as i32, family, sound: 1.0 };
    let has = |w: &World, b: usize| {
        w.holds.0[b].iter().find(|h| h.family == family).map_or(0.0, |h| h.how)
    };
    (0..3 * DAY).for_each(|_| w.step(&vec![REST; w.agents.len()]));
    assert!(has(&w, b) > 0.45 && has(&w, far) < 0.25, "{} and {}", has(&w, b), has(&w, far));
    (0..12 * DAY).for_each(|_| w.step(&vec![REST; w.agents.len()]));
    assert!(w.posts[b].family < 0 && has(&w, b) < 0.3);
}

#[test]
fn whoever_wants_its_own_post_there_takes_the_other_down_first() {
    let (mut w, i, t) = alone(42);
    let b = w.block_of(t);
    w.posts[b] = Post { tile: t as i32, family: 9999, sound: 1.0 };
    let (mut torn, mut set) = (None, None);
    w.order(i, MARK_LAND, t, None);
    for tick in 0..400 {
        well(&mut w, i);
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => break,
            Do::Stuck => panic!("stuck"),
        }
        w.step(&acts);
        // What is left of it may also rot away in the very tick before the last pull.
        torn = torn.or((w.posts[b].family != 9999).then_some(tick));
        set = set.or(w.events.iter().any(|e| e.kind == Kind::Posted).then_some(tick));
    }
    assert!(torn.unwrap() + 5 <= set.unwrap());
    assert_eq!(w.posts[b].family, w.household_of(i));
}

#[test]
fn whoever_knows_the_ground_works_and_picks_faster_there() {
    let (mut w, i, t) = alone(43);
    let strange = (w.pace_at(i, WOODWORK), w.on_own_ground(i, KNOWS_GROUND));
    w.holds.use_land(w.block_of(t), w.household_of(i), 1.0);
    let own = (w.pace_at(i, WOODWORK), w.on_own_ground(i, KNOWS_GROUND));
    assert_eq!(strange.1, 1.0);
    assert!(own.0 > 1.3 * strange.0 && own.1 > 1.3, "{strange:?} and {own:?}");
}

#[test]
fn the_families_one_lives_with_count_as_ones_own() {
    let (mut w, some) = morning(44);
    let lives_with = |w: &World, i: usize| {
        let near = |&&j: &&usize| j != i && w.apart2(i, j) < 9.0 && w.knows(i, j) >= KNOWN;
        some.iter().find(near).copied().filter(|&j| w.household_of(j) != w.household_of(i))
    };
    // Nobody who dies of age meanwhile.
    let young = |i: usize| w.agents.age[i] < 3 * ADULT / 2;
    let (i, j) = some.iter().filter(|&&i| young(i)).find_map(|&i| lives_with(&w, i).map(|j| (i, j))).unwrap();
    for _ in 0..2 * ALLIES_EVERY {
        // Nobody is to starve of standing still.
        w.agents.energy.iter_mut().filter(|e| **e > 0.0).for_each(|e| *e = 200.0);
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.is_ours(i, w.household_of(j)) && w.is_ours(i, w.household_of(i)));
    assert!(!w.is_ours(i, 9999) && !w.is_ours(i, -1));
}

/// j stands beside i and holds so much of the land there, i so much. Returns i, j and the tile of i, on which
/// something grows.
fn beside_an_owner(theirs: f32, own: f32) -> (World, usize, usize, usize) {
    let (mut w, some) = morning(43);
    let (i, j) = (some[0], some[1]);
    let t = (0..w.plants.len())
        .filter(|&f| w.plants.biomass[f] > 0.5)
        .map(|f| w.plants.tile[f] as usize)
        .find(|&t| w.map.kind[t] > FRESH && w.home_on(t).is_none())
        .unwrap();
    let (x, y) = w.map.grid.centre(t);
    for k in 0..w.agents.len() {
        w.agents.allies[k] = [-1; ALLIES];
        if k != i && k != j {
            w.agents.energy[k] = 0.0;
        }
    }
    for k in [i, j] {
        (w.agents.x[k], w.agents.y[k], w.agents.asleep[k]) = (x, y, 0);
        well(&mut w, k);
    }
    w.next_house += 1;
    w.agents.house[j] = w.next_house - 1;
    let b = w.block_of(t);
    w.holds.use_land(b, w.agents.house[j], theirs);
    w.holds.use_land(b, w.agents.house[i], own / (1.0 - theirs));
    w.known.set(i, j, 0.8);
    w.regard.set(j, i, LANDED_FRIENDS, 0.0);
    w.look_around();
    (w, i, j, t)
}

#[test]
fn what_grows_belongs_to_those_who_plainly_hold_the_land() {
    let thief = |theirs: f32, own: f32, allied: bool| {
        let (mut w, i, j, t) = beside_an_owner(theirs, own);
        if allied {
            w.agents.allies[i][0] = w.agents.house[j];
            w.agents.allies[j][0] = w.agents.house[i];
        }
        w.take(i, t);
        assert!(w.agents.held[i] > 0.0, "nothing holds back a hand");
        let seen = w.agents.robbed_by[j] == w.agents.uid[i];
        assert_eq!(seen, w.likes(j, i) < LANDED_FRIENDS - 0.01);
        assert_eq!(seen, w.agents.held_whose[i] != 0);
        assert_eq!(seen, w.events.iter().any(|e| e.kind == Kind::Poached));
        seen
    };
    assert!(thief(0.9, 0.0, false), "plainly theirs");
    assert!(!thief(0.9, 0.0, true), "of the same village");
    assert!(!thief(0.45, 0.4, false), "in dispute");
    assert!(!thief(0.3, 0.0, false), "hardly held");
}

#[test]
fn whoever_finds_nothing_left_to_gather_looks_further_and_does_not_turn_back() {
    let (mut found, mut all) = (0, 0);
    for seed in 40..44 {
        let (w, some) = morning(seed);
        let food = |t: usize| (w.things[t].leaves + w.things[t].heap) as f64;
        let near = |t: usize, r: i32| {
            let (x, y) = w.map.grid.place(t);
            let tiles: Vec<usize> = (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b))).filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).collect();
            tiles
        };
        for i in some.into_iter().step_by(3) {
            // A bare place with plenty two or three tiles off.
            let bare = |t: &usize| {
                let free = w.home_on(*t).is_none() && w.map.kind[*t] > FRESH;
                free && near(*t, 1).iter().all(|&n| food(n) <= 0.0) && near(*t, 3).iter().any(|&n| food(n) > 0.5 && w.home_on(n).is_none())
            };
            let Some(at) = near(w.tile(i), 6).into_iter().find(bare) else { continue };
            let mut w = w.clone();
            all += 1;
            (w.agents.held[i], w.agents.load[i], w.agents.asleep[i]) = (0.0, 0.0, 0);
            w.order(i, GATHER, at, None);
            for _ in 0..200 {
                well(&mut w, i);
                let mut acts = vec![REST; w.agents.len()];
                let Do::Act(act) = w.pursue(i) else { break };
                acts[i] = act;
                w.step(&acts);
                if w.agents.held[i] > 0.0 {
                    found += 1;
                    break;
                }
            }
        }
    }
    assert!(all >= 5 && found * 10 >= all * 8, "{found} of {all}");
}

#[test]
fn whoever_is_beaten_and_strikes_no_more_is_let_go() {
    let (mut w, some) = morning(40);
    let (i, j) = (some[0], some[1]);
    (w.agents.x[j], w.agents.y[j]) = (w.agents.x[i] + 0.3, w.agents.y[i]);
    w.look_around();
    let t = w.tile(j);
    let mut goes_on = |hurt: f64, ago: i32, lets: bool| {
        w.lets_go = lets;
        w.begin_goal(i, ATTACK, t, Some(j));
        (w.agents.hurt[j], w.agents.hits[j], w.agents.hits_at[j]) = (hurt, i as i32, w.tick - ago);
        w.agents.meets[i] = w.agents.uid[j];
        matches!(w.pursue(i), Do::Act(_))
    };
    assert!(goes_on(0.3, 100, true), "a scratch ends no fight");
    assert!(!goes_on(0.7, 100, true));
    assert!(goes_on(0.7, 3, true), "it still strikes back");
    assert!(goes_on(0.7, 100, false));
}
