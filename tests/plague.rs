//! What the world promises about the dead: that they rot and make ill, what a grave does to the ground, and that a
//! body laid into an animal's does no harm.

use super::owners::{a_well, hut, village, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

const EVERYTHING: u32 = EVERY_PART & !NATURE & !HUNTERS & !AGEING;

/// Some grown people on level soft ground with nothing on it, and nobody else and no homes.
fn field(people: usize) -> (World, usize) {
    static SEED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let mut w = World::new(LAND, *SEED.get_or_init(good_seed));
    let t = open_ground(&w).unwrap();
    let mut left = 0;
    for i in 0..w.agents.len() {
        if w.agents.age[i] >= ADULT && left < people {
            (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
            keep_well(&mut w, i);
            left += 1;
        } else {
            w.agents.energy[i] = 0.0;
        }
    }
    assert_eq!(left, people);
    w.look_again();
    (w, t)
}

const LAND: Settings = Settings { w: 64, h: 64, founders: 40, parts: EVERYTHING };

fn good_seed() -> u64 {
    (1..).find(|&seed| open_ground(&World::new(LAND, seed)).is_some()).unwrap()
}

fn open_ground(w: &World) -> Option<usize> {
    (0..w.map.kind.len()).find(|&t| {
        let (x, y) = w.map.grid.place(t);
        let mut around = (-4..=4).flat_map(|dy| (-4..=4).map(move |dx| (x + dx, y + dy)));
        w.map.kind[t] == GRASS
            && around.all(|(x, y)| {
                let Some(n) = w.map.grid.tile(x, y) else { return false };
                w.takes_grave(n) && w.map.level[n] == w.map.level[t]
            })
    })
}

fn keep_well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    (a.energy[i], a.water[i], a.core[i], a.tired[i], a.hurt[i]) = (a.cap[i].max(50.0), WATER_FULL, BODY_TEMPERATURE, 0.0, 0.0);
    a.genes[i][RESISTANCE] = 0.0;
}

fn rows(w: &World) -> Vec<usize> {
    (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0).collect()
}

/// Everybody rests, and is kept fed, for so many ticks.
fn rest(w: &mut World, ticks: i32) {
    for _ in 0..ticks {
        rows(w).into_iter().for_each(|i| keep_well(w, i));
        w.step(&vec![REST; w.agents.len()]);
    }
}

/// i goes for this goal until it is done. False if it gives up.
fn does(w: &mut World, i: usize, goal: u8, t: usize) -> bool {
    w.order(i, goal, t, None);
    for _ in 0..600 {
        rows(w).into_iter().for_each(|i| keep_well(w, i));
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => return true,
            Do::Stuck => return false,
        }
        w.step(&acts);
    }
    false
}

fn animal_dies(w: &mut World, t: usize) {
    let c = w.bodies.push();
    (w.bodies.what[c], w.bodies.tile[c], w.bodies.size[c], w.bodies.uid[c]) = (GRAZER, t as u32, 1.0, 77_777);
}

#[test]
fn the_dead_stay_rot_and_foul_the_air() {
    let (mut w, t) = field(2);
    let dead = rows(&w)[0];
    w.die(dead, OLD);
    let b = w.body_on(t).expect("a body lies there");
    assert_eq!(w.bodies.what[b], A_PERSON);
    rest(&mut w, 8);
    assert_eq!(w.tiles.reek[t], 0.0, "a fresh body gives nothing off");
    w.bodies.rot[b] = 0.5;
    rest(&mut w, 8);
    assert!(w.tiles.reek[t] > 0.9 && w.tiles.reek[t + 2] < w.tiles.reek[t] && w.tiles.reek[t + 5] == 0.0);
    w.bodies.rot[b] = 1.0;
    rest(&mut w, 8);
    assert_eq!(w.tiles.reek[t], 0.0, "bones harm nobody");
    w.bodies.rot[b] = 1.9999;
    rest(&mut w, 8);
    assert!(w.body_on(t).is_none());
}

#[test]
fn whoever_stays_beside_a_rotting_body_falls_ill() {
    let ill = |rot: f64| {
        let (mut w, t) = field(2);
        let [dead, other] = rows(&w)[..] else { panic!() };
        w.die(dead, OLD);
        let b = w.body_on(t).unwrap();
        for _ in 0..500 {
            w.bodies.rot[b] = rot;
            rest(&mut w, 1);
            if w.agents.sick[other] > 0 {
                assert_eq!(w.agents.caught[other], FROM_BODIES);
                return true;
            }
        }
        false
    };
    assert!(ill(0.5));
    assert!(!ill(0.0));
}

#[test]
fn a_plain_grave_fouls_the_ground_around_it_and_nothing_can_be_sown_there() {
    let (mut w, t) = field(2);
    let [dead, other] = rows(&w)[..] else { panic!() };
    w.die(dead, OLD);
    assert!(does(&mut w, other, BURY, t));
    assert!(w.tiles.grave[t] && w.body_on(t).is_none());
    assert_eq!(w.tiles.reek[t], 0.0, "in the ground it smells no more");
    w.agents.energy[other] = 0.0;
    rest(&mut w, 1000);
    assert!(w.tiles.foul[t + 1] > BARREN && w.tiles.foul[t + 2] > BARREN && w.tiles.foul[t + 4] == 0.0);
    assert!(!w.vacant(t + 1), "nothing comes up beside it");
    rest(&mut w, SEEPS_FOR as i32 + 8000);
    assert!(!w.tiles.grave[t] && w.tiles.foul.iter().all(|&f| f < BARREN), "it heals in the end");
}

#[test]
fn a_body_in_a_beast_does_the_ground_no_harm() {
    let (mut w, t) = field(2);
    let [dead, other] = rows(&w)[..] else { panic!() };
    w.die(dead, OLD);
    assert!(!does(&mut w, other, BURY_IN_BEAST, t), "without an animal there is no doing it");
    animal_dies(&mut w, t + 3);
    assert!(does(&mut w, other, BURY_IN_BEAST, t));
    assert_eq!(w.unburied().count(), 0, "the animal went into the ground with it");
    let grave = (0..w.tiles.grave.len()).find(|&n| w.tiles.grave[n]).unwrap();
    assert_eq!(grave, t + 3, "the body was brought to the animal");
    w.agents.energy[other] = 0.0;
    rest(&mut w, 1000);
    assert!(w.tiles.foul.iter().all(|&f| f == 0.0));
    assert!(!w.takes_grave(grave));
}

#[test]
fn staying_on_fouled_ground_makes_ill_and_crossing_it_does_not() {
    let (mut w, t) = field(1);
    let i = rows(&w)[0];
    let foul = |w: &mut World| (-2..=2).for_each(|d: i32| (-2..=2).for_each(|e: i32| w.tiles.foul[(t as i32 + d + e * 64) as usize] = 1.0));
    for _ in 0..25 {
        foul(&mut w);
        rest(&mut w, 1);
    }
    let crossed = w.agents.steeped[i];
    assert!(crossed < 0.2);
    let mut caught = false;
    for _ in 0..900 {
        foul(&mut w);
        rest(&mut w, 1);
        caught |= w.agents.sick[i] > 0 && w.agents.caught[i] == FROM_GROUND;
    }
    assert!(caught);
}

#[test]
fn what_grows_on_fouled_ground_makes_ill_and_fire_helps() {
    use isosim_engine::agent::hands::Food;
    let ill = |foul: f64| {
        let (land, _) = field(1);
        (0..20).filter(|&seed| {
            let mut w = land.clone();
            let i = rows(&w)[0];
            w.rng = isosim_engine::rng::Rng::from_seed(seed);
            (0..6).for_each(|_| w.swallow(i, Food { look: 0, amount: 0.2, toxin: 0.0, bitter: 0.0, dry: 0.0, foul }, false));
            w.agents.sick[i] > 0
        })
        .count()
    };
    assert_eq!(ill(0.0), 0);
    assert!(ill(1.0) > 0);
}

#[test]
fn a_body_is_carried_away_from_homes_and_laid_down() {
    let (mut w, t) = field(2);
    let [dead, other] = rows(&w)[..] else { panic!() };
    let h = w.found_home(t + 1);
    (w.homes.strength[h], w.homes.owner[h]) = (HUT, w.agents.uid[other]);
    w.look_again();
    w.die(dead, OLD);
    assert!(w.near_homes(t));
    assert!(does(&mut w, other, CARRY_OFF, t));
    let b = w.unburied().next().unwrap();
    assert!(w.bodies.by[b] < 0 && !w.near_homes(w.lies_at(b)));
}

#[test]
fn whoever_turns_to_something_else_lays_the_body_down() {
    let (mut w, t) = field(2);
    let [dead, other] = rows(&w)[..] else { panic!() };
    w.die(dead, OLD);
    w.order(other, CARRY_OFF, t, None);
    let mut acts = vec![REST; w.agents.len()];
    acts[other] = LIFT;
    w.step(&acts);
    assert!(w.agents.bears[other] >= 0);
    w.order(other, EXPLORE, t + 2, None);
    assert!(w.agents.bears[other] < 0 && w.body_on(t).is_some());
}

#[test]
fn animals_fall_ill_beside_each_other_and_can_die_of_it() {
    let set = Settings { w: 64, h: 64, founders: 0, parts: EVERY_PART };
    let (mut caught, mut died) = (0, 0);
    for seed in 0..6 {
        let mut w = World::new(set, seed);
        let first = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
        w.sicken(first, FROM_WILD);
        for _ in 0..1500 {
            w.step(&[]);
            died += (0..w.bodies.len()).filter(|&b| w.bodies.what[b] == GRAZER && w.bodies.ill[b]).count().min(1);
        }
        caught += w.beast_ills[FROM_BEASTS as usize];
        assert!((0..w.animals.len()).any(|a| w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0), "the kind lives on");
    }
    assert!(caught > 0 && died > 0, "{caught} caught it from another, {died}");
}

#[test]
fn without_it_the_dead_are_gone_as_before() {
    let (mut w, t) = field(2);
    w.decays = false;
    let rich = w.tiles.rich[t];
    let dead = rows(&w)[0];
    w.die(dead, OLD);
    assert!(w.body_on(t).is_none() && w.tiles.rich[t] > rich);
}

#[test]
fn a_custom_sends_somebody_to_each_body_and_leaving_them_stops_all_of_it() {
    let sent = |custom: u8| {
        let (mut w, _) = field(3);
        w.custom = custom;
        w.die(rows(&w)[0], OLD);
        let rest = vec![REST; w.agents.len()];
        for _ in 0..2 * CUSTOM_EVERY {
            rows(&w).into_iter().for_each(|i| keep_well(&mut w, i));
            w.step(&rest);
        }
        rows(&w).into_iter().filter(|&i| w.agents.ordered[i]).map(|i| w.agents.goal[i]).collect::<Vec<_>>()
    };
    assert_eq!(sent(PLAIN_GRAVES), [BURY]);
    assert_eq!(sent(AS_THEY_CHOOSE), []);
    let (mut w, _) = field(2);
    w.custom = LEFT_LYING;
    assert!(rows(&w).into_iter().all(|i| !w.may_see_to_bodies(i)));
}

/// Two neighbours whose store is full, and a third who has died near it.
#[test]
fn whoever_sees_to_the_dead_unasked_is_paid_for_it_and_nobody_else_is_sent() {
    for first in [true, false] {
        let (mut w, t, v) = village(3);
        w.set_passes(true);
        w.carries_on = true;
        w.villages.keep[v] = 0.0;
        w.lay(t, Food { amount: 20.0, ..FOOD });
        let planner = w.row_of(w.villages.planner[v]).unwrap();
        let dead = (0..3).find(|&i| i != planner).unwrap();
        let hand = (0..3).find(|&i| i != planner && i != dead).unwrap();
        let (x, y) = w.map.grid.place(t);
        let all = (-6..=6).flat_map(|dy| (-6..=6).map(move |dx| (x + dx, y + dy))).filter_map(|(x, y)| w.map.grid.tile(x, y));
        let n = all.into_iter().find(|&n| w.takes_grave(n) && w.way(hand, w.tile(hand), n).is_some()).unwrap();
        (w.agents.x[dead], w.agents.y[dead]) = w.map.grid.centre(n);
        w.die(dead, OLD);
        animal_dies(&mut w, n);
        rows(&w).into_iter().for_each(|i| a_well(&mut w, i));
        let burials = |w: &World| (0..w.jobs.len()).filter(|&k| w.jobs.number[k] >= 0 && w.jobs.goal[k] == BURY_IN_BEAST).collect::<Vec<_>>();
        if first {
            // The job is there first: it becomes that of whoever goes of itself.
            w.see_to_village(v, 1.0);
            let k = burials(&w)[0];
            w.begin_goal(hand, BURY_IN_BEAST, n, None);
            w.is_paid_for_it(hand);
            assert_eq!(w.agents.job[hand], k as i32);
        } else {
            // Somebody is at it already: nothing is offered.
            w.begin_goal(hand, BURY_IN_BEAST, n, None);
            w.see_to_village(v, 1.0);
            assert!(burials(&w).is_empty());
        }
    }
}

#[test]
fn a_village_pays_for_a_safe_burial_and_for_no_other() {
    let (mut w, t, v) = village(3);
    w.villages.keep[v] = 0.0;
    w.lay(t, Food { amount: 20.0, ..FOOD });
    let planner = w.row_of(w.villages.planner[v]).unwrap();
    let dead = (0..3).find(|&i| i != planner).unwrap();
    let hand = (0..3).find(|&i| i != planner && i != dead).unwrap();
    let (x, y) = w.map.grid.place(t);
    let near = |w: &World| {
        let all = (-6..=6).flat_map(|dy| (-6..=6).map(move |dx| (x + dx, y + dy))).filter_map(|(x, y)| w.map.grid.tile(x, y));
        all.into_iter().find(|&n| w.takes_grave(n) && w.way(hand, w.tile(hand), n).is_some()).unwrap()
    };
    let n = near(&w);
    (w.agents.x[dead], w.agents.y[dead]) = w.map.grid.centre(n);
    let uid = w.agents.uid[dead];
    w.die(dead, OLD);
    w.see_to_village(v, 1.0);
    let burials = |w: &World| (0..w.jobs.len()).filter(|&k| w.jobs.number[k] >= 0 && w.jobs.goal[k] == BURY_IN_BEAST).collect::<Vec<_>>();
    assert!(burials(&w).is_empty(), "there is no animal for it");

    animal_dies(&mut w, n);
    w.see_to_village(v, 1.0);
    w.see_to_village(v, 1.0);
    let k = burials(&w);
    assert_eq!(k.len(), 1, "one offer for one body");
    assert_eq!(w.jobs.person[k[0]], uid);
    assert!(w.take_job(hand, k[0]));
    let wage = w.agents.wage[hand];
    for _ in 0..900 {
        rows(&w).into_iter().for_each(|i| a_well(&mut w, i));
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(hand) {
            Do::Act(act) => acts[hand] = act,
            end => {
                w.job_ends(hand, end == Do::Done);
                w.step(&acts);
                break;
            }
        }
        w.step(&acts);
    }
    assert!((0..w.bodies.len()).any(|b| w.bodies.uid[b] == uid && w.bodies.buried[b] && w.bodies.within[b] == GRAZER));
    assert!(wage > 0.0 && (w.agents.owed[hand] - wage).abs() < 1e-9, "paid when it is done");
}

/// People with four homes on open land set ground aside for their dead, lay them there, and give it up when a home
/// stands beside it.
#[test]
fn a_place_with_homes_sets_ground_aside_for_its_dead() {
    let (mut w, t) = field(4);
    let (x, y) = w.map.grid.place(t);
    let doors = [t, w.map.grid.tile(x + 3, y).unwrap(), w.map.grid.tile(x, y + 3).unwrap(), w.map.grid.tile(x + 3, y + 3).unwrap()];
    let i = rows(&w)[0];
    assert!(w.brought_to(i, t).is_none(), "nobody lives here");
    for (n, t) in doors.into_iter().enumerate() {
        let who = rows(&w)[n];
        (w.agents.x[who], w.agents.y[who]) = w.map.grid.centre(t);
        w.look_again();
        hut(&mut w, who);
    }
    let spot = w.brought_to(i, t).expect("there is room around");
    assert!(w.tiles.rest[spot] && w.takes_grave(spot) && !w.vacant(spot));
    assert_eq!(w.resting.len(), 1);
    let (mx, my) = w.resting[0].middle;
    assert!(doors.iter().all(|&d| (w.map.grid.centre(d).0 - mx).hypot(w.map.grid.centre(d).1 - my) >= FROM_DOORS));
    assert_eq!(w.brought_to(i, t), Some(spot), "the next one goes to the same ground");
    // What grows wild between the graves is left alone, and so are the lanes.
    let ground: Vec<usize> = (0..w.tiles.rest.len()).filter(|&n| w.among_graves(n)).collect();
    for n in ground {
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(n);
        w.look_again();
        assert!(!w.possible(i)[FARM as usize], "tile {n}");
    }
    // Once it is full another is picked.
    for n in w.resting[0].tiles.clone() {
        w.tiles.grave[n as usize] = true;
    }
    let next = w.brought_to(i, t);
    assert!(next != Some(spot) && w.resting.len() == 2 || next.is_none());
    // A home beside it ends it, and with the last grave it is land like any other.
    for n in w.resting[0].tiles.clone() {
        w.tiles.grave[n as usize] = false;
    }
    let h = w.home_on(doors[1]).unwrap();
    w.homes.tile[h] = spot as u32;
    w.tick = DAY;
    w.see_to_resting();
    assert!(!w.tiles.rest[spot] && w.resting[0].tiles.is_empty());
}

/// Ground with a field on it or beside it is not picked.
#[test]
fn nobody_gives_up_a_field_for_the_dead() {
    let (mut w, t) = field(4);
    let (x, y) = w.map.grid.place(t);
    for (n, (a, b)) in [(0, 0), (3, 0), (0, 3), (3, 3)].into_iter().enumerate() {
        let who = rows(&w)[n];
        (w.agents.x[who], w.agents.y[who]) = w.map.grid.centre(w.map.grid.tile(x + a, y + b).unwrap());
        w.look_again();
        hut(&mut w, who);
    }
    let i = rows(&w)[0];
    let mut all = w.clone();
    let spot = w.brought_to(i, t).expect("there is room around");
    // The same place, with one square of a field where the grave would have been.
    all.tiles.tilled[spot] = 1.0;
    let other = all.brought_to(i, t);
    assert!(!all.among_graves(spot) && other != Some(spot));
}

/// An island where the dead could be brought below: the tile of an entrance with a room close behind it, and that room. Four
/// homes stand around, and somebody has died at the entrance.
fn by_a_cave() -> (World, usize, usize, usize) {
    for seed in 1..60 {
        let mut w = World::new(LAND, seed);
        w.know_mines();
        let doors: Vec<usize> = w.below.doors.iter().filter(|d| d.open).map(|d| d.tile as usize).collect();
        for t in doors {
            let Some((door, room, ticks)) = w.room_near(t, 0, |_| true) else { continue };
            let (x, y) = w.map.grid.place(t);
            let sides = [(5, 0), (-5, 0), (0, 5), (0, -5), (4, 4), (-4, 4), (4, -4), (-4, -4)];
            let fit: Vec<usize> = sides.iter().filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).filter(|&n| w.takes_grave(n) && !w.in_lane(n)).collect();
            if door != t || ticks > 15 || ticks == 0 || fit.len() < 4 {
                continue;
            }
            let all: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).collect();
            (0..w.agents.len()).filter(|i| !all[..4].contains(i)).for_each(|i| w.agents.energy[i] = 0.0);
            for (k, &who) in all[..4].iter().enumerate() {
                (w.agents.x[who], w.agents.y[who]) = w.map.grid.centre(fit[k]);
                keep_well(&mut w, who);
                w.look_again();
                hut(&mut w, who);
            }
            (w.agents.x[all[0]], w.agents.y[all[0]]) = w.map.grid.centre(t);
            w.look_again();
            return (w, all[0], t, room);
        }
    }
    panic!("no island with such a cave");
}

fn somebody_dead(w: &mut World, t: usize) -> usize {
    let b = w.bodies.push();
    (w.bodies.what[b], w.bodies.tile[b], w.bodies.size[b], w.bodies.uid[b]) = (A_PERSON, t as u32, 1.0, 88_888);
    b
}

/// Where a cave is nearer than any ground, the dead are laid down there. In an animal that does no harm, and nobody digs
/// beside them.
#[test]
fn the_dead_are_brought_into_a_cave_that_is_near() {
    let (mut w, i, t, room) = by_a_cave();
    let b = somebody_dead(&mut w, t);
    animal_dies(&mut w, t);
    assert!(does(&mut w, i, BURY_IN_BEAST, t), "it is done");
    assert!(w.bodies.buried[b] && w.bodies.below[b] == room as i32 && w.bodies.within[b] == GRAZER);
    assert!(!w.is_below(i) && w.agents.bears[i] < 0, "whoever brought it is out again");
    assert!(!w.tiles.grave[t] && w.vaults.len() == 1 && w.vaults[0].laid == 1);
    assert_eq!(w.foul_below(room), 0.0);
    let mut beside = vec![];
    w.below.around(room, |d, _| beside.push(d));
    assert!(beside.iter().all(|&d| !w.may_dig(d)));
    // Without the switch they go into the ground.
    w.rests_below = false;
    let c = somebody_dead(&mut w, t);
    assert!(does(&mut w, i, BURY, t) && w.bodies.buried[c] && w.bodies.below[c] < 0);
}

/// A plain grave below fouls that room and the blocks around it, and nothing on the grass. Whoever stays there falls ill.
#[test]
fn a_plain_grave_below_makes_ill_down_there_and_not_above() {
    let (mut w, i, t, room) = by_a_cave();
    somebody_dead(&mut w, t);
    assert!(does(&mut w, i, BURY, t));
    assert!(w.foul_below(room) > BARREN, "{}", w.foul_below(room));
    rest(&mut w, 2 * DAY);
    assert!(w.tiles.foul.iter().all(|&f| f == 0.0), "the grass stays sound");
    let ill = |w: &mut World, below: i32| {
        w.ills = Default::default();
        for _ in 0..6 {
            (w.agents.sick[i], w.agents.immune[i], w.agents.below[i], w.agents.steeped[i]) = (0, 0, below, 1.0);
            rest(w, DAY / 2);
        }
        w.ills[FROM_GROUND as usize]
    };
    assert!(ill(&mut w.clone(), room as i32) > 0);
    assert_eq!(ill(&mut w, -1), 0);
}

/// A full room takes nobody else, one that falls in neither, and it is forgotten once nobody lies there.
#[test]
fn a_room_below_fills_up_and_can_be_lost() {
    let (mut w, i, t, room) = by_a_cave();
    somebody_dead(&mut w, t);
    assert!(does(&mut w, i, BURY, t));
    for _ in 1..VAULT_HOLDS {
        let b = somebody_dead(&mut w, t);
        (w.bodies.buried[b], w.bodies.below[b], w.bodies.seeps[b]) = (true, room as i32, 1.0);
    }
    let next = somebody_dead(&mut w, t);
    assert!(does(&mut w, i, BURY, t) && w.bodies.below[next] != room as i32);
    w.cave_in(room);
    w.tick = DAY;
    w.see_to_vaults();
    assert!(w.vaults.iter().any(|v| v.room as usize == room && !v.open), "they lie there for good");
    (0..w.bodies.len()).filter(|&b| w.bodies.below[b] == room as i32).collect::<Vec<_>>().into_iter().for_each(|b| w.bodies.what[b] = NOBODY);
    w.see_to_vaults();
    assert!(w.vaults.iter().all(|v| v.room as usize != room));
}

/// Whoever grows hungry on the way below is not held to it, and no room lies far in.
#[test]
fn nobody_starves_over_a_burial_below() {
    let (mut w, i, t, room) = by_a_cave();
    somebody_dead(&mut w, t);
    assert!(w.place_for_dead(i, t).is_some_and(|p| p == super::super::world::vaults::Rest::Below(room)));
    assert!(w.vaults.iter().all(|v| v.ticks <= DEEPEST_REST));
    (w.agents.bears[i], w.agents.below[i], w.agents.ordered[i], w.agents.goal[i]) = (0, room as i32, true, BURY);
    w.agents.energy[i] = 0.5 * w.agents.cap[i];
    assert_eq!(w.stirred(i), None);
    w.agents.energy[i] = 0.2 * w.agents.cap[i];
    assert_eq!(w.stirred(i), Some(IN_NEED));
}
