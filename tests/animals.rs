//! What the world promises about animals that hold each other back, and about those that people keep.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::Who;
use isosim_engine::world::pens::Pen;
use isosim_engine::world::squares::Plot;
use isosim_engine::world::Kind;

fn world(size: usize, people: usize, seed: u64) -> World {
    World::new(Settings { w: size, h: size, founders: people, parts: EVERY_PART }, seed)
}

/// Three kinds that eat each other in a circle, and the cattle beside them, all last: nobody puts in new ones. Nothing says
/// how many there can be, but that wolves keep others off their ground.
#[test]
fn all_kinds_last_in_the_circle() {
    let lasts = |seed: u64| {
        let mut w = world(128, 0, seed);
        (0..3 * YEAR).for_each(|_| w.step(&[]));
        w.count_animals()[..ANIMALS].iter().all(|&n| n > 0)
    };
    let all: Vec<bool> = std::thread::scope(|s| {
        let runs: Vec<_> = (700..706).map(|seed| s.spawn(move || lasts(seed))).collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    assert!(
        all.iter().filter(|&&yes| yes).count() >= 5,
        "three years on, on which islands all four are left: {all:?}"
    );
}

/// A kind that is taken away stays away, and its prey and hunters are still there to feel it.
#[test]
fn whoever_watches_can_tip_the_balance() {
    let mut w = world(96, 0, 5);
    let before = w.count_animals();
    assert!(before[..ANIMALS].iter().all(|&n| n > 0), "all kinds begin: {before:?}");
    assert_eq!(w.take_away(SNAKE), before[SNAKE as usize]);
    (0..200).for_each(|_| w.step(&[]));
    assert_eq!(w.count_animals()[SNAKE as usize], 0);
    assert_eq!(w.let_loose(SNAKE, 10), 10);
    assert_eq!(w.count_animals()[SNAKE as usize], 10);
    assert_eq!(w.let_loose(9, 10), 0, "there is no such kind");
}

/// A pen on level ground, closed all around, and a tile inside with the fence north of it.
fn pen() -> (World, usize, usize) {
    (1..)
        .find_map(|seed| {
            let mut w = world(64, 8, seed);
            let [wide, deep] = PEN;
            let grid = w.map.grid;
            let at = (0..grid.h as i32)
                .flat_map(|y| (0..grid.w as i32).map(move |x| (x, y)))
                .find(|&(x, y)| {
                    let plot = Plot { x: x - 1, y: y - 1, wide: wide + 2, deep: deep + 2, way: 0 };
                    let level = grid.tile(x, y).map(|t| w.map.level[t]);
                    plot.squares().all(|(u, v)| {
                        let t = grid.tile(u, v);
                        t.is_some_and(|t| {
                            w.map.kind[t] == GRASS
                                && Some(w.map.level[t]) == level
                                && w.home_on(t).is_none()
                        })
                    })
                })?;
            let plot = Plot { x: at.0, y: at.1, wide, deep, way: 0 };
            let gate = grid.tile(at.0 + 2, at.1 + deep - 1)?;
            w.pens.push(Pen { plot, gate, house: w.agents.house[0] });
            let me = (w.agents.x[0], w.agents.y[0]);
            while let Some(t) = w.next_rail(0, me) {
                w.pile_up(t, FENCE_RAIL, 0.0, t == gate, None);
                let k = w.work_on(t).unwrap();
                w.works.rails[k] = true;
            }
            Some((w, grid.tile(at.0 + 2, at.1 + 1)?, grid.tile(at.0 + 2, at.1)?))
        })
        .unwrap()
}

#[test]
fn rails_hold_cattle_and_boars_but_neither_wolves_nor_snakes() {
    let (mut w, inside, rail) = pen();
    assert_eq!(w.pen_stands(0), 1.0);
    assert_eq!(w.pen_around(inside), Some(0));
    for (kind, goes) in [(HUNTER, true), (GRAZER, false), (BOAR, false), (SNAKE, true)] {
        w.animals.kind[0] = kind;
        (w.animals.x[0], w.animals.y[0]) = w.map.grid.centre(inside);
        assert_eq!(w.passes(inside, rail, Who::Animal(0)), goes, "{}", KIND_NAMES[kind as usize]);
    }
    // With a whole wall in its place a wolf stays out as well.
    w.pile_up(rail, 2.0, 0.0, false, None);
    w.animals.kind[0] = HUNTER;
    assert!(!w.passes(inside, rail, Who::Animal(0)), "nothing leaps a wall");
}

/// Somebody grown beside one of the cattle that is used to people, with a rope in hand.
fn herder() -> (World, usize, usize) {
    let mut w = world(64, 8, 3);
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
    (w.animals.x[a], w.animals.y[a], w.animals.calm[a]) = (w.agents.x[i], w.agents.y[i], 1.0);
    let t = w.animal_tile(a);
    w.order(i, BRING_ANIMAL, t, Some(a));
    (w, i, a)
}

#[test]
fn whoever_brings_an_animal_home_keeps_it() {
    let (mut w, i, a) = herder();
    w.handle_rope(i);
    assert_eq!(w.animals.led[a], w.agents.uid[i], "it has a rope around its neck");
    w.handle_rope(i);
    assert_eq!(
        (w.animals.led[a], w.animals.owner[a]),
        (-1, w.agents.house[i]),
        "and it is let go where it is to stay"
    );
    assert!(w.is_our_animal(i, a));
    assert!(w.events.iter().any(|e| e.kind == Kind::Herded));
}

#[test]
fn to_lead_away_what_others_keep_is_theft() {
    let (mut w, i, a) = herder();
    let owner = (0..w.agents.len()).find(|&j| w.agents.house[j] != w.agents.house[i]).unwrap();
    w.animals.owner[a] = w.agents.house[owner];
    (w.agents.x[owner], w.agents.y[owner]) = (w.agents.x[i], w.agents.y[i]);
    w.handle_rope(i);
    assert!(
        w.events.iter().any(|e| e.kind == Kind::Pilfered && e.who == w.agents.uid[i]),
        "it counts as theft"
    );
}

#[test]
fn a_small_herd_is_for_breeding_unless_one_is_wasting_away() {
    let (mut w, i, _) = herder();
    let herd: Vec<usize> =
        (0..w.animals.len()).filter(|&a| w.animals.kind[a] == GRAZER).take(BREEDERS + 1).collect();
    assert_eq!(herd.len(), BREEDERS + 1);
    for &a in &herd {
        (w.animals.age[a], w.animals.food[a], w.animals.led[a]) = (2 * GROWN_AT, 100.0, -1);
        w.animals.owner[a] = w.agents.house[i];
    }
    assert!(w.to_slaughter(&herd).is_some(), "one more than they breed from");
    assert_eq!(w.to_slaughter(&herd[1..]), None);
    w.animals.food[herd[2]] = 0.5 * WASTING;
    assert_eq!(w.to_slaughter(&herd[1..]), Some(herd[2]));
}

#[test]
fn only_grown_cattle_can_pull() {
    let (mut w, _, a) = herder();
    (w.animals.age[a], w.animals.food[a]) = (4 * GROWN_AT, 100.0);
    assert!(w.strength(a) > 0.9);
    w.animals.age[a] = GROWN_AT / 2;
    assert_eq!(w.strength(a), 0.0, "a calf");
    (w.animals.age[a], w.animals.kind[a]) = (4 * GROWN_AT, BOAR);
    assert_eq!(w.strength(a), 0.0, "a boar");
}

/// Nothing keeps people from hunting. But what they hunt learns to fear them, and lies low where they can't find it.
#[test]
fn hunted_animals_learn_to_hide() {
    let (mut w, i, a) = herder();
    let b = (0..w.animals.len()).find(|&b| b != a && w.animals.kind[b] == GRAZER).unwrap();
    (w.animals.x[b], w.animals.y[b], w.animals.calm[b]) = (w.animals.x[a] + 1.0, w.animals.y[a], 0.0);
    w.wound_animal(i, a, 0.01);
    assert_eq!(w.wariness(a), 1.0, "the one that was struck");
    assert!(w.wariness(b) > 0.0 && w.wariness(b) < 1.0, "and one that saw it: {}", w.wariness(b));
    let wood = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == FOREST).unwrap();
    (w.animals.x[b], w.animals.y[b]) = w.map.grid.centre(wood);
    w.animals.mode[b] = 0;
    let far = 0.8 * w.circle.found_from;
    assert!(w.escapes_eye(b, far * far), "a wary one among trees");
    let was = w.animals.mode[b];
    w.animals.mode[b] = isosim_engine::world::animals::TURNED;
    assert!(!w.escapes_eye(b, far * far), "one that charges is seen from there");
    w.animals.mode[b] = was;
    w.animals.calm[b] = 0.0;
    assert!(!w.escapes_eye(b, far * far), "one that was never hunted is found from there");
    w.animals.owner[b] = 1;
    assert!(!w.escapes_eye(b, 100.0), "one that is kept doesn't hide");
}

#[test]
fn hay_feeds_them_when_the_grass_is_gone() {
    let (mut w, i, a) = herder();
    let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && w.tiles.home[t] < 0).unwrap();
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    (w.tiles.grass[t], w.agents.hay[i]) = (1.0, 0.0);
    let act = |w: &mut World, what: u8| {
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = what;
        w.step(&acts);
    };
    (0..3).for_each(|_| act(&mut w, MOW));
    let cut = w.agents.hay[i];
    assert!(cut > 2.5 * MOWS * HAY_ON && w.tiles.grass[t] < 0.6, "{cut}");
    act(&mut w, STACK_HAY);
    assert_eq!((w.agents.hay[i], w.tiles.hay[t]), (0.0, cut));
    w.tiles.grass[t] = 0.0;
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(t);
    (w.animals.food[a], w.animals.age[a], w.animals.owner[a]) = (50.0, 2 * GROWN_AT, w.agents.house[i]);
    act(&mut w, REST);
    assert!(w.animals.food[a] > 50.0 && w.tiles.hay[t] < cut, "{} {}", w.animals.food[a], w.tiles.hay[t]);
}

/// Two of a family share out the pieces of a fence between them, and a cow in the way is driven off.
#[test]
fn a_family_builds_its_pen_together() {
    let takes = |builders: usize| {
        let (mut w, inside, _) = pen();
        let house = w.agents.house[0];
        let all: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).take(builders).collect();
        assert_eq!(all.len(), builders);
        // The fence is gone again, all but where it is to stand.
        for k in 0..w.works.len() {
            if w.works.rails[k] {
                w.pile_up(w.works.tile[k] as usize, -FENCE_RAIL, 0.0, false, None);
            }
        }
        assert_eq!(w.pen_stands(0), 0.0);
        let cow = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
        (1..=3000).find(|_| {
            for &i in &all {
                let a = &mut w.agents;
                (a.house[i], a.water[i], a.tired[i], a.core[i], a.hurt[i]) = (house, 90.0, 0.2, 37.0, 0.0);
                (a.energy[i], a.asleep[i]) = (0.7 * a.cap[i], 0);
                // They have wood enough beside them.
                if a.load[i] < FENCE_RAIL {
                    (a.load[i], a.rock[i], a.held[i]) = (1.0, false, 0.0);
                }
                if a.goal[i] != MAKE_PEN || a.goal_at[i] < 0 {
                    w.order(i, MAKE_PEN, inside, None);
                }
            }
            (w.animals.food[cow], w.animals.hurt[cow]) = (100.0, 0.0);
            let acts: Vec<u8> = (0..w.agents.len())
                .map(|i| match all.contains(&i).then(|| w.pursue(i)) {
                    Some(isosim_engine::goals::Do::Act(a)) => a,
                    _ => REST,
                })
                .collect();
            w.step(&acts);
            w.pen_stands(0) >= 1.0
        })
    };
    let (one, two) = (takes(1).expect("one closes it"), takes(2).expect("two close it"));
    assert!(two < one, "{two} ticks for two, {one} for one");
}

#[test]
fn nobody_digs_a_grave_in_a_pen() {
    let (mut w, inside, _) = pen();
    assert!(!w.takes_grave(inside));
    w.pens[0].house = -1;
    assert!(w.takes_grave(inside), "the same ground without a pen");
}

/// A family that has no room for a pen around its home doesn't set out to build one, and looks again the day after.
#[test]
fn nobody_sets_out_to_build_a_pen_where_there_is_no_room() {
    let (mut w, inside, _) = pen();
    w.pens.clear();
    // The level ground here is as large as one pen, and seldom where the plan of a village would have it: see plan.rs.
    w.on_plan = false;
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    let h = w.found_home(inside);
    (w.homes.strength[h], w.agents.home[i]) = (HUT, inside as i32);
    let mut waits = |full: bool| {
        w.homes.no_pen[h] = 0;
        w.tiles.grave.fill(full);
        for _ in 0..DAY {
            w.tick += 1;
            w.look_for_pen_room();
        }
        w.homes.no_pen[h] > w.tick
    };
    assert!(waits(true), "graves all around");
    assert!(!waits(false), "the same place without them");
}

/// Whoever has enough leaves wild animals alone, and a hungry one hunts. What somebody began hungry it may finish, and a wolf
/// that is after people is always struck.
#[test]
fn only_the_hungry_hunt() {
    let (mut w, i, a) = herder();
    let here = w.animal_tile(a);
    w.set_trees(here, 0.0);
    w.look_again();
    let fed = |w: &mut World, much: f64| (w.agents.energy[i], w.agents.broth[i]) = (much * w.agents.cap[i], 0.0);
    w.begin_goal(i, IDLE, w.ground(i), None);
    fed(&mut w, 0.9);
    assert!(!w.would_hunt(i, a) && w.game(i).is_none());
    fed(&mut w, 0.3);
    assert!(w.would_hunt(i, a) && w.game(i).is_some());
    let t = w.animal_tile(a);
    w.begin_goal(i, CHASE, t, Some(a));
    fed(&mut w, 0.9);
    assert!(w.would_hunt(i, a), "it finishes what it began");
    w.begin_goal(i, IDLE, t, None);
    (w.animals.kind[a], w.animals.mode[a]) = (HUNTER, isosim_engine::world::animals::CHASING);
    assert!(w.would_hunt(i, a), "a wolf in the act");
    w.animals.mode[a] = isosim_engine::world::animals::ROAMING;
    assert!(!w.would_hunt(i, a));
    w.spares = false;
    assert!(w.would_hunt(i, a), "as it was");
}

/// A field with so many grown cattle around the middle and one person beside them, hungry and grown.
fn herd_and_hunter(many: usize) -> (World, usize, Vec<usize>) {
    let mut w = world(64, 8, 3);
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    let (x, y) = (w.agents.x[i], w.agents.y[i]);
    for a in 0..w.animals.len() {
        w.animals.food[a] = 0.0;
    }
    for j in (0..w.agents.len()).filter(|&j| j != i) {
        w.agents.energy[j] = 0.0;
    }
    w.let_loose(GRAZER, many);
    let all: Vec<usize> = (0..w.animals.len()).filter(|&a| w.animals.food[a] > 0.0).collect();
    for (k, &a) in all.iter().enumerate() {
        (w.animals.x[a], w.animals.y[a], w.animals.calm[a]) = (x + 0.6 + 0.3 * k as f64, y, 0.0);
    }
    w.circle.brave = [1.0; ANIMALS];
    w.look_again();
    (w, i, all)
}

fn turned(w: &World, all: &[usize]) -> usize {
    all.iter().filter(|&&a| w.animals.mode[a] == isosim_engine::world::animals::TURNED).count()
}

/// Enough cattle turn on whoever strikes one of them, and it gets hurt. A few run, as they do without this, and tame ones
/// leave it to others.
#[test]
fn a_herd_stands_by_its_own() {
    let after = |many: usize, change: &dyn Fn(&mut World, &[usize])| {
        let (mut w, i, all) = herd_and_hunter(many);
        change(&mut w, &all);
        w.wound_animal(i, all[0], 0.2);
        let came = turned(&w, &all);
        let rest = vec![REST; w.agents.len()];
        (0..20).for_each(|_| w.step(&rest));
        (came, w.agents.hurt[i])
    };
    let (came, hurt) = after(8, &|_, _| {});
    assert!(came > 0 && came <= COME_AT_ONCE && hurt > 0.05, "{came} came, a wound of {hurt}");
    assert_eq!(after(2, &|_, _| {}).0, 0, "two alone run");
    assert_eq!(after(8, &|w, _| w.stands = false).0, 0);
    assert_eq!(after(8, &|w, all| all.iter().for_each(|&a| w.animals.calm[a] = 1.0)).0, 0, "tame ones");
}

#[test]
fn a_mother_guards_her_calf() {
    let (mut w, i, all) = herd_and_hunter(2);
    let (cow, calf) = (all[0], all[1]);
    w.animals.age[calf] = 50;
    (w.animals.mother[calf], w.animals.mother_row[calf]) = (w.animals.uid[cow], cow as i32);
    w.wound_animal(i, calf, 0.1);
    assert_eq!(turned(&w, &[cow]), 1);
    assert_eq!(turned(&w, &[calf]), 0, "the small one runs");
}

#[test]
fn a_hurt_boar_charges_and_a_snake_bites_the_foot() {
    let (mut w, i, all) = herd_and_hunter(2);
    w.animals.kind[all[0]] = BOAR;
    w.wound_animal(i, all[0], 0.2);
    assert_eq!(turned(&w, &all), 1);
    let (mut w, i, all) = herd_and_hunter(1);
    let mut bitten = 0;
    for _ in 0..STAYS_OUT * 40 {
        (w.animals.kind[all[0]], w.animals.food[all[0]]) = (SNAKE, 100.0);
        (w.animals.x[all[0]], w.animals.y[all[0]]) = (w.agents.x[i], w.agents.y[i]);
        (w.agents.hurt[i], w.agents.energy[i], w.agents.water[i]) = (0.0, 0.7 * w.agents.cap[i], 90.0);
        let walk = 1 + (w.tick / 4 % 2 * 4) as u8;
        let acts: Vec<u8> = (0..w.agents.len()).map(|j| if j == i { walk } else { REST }).collect();
        w.step(&acts);
        bitten += w.events.iter().filter(|e| e.kind == Kind::Charged).count();
    }
    assert!(bitten > 0, "it is out of its hole some of the time");
}

/// Whoever sees an animal that has turned on people takes fright as at a wolf, and the badly hurt start no hunt.
#[test]
fn people_know_when_to_leave_it() {
    let (mut w, i, all) = herd_and_hunter(8);
    w.agents.energy[i] = 0.3 * w.agents.cap[i];
    assert!(!w.is_dangerous(all[1]) && w.would_hunt(i, all[1]));
    w.agents.hurt[i] = 0.6;
    assert!(!w.would_hunt(i, all[1]), "hurt");
    w.agents.hurt[i] = 0.0;
    w.wound_animal(i, all[0], 0.2);
    let bull = all.iter().copied().find(|&a| w.animals.mode[a] == isosim_engine::world::animals::TURNED).unwrap();
    assert!(w.is_dangerous(bull));
    w.agents.hurt[i] = 0.6;
    assert!(w.would_hunt(i, bull), "it is after them, so they may strike it");
}

/// A boar that runs past somebody asleep doesn't turn on them, even where it can't get on.
#[test]
fn only_hunters_corner_a_boar() {
    let after = |sleeps: bool| {
        let (mut w, i, all) = herd_and_hunter(1);
        let a = all[0];
        w.animals.kind[a] = BOAR;
        (w.animals.hurt[a], w.agents.asleep[i]) = (if sleeps { 0.0 } else { 0.05 }, sleeps as i32);
        (w.animals.mode[a], w.animals.prey[a], w.animals.clock[a]) = (isosim_engine::world::animals::FLEEING, i as i32, 20);
        (w.animals.x[a], w.animals.y[a]) = (w.agents.x[i], w.agents.y[i]);
        w.flee(a);
        w.animals.mode[a] == isosim_engine::world::animals::TURNED
    };
    assert!(!after(true) && after(false));
}

/// So many grown wolves on one spot, full and ready to bear.
fn wolves(many: usize, pack_size: usize, seed: u64) -> (World, Vec<usize>) {
    let mut w = world(128, 0, seed);
    (0..w.animals.len()).for_each(|a| w.animals.food[a] = 0.0);
    w.pack_size = pack_size;
    w.let_loose(HUNTER, many);
    let all: Vec<usize> = (0..w.animals.len()).filter(|&a| w.animals.food[a] > 0.0).collect();
    assert_eq!(all.len(), many);
    let (x, y) = (w.animals.x[all[0]], w.animals.y[all[0]]);
    for (k, &a) in all.iter().enumerate() {
        (w.animals.x[a], w.animals.y[a], w.animals.age[a]) = (x, y, GROWN_AT + 1000 - k as i32);
        (w.animals.food[a], w.animals.bore[a]) = (ANIMAL_FULL, -100_000);
    }
    w.look_again();
    (w, all)
}

fn cubs(w: &World) -> usize {
    (0..w.animals.len()).filter(|&a| w.animals.food[a] > 0.0 && w.animals.age[a] < 10).count()
}

/// Where enough wolves live no more are born, however well they are fed. Where there is room a wolf bears two.
#[test]
fn a_pack_keeps_to_its_area() {
    for (many, pack_size, born) in [(5, HOLDS_AREA, 0), (5, 0, 5), (1, HOLDS_AREA, 2), (1, 0, 1)] {
        let (mut w, _) = wolves(many, pack_size, 5);
        w.step(&[]);
        assert_eq!(cubs(&w), born, "{many} together, room for {pack_size}");
    }
}

/// The youngest of too many look for a place elsewhere, so that fewer are left around the oldest.
#[test]
fn the_young_leave() {
    let stay = |pack_size: usize| -> usize {
        let on = |seed: u64| {
            let (mut w, all) = wolves(8, pack_size, seed);
            for _ in 0..500 {
                all.iter().for_each(|&a| w.animals.food[a] = 120.0);
                w.step(&[]);
            }
            let (x, y) = (w.animals.x[all[0]], w.animals.y[all[0]]);
            all.iter().filter(|&&a| (w.animals.x[a] - x).hypot(w.animals.y[a] - y) < TERRITORY).count() - 1
        };
        (5..15).map(on).sum()
    };
    let (with, without) = (stay(HOLDS_AREA), stay(0));
    assert!(with * 4 < without * 3, "on ten islands {with} beside the oldest, and {without} without packs");
}

/// A hungry wolf goes where it smells prey, and doesn't starve walking about.
#[test]
fn hungry_wolves_follow_a_scent() {
    let gets = |pack_size: usize| {
        let ends = |seed: u64| {
            let (mut w, all) = wolves(1, pack_size, seed);
            let a = all[0];
            w.let_loose(GRAZER, 1);
            let b = (0..w.animals.len()).find(|&b| w.animals.food[b] > 0.0 && b != a).unwrap();
            // As far off on land as it can still smell it.
            let (x, y) = (w.animals.x[a], w.animals.y[a]);
            let far = |t: usize| {
                let (u, v) = w.map.grid.centre(t);
                (u - x).hypot(v - y)
            };
            let t = (0..w.map.kind.len()).filter(|&t| w.map.kind[t] > FRESH && (14.0..18.0).contains(&far(t))).min_by(|&p, &q| far(p).total_cmp(&far(q)));
            let Some(t) = t else { return 0.0 };
            let (u, v) = w.map.grid.centre(t);
            for _ in 0..120 {
                (w.animals.x[b], w.animals.y[b], w.animals.food[a]) = (u, v, 60.0);
                w.step(&[]);
            }
            (w.animals.x[a] - u).hypot(w.animals.y[a] - v)
        };
        (5..15).map(ends).sum::<f64>() / 10.0
    };
    let (with, without) = (gets(HOLDS_AREA), gets(0));
    assert!(with < without - 3.0, "{with} tiles off after a while, and {without} without");
}

/// A snake leaves a cub alone that a grown wolf is with.
#[test]
fn a_pack_watches_its_cubs() {
    let taken = |pack_size: usize, grown_there: bool| {
        let (mut w, all) = wolves(2, pack_size, 5);
        let (a, cub) = (all[0], all[1]);
        w.let_loose(SNAKE, 1);
        let s = (0..w.animals.len()).find(|&b| w.animals.kind[b] == SNAKE && w.animals.food[b] > 0.0).unwrap();
        let (x, y) = (w.animals.x[cub], w.animals.y[cub]);
        for _ in 0..400 {
            (w.animals.x[a], w.animals.y[a]) = if grown_there { (x + 1.0, y) } else { (x + 15.0, y) };
            (w.animals.x[cub], w.animals.y[cub], w.animals.age[cub]) = (x, y, 20);
            (w.animals.x[s], w.animals.y[s], w.animals.food[s], w.animals.food[a]) = (x, y + 0.5, 60.0, ANIMAL_FULL);
            w.step(&[]);
            if w.animals.food[cub] <= 0.0 {
                return true;
            }
        }
        false
    };
    assert!(taken(HOLDS_AREA, false), "left alone it is taken");
    assert!(!taken(HOLDS_AREA, true), "but not beside a grown one");
}
