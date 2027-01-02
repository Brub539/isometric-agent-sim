//! Attacks that are written out: who comes, what each does from moment to moment, and how it ends. See src/attack.

use isosim_engine::attack::{Move, Step};
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::animals::{CHASING, TURNED};
use isosim_engine::world::Kind;

/// Some grown people of one village side by side on open ground, fed, with nothing to do, and one animal some tiles off.
fn meets(people: usize, kind: u8, far: f64) -> (World, Vec<usize>, usize) {
    let mut w = World::new(Settings { w: 128, h: 128, founders: 12, parts: EVERY_PART }, 5);
    w.spares = false;
    let all: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).take(people).collect();
    assert_eq!(all.len(), people);
    for i in (0..w.agents.len()).filter(|i| !all.contains(i)) {
        w.agents.energy[i] = 0.0;
    }
    (0..w.animals.len()).for_each(|a| w.animals.food[a] = 0.0);
    w.let_loose(kind, 1);
    let a = (0..w.animals.len()).find(|&a| w.animals.food[a] > 0.0).unwrap();
    // The most open and level ground there is, all of it grass.
    let even = |t: usize| {
        let (x, y) = w.map.grid.place(t);
        let like = |n: usize| w.map.kind[n] > FRESH && !w.swims(n) && w.map.lies(n) == w.map.lies(t);
        (-4..=4).flat_map(|dy| (-4..=4).map(move |dx| (dx, dy))).filter(|&(dx, dy)| w.map.grid.tile(x + dx, y + dy).is_some_and(like)).count()
    };
    let t = (0..w.map.kind.len()).filter(|&t| w.map.kind[t] > FRESH).max_by_key(|&t| even(t)).unwrap();
    assert!(even(t) > 70, "{} of 81 level", even(t));
    (0..w.tiles.trees.len()).for_each(|t| w.tiles.trees[t] = 0.0);
    let (x, y) = w.map.grid.centre(t);
    for (k, &i) in all.iter().enumerate() {
        (w.agents.x[i], w.agents.y[i]) = (x, y + 0.6 * k as f64);
        (w.agents.energy[i], w.agents.broth[i], w.agents.water[i]) = (0.8 * w.agents.cap[i], 0.0, 90.0);
        (w.agents.asleep[i], w.agents.tired[i], w.agents.hurt[i]) = (0, 0.0, 0.0);
        (w.agents.female[i], w.agents.mate[i], w.agents.house[i]) = (false, -1, 1);
        (w.agents.tool[i], w.agents.bold[i], w.agents.patient[i]) = (0.0, 0.6, 0.6);
        w.begin_goal(i, IDLE, t, None);
    }
    (w.animals.x[a], w.animals.y[a], w.animals.calm[a]) = (x + far, y, 0.5);
    w.look_again();
    (w, all, a)
}

/// Everybody does what comes next for what they are at.
fn tick(w: &mut World) {
    let acts: Vec<u8> = (0..w.agents.len())
        .map(|i| {
            if w.agents.energy[i] <= 0.0 {
                return REST;
            }
            match w.pursue(i) {
                Do::Act(act) => act,
                _ => REST,
            }
        })
        .collect();
    w.step(&acts);
}

fn hunts(w: &mut World, i: usize, a: usize) {
    let t = w.animal_tile(a);
    w.begin_goal(i, CHASE, t, Some(a));
}

#[test]
fn one_blow_needs_no_company() {
    let (mut w, all, a) = meets(3, GRAZER, 1.0);
    w.agents.spear[all[0]] = 1.0;
    w.animals.hurt[a] = 0.9;
    hunts(&mut w, all[0], a);
    tick(&mut w);
    assert!(w.animals.food[a] <= 0.0, "it falls at once");
    assert!(all[1..].iter().all(|&j| w.agents.goal[j] == IDLE), "and nobody was called");
}

/// With bare hands it takes several. They come, go to different sides of it, strike together, and each gets its share and
/// thinks better of the others.
#[test]
fn others_come_and_they_share() {
    let (mut w, all, a) = meets(4, GRAZER, 3.0);
    hunts(&mut w, all[0], a);
    tick(&mut w);
    let on = w.attacks[0].clone().expect("an attack");
    assert!(on.fighters.len() >= 3 && on.step == Step::Gathers, "{on:?}");
    let before = w.likes(all[0], all[1]);
    let (mut strikes, mut apart) = (0, 0.0f64);
    for _ in 0..200 {
        // It stays where it is, so that only what they do counts.
        w.animals.food[a] = w.animals.food[a].min(50.0);
        let struck = w.moves_made[Move::Strikes as usize];
        tick(&mut w);
        strikes = strikes.max(w.moves_made[Move::Strikes as usize] - struck);
        if let Some(Some(on)) = w.attacks.first() {
            let side: Vec<f64> = on.fighters.iter().map(|f| (f.post.1 - on.seen.1).atan2(f.post.0 - on.seen.0)).collect();
            apart = apart.max(side.iter().flat_map(|p| side.iter().map(move |q| (p - q).sin().abs().max(-(p - q).cos()))).fold(0.0, f64::max));
        } else {
            break;
        }
    }
    assert!(w.animals.food[a] <= 0.0, "it falls");
    assert!(strikes >= 2 && apart > 0.7, "{strikes} struck at once, {apart:.2} apart");
    assert!(w.likes(all[0], all[1]) > before);
    let shares: Vec<f64> = on.fighters.iter().map(|f| w.agents.goal_had[f.row]).collect();
    assert!(shares[0] > 0.0 && shares.iter().all(|s| (s - shares[0]).abs() < 1e-9), "{shares:?}");
}

#[test]
fn nobody_goes_for_what_is_too_strong_alone() {
    let (mut w, all, a) = meets(1, BOAR, 3.0);
    hunts(&mut w, all[0], a);
    assert_eq!(w.pursue(all[0]), Do::Stuck, "with bare hands");
    assert_eq!(w.agents.attack[all[0]], isosim_engine::attack::LOST);
    (w.agents.spear[all[0]], w.agents.mass[all[0]]) = (1.0, 1.3);
    w.animals.hurt[a] = 0.9;
    hunts(&mut w, all[0], a);
    assert_ne!(w.pursue(all[0]), Do::Stuck, "a hurt one, with a spear");
}

/// Whoever ran from somebody's side is not called again by them, and it is held against them.
#[test]
fn who_runs_is_remembered() {
    let (mut w, all, a) = meets(3, BOAR, 2.0);
    hunts(&mut w, all[0], a);
    tick(&mut w);
    let n = w.attacks[0].as_ref().unwrap().fighters.len();
    assert!(n >= 2);
    w.attacks[0].as_mut().unwrap().step = Step::Fights;
    let j = w.attacks[0].as_ref().unwrap().fighters[1].row;
    (w.animals.mode[a], w.animals.prey[a], w.animals.clock[a]) = (TURNED, all[0] as i32, 20);
    let (x, y) = (w.agents.x[all[0]] + 1.0, w.agents.y[all[0]]);
    (w.animals.x[a], w.animals.y[a]) = (x, y);
    w.look_again();
    let t = w.tile(j);
    w.begin_goal(j, IDLE, t, None);
    tick(&mut w);
    assert_eq!(w.ran_away, 1);
    assert!(w.likes(all[0], j) < 0.0, "{}", w.likes(all[0], j));
}

/// What charges can't turn on the spot: whoever steps across its way is missed more often than whoever stands still.
#[test]
fn a_step_aside_helps() {
    let struck = |steps: bool| {
        let (mut w, all, a) = meets(1, GRAZER, 4.0);
        w.agents.facing[all[0]] = 1;
        (w.animals.mode[a], w.animals.prey[a], w.animals.clock[a]) = (TURNED, all[0] as i32, 24);
        let mut hit = 0;
        for _ in 0..24 {
            let far = w.gap2(all[0], a).sqrt();
            let south = (1..9).find(|&d| DX[d] == 0.0 && DY[d] > 0.0).unwrap() as u8;
            let act = if steps && far < DODGES_AT { south } else { REST };
            let acts: Vec<u8> = (0..w.agents.len()).map(|i| if i == all[0] { act } else { REST }).collect();
            w.step(&acts);
            hit += w.events.iter().filter(|e| e.kind == Kind::Charged).count();
        }
        hit
    };
    let (stood, stepped) = (struck(false), struck(true));
    assert!(stood >= 1 && stepped < stood, "struck {stood} times standing, {stepped} stepping aside");
}

/// The others come to the help of whoever is charged.
#[test]
fn they_help_each_other() {
    let (mut w, all, a) = meets(2, BOAR, 2.0);
    (w.agents.spear[all[0]], w.agents.spear[all[1]]) = (1.0, 1.0);
    w.regard.set(all[1], all[0], 0.8, 0.0);
    hunts(&mut w, all[0], a);
    tick(&mut w);
    assert_eq!(w.attacks[0].as_ref().unwrap().fighters.len(), 2);
    (w.animals.mode[a], w.animals.prey[a], w.animals.clock[a]) = (TURNED, all[0] as i32, 24);
    w.pursue(all[1]);
    let on = w.attacks[0].as_ref().unwrap();
    assert_eq!(on.fighters.iter().find(|f| f.row == all[1]).unwrap().last, Move::Helps);
}

/// The same for people: guards can use it as it is.
#[test]
fn it_works_against_people_too() {
    let (mut w, all, _) = meets(3, GRAZER, 20.0);
    let thief = all[2];
    (w.agents.house[thief], w.agents.village[thief]) = (9, -1);
    (w.agents.x[thief], w.agents.y[thief]) = (w.agents.x[all[0]] + 2.5, w.agents.y[all[0]]);
    w.look_again();
    let (t, foe) = (w.tile(thief), w.foe_person(thief));
    w.begin_goal(all[0], ATTACK, t, Some(thief));
    w.begin_attack(all[0], foe).expect("they go for them");
    let hurt = w.agents.hurt[thief];
    for _ in 0..30 {
        tick(&mut w);
    }
    assert!(w.agents.hurt[thief] > hurt || w.agents.energy[thief] <= 0.0);
}

/// Whoever is charged cries out, and those around know of it.
#[test]
fn a_cry_is_heard() {
    let (mut w, all, a) = meets(2, BOAR, 3.0);
    (w.animals.mode[a], w.animals.prey[a], w.animals.clock[a]) = (TURNED, all[0] as i32, 24);
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!(w.agents.cried_at[all[1]], w.tick - 1);
}

/// Nobody goes on with what they are at while a wolf is upon them. Once it leaves them be it is over: this is no hunt.
#[test]
fn whoever_is_set_upon_strikes_back() {
    let (mut w, all, a) = meets(1, HUNTER, 0.9);
    let i = all[0];
    (w.animals.mode[a], w.animals.prey[a]) = (CHASING, i as i32);
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.attack_of(i).is_some(), "leaves what it was at");
    w.pursue(i);
    (w.animals.x[a], w.animals.mode[a], w.animals.prey[a]) = (w.agents.x[i] + 9.0, 0, -1);
    w.look_again();
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.attack_of(i).is_none(), "and doesn't go after it");

    w.scripted = false;
    w.begin_goal(i, IDLE, w.tile(i), None);
    (w.animals.x[a], w.animals.mode[a], w.animals.prey[a]) = (w.agents.x[i] + 0.9, CHASING, i as i32);
    w.look_again();
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!(w.agents.goal[i], IDLE, "off, nothing of that");
}
