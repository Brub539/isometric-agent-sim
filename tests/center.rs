//! What the rules about the center of a village promise.

use super::cores::place;
use super::owners::FOOD;
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

/// A village on the plan, with ground kept for its center.
pub fn planned() -> (World, usize, usize) {
    let (mut w, t, v) = place();
    // What each stage opens is tried in rise.rs.
    (w.on_plan, w.has_centers, w.has_stages) = (true, true, false);
    w.quarters = vec![
        WILD;
        w.map.grid.w.div_ceil(BLOCK_WIDE as usize)
            * w.map.grid.h.div_ceil(BLOCK_DEEP as usize)
    ];
    (w, t, v)
}

/// The same with a hall, and with so many of its parts after that.
fn with_parts(more: usize) -> (World, usize, usize, usize) {
    let (mut w, t, v) = planned();
    for _ in 0..=more {
        assert!(w.give_center(v), "there is room for it");
    }
    let h = w.hall_of(v).expect("a hall stands");
    (w, t, v, h)
}

#[test]
fn each_part_gives_more_homes_and_no_two_lie_on_each_other() {
    let (mut w, _, v) = planned();
    assert_eq!(w.homes_allowed(v), w.facts[FREE_HOMES] as usize, "a camp may have a few");
    let mut before = w.homes_allowed(v);
    for _ in 0..PARTS_OF_CENTER.len() {
        if !w.give_center(v) {
            break;
        }
        assert!(w.homes_allowed(v) > before);
        before = w.homes_allowed(v);
    }
    let center = w.center(v).unwrap();
    assert!(center.stands().count() >= 3, "{center:?}");
    let mut taken = std::collections::HashSet::new();
    for p in &center.parts {
        for k in 0..PARTS_OF_CENTER[p.kind as usize].bays {
            assert!(taken.insert([p.at[0] + k, p.at[1], p.at[2]]), "{center:?}");
        }
    }
}

/// Every part stands beside another one on the same floor, or over or under one.
#[test]
fn every_part_joins_another() {
    let (w, _, v, _) = with_parts(2);
    let center = w.center(v).unwrap();
    let bays = |p: &isosim_engine::world::center::Part| {
        (0..PARTS_OF_CENTER[p.kind as usize].bays)
            .map(|k| [p.at[0] + k, p.at[1], p.at[2]])
            .collect::<Vec<_>>()
    };
    for (k, p) in center.parts.iter().enumerate().skip(1) {
        let others: Vec<[i8; 3]> = center.parts[..k].iter().flat_map(bays).collect();
        let joins = bays(p)
            .iter()
            .any(|a| others.iter().any(|b| (0..3).map(|n| (a[n] - b[n]).abs()).sum::<i8>() == 1));
        assert!(joins, "{center:?}");
    }
}

/// Each bay lies level by itself, so that no floor stands aslant.
#[test]
fn every_bay_lies_level() {
    let mut seen = 0;
    for seed in 0..4 {
        let parts = EVERY_PART & !WEATHER;
        let mut w = World::new(Settings { w: 96, h: 96, founders: 40, parts }, 40 + seed);
        w.begin_lived_in(YEAR / 4, YEAR / 2);
        w.give_cores();
        for c in &w.centers {
            let mut lies = std::collections::HashMap::new();
            for (x, y) in c.parts.iter().flat_map(|p| c.ground_of(p)) {
                let bay = ((x - c.corner.0).div_euclid(BAY), (y - c.corner.1).div_euclid(BAY));
                let level = w.map.lies(w.map.grid.tile(x, y).unwrap());
                assert_eq!(*lies.entry(bay).or_insert(level), level, "{c:?}");
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no island had a center");
}

/// The core of a village lies in its hall, goes to the safest room with whoever runs the village, and never gets lost.
#[test]
fn the_core_lies_in_the_safest_room() {
    let (mut w, _, v, h) = with_parts(0);
    let lies = |w: &World| w.center(v).unwrap().holds_core().map(|p| p.kind);
    assert_eq!(lies(&w), Some(HALL));
    while w.give_center(v) {}
    assert_eq!(lies(&w), Some(HALL), "nobody has carried it yet");
    let office = w.homes.tile[h] as usize;
    let safest = w
        .center(v)
        .unwrap()
        .stands()
        .map(|p| p.kind)
        .max_by_key(|&k| PARTS_OF_CENTER[k as usize].safe);
    let planner = w.row_of(w.villages.planner[v]).unwrap();
    (w.agents.x[planner], w.agents.y[planner]) = w.map.grid.centre(office);
    w.hides_core(v);
    assert_eq!(lies(&w), safest);
    w.centers.iter_mut().for_each(|c| c.parts.truncate(1));
    assert_eq!(lies(&w), Some(HALL), "its room has gone");
}

/// Whoever plans can choose a part instead: one at a time, and each of them once.
#[test]
fn planners_can_choose_what_comes_next() {
    let (mut w, _, v) = planned();
    assert!(!w.begin_chosen(v, WORKSHOP), "there is no hall");
    w.give_center(v);
    let h = w.hall_of(v).unwrap();
    assert!(w.part_fits(h, WORKSHOP).is_some() && w.begin_chosen(v, WORKSHOP));
    assert_eq!(w.begun_part(h).map(|p| p.kind), Some(WORKSHOP));
    assert!(
        w.part_fits(h, WORKSHOP).is_none() && !w.begin_chosen(v, STOREROOM),
        "that one comes first"
    );
}

#[test]
fn homes_are_enough_only_where_the_center_says_so() {
    let (mut w, t, v) = planned();
    w.places.homes_of = vec![w.homes_allowed(v); v + 1];
    assert!(w.homes_are_enough(t) && !w.may_begin_home(t));
    w.give_center(v);
    assert!(!w.homes_are_enough(t), "the hall is good for more");
    w.has_centers = false;
    w.places.homes_of = vec![1000; v + 1];
    assert!(!w.homes_are_enough(t));
}

/// The last part falls first, the hall last, and homes that stand stay.
#[test]
fn a_center_falls_part_by_part() {
    let (mut w, _, v, h) = with_parts(1);
    let (all, homes) = (w.homes_allowed(v), w.homes.len());
    assert_eq!(w.center(v).unwrap().parts.len(), 2);
    let wood = w.homes.timber[h];
    let hall = w.facts[HALL_WOOD];
    w.homes.timber[h] = hall + 0.1 * (wood - hall);
    for _ in 0..2 * VILLAGE_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.hall_of(v).is_some() && w.homes_allowed(v) < all);
    w.homes.timber[h] = 0.2 * hall;
    for _ in 0..2 * VILLAGE_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.hall_of(v).is_none());
    assert_eq!(w.homes_allowed(v), w.facts[FREE_HOMES] as usize);
    assert!(w.homes.len() >= homes);
}

/// In the hall one knows of a piece of work at once. Word of it takes longer, and longest where there is no hall.
#[test]
fn word_of_work_goes_out_from_the_hall() {
    let (mut w, t, v, h) = with_parts(0);
    w.lay(t, Food { amount: 20.0, ..FOOD });
    let door = w.homes.tile[h] as usize;
    let planner = w.row_of(w.villages.planner[v]).unwrap();
    let (near, far) = ((planner + 1) % 3, (planner + 2) % 3);
    (w.agents.x[near], w.agents.y[near]) = w.map.grid.centre(door);
    let corner = w.map.grid.tile(1, 1).unwrap();
    (w.agents.x[far], w.agents.y[far]) = w.map.grid.centre(corner);
    let k = w.offer_work(planner, COOPER, t, None, 1.0, false, 1).unwrap();
    assert!(w.has_heard(near, k) && !w.has_heard(far, k));
    w.tick += WORD_TAKES;
    assert!(w.has_heard(far, k));
    w.tick = w.jobs.begun[k] + WORD_TAKES;
    w.homes.sound[h] = false;
    assert!(!w.has_heard(far, k), "without a hall it takes longer");
    w.has_centers = false;
    assert!(w.has_heard(far, k));
}

/// The cellar keeps what is in the store, the tower is a lookout, and whoever has no home sleeps in the loft.
#[test]
fn what_lies_below_and_above_is_of_use() {
    let (mut w, t, v, h) = with_parts(0);
    for kind in [OFFICE, WORKSHOP] {
        assert!(w.begin_chosen(v, kind) && w.give_center(v));
    }
    let store = w.home_on(t).unwrap();
    w.homes.strength[store] = HUT;
    let rots = |w: &World| {
        let mut w = w.clone();
        w.lay(t, Food { amount: 5.0, dry: 0.0, ..FOOD });
        let before = w.tiles.pile[t];
        (0..PILE_EVERY).for_each(|_| {
            w.tick += 1;
            w.rot_piles();
        });
        before - w.tiles.pile[t]
    };
    let before = rots(&w);
    assert!(before > 0.0 && w.begin_chosen(v, CELLAR) && w.give_center(v));
    assert!(rots(&w) < 0.5 * before);
    assert!(!w.is_watched_from(h));
    assert!(w.begin_chosen(v, WATCH) && w.give_center(v));
    assert!(w.is_watched_from(h));
    let center = w.center(v).unwrap();
    let under = |p: &isosim_engine::world::center::Part| {
        center.stands().find(|q| q.at == [p.at[0], p.at[1], 0]).unwrap().kind
    };
    assert!(
        center.stands().filter(|p| p.at[2] > 0).all(|p| under(p) != HALL),
        "the hall is open up to its roof"
    );
    assert!(w.begin_chosen(v, LOFT) && w.give_center(v));
    let i = w.row_of(w.villages.planner[v]).unwrap();
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    w.agents.home[i] = -1;
    assert_eq!(w.bed_in_loft(i), Some(w.office_of(v)));
    w.agents.home[i] = t as i32;
    assert_eq!(w.bed_in_loft(i), None);
}

/// Where a herd stands when the roof goes up it is driven out, and none walks in later.
#[test]
fn no_animal_stands_in_a_hall() {
    let (mut w, _, v) = planned();
    w.keep_ground_for_center(v);
    let at = w.center(v).unwrap().tile as usize;
    for t in [at, at, at + 1] {
        super::drives::animal(&mut w, t);
    }
    assert!(w.give_center(v));
    let h = w.hall_of(v).unwrap();
    let inside = |w: &World| {
        (0..w.animals.len()).filter(|&a| w.home_on(w.animal_tile(a)) == Some(h)).count()
    };
    assert_eq!(inside(&w), 0);
    for _ in 0..200 {
        w.step(&vec![REST; w.agents.len()]);
        assert_eq!(inside(&w), 0);
    }
}

/// A stream that runs through its quarter takes nothing from a hall that stands beside it.
#[test]
fn a_stream_beside_it_washes_nothing_away() {
    let (mut w, _, _, h) = with_parts(0);
    let center = w.centers[0].clone();
    let built: Vec<(i32, i32)> = center.parts.iter().flat_map(|p| center.ground_of(p)).collect();
    let (x, y) = center.corner;
    let all = (0..BAYS[1] * BAY).flat_map(|b| (0..BAYS[0] * BAY).map(move |a| (x + a, y + b)));
    let free = all.into_iter().find(|s| !built.contains(s)).unwrap();
    let stream = w.map.grid.tile(free.0, free.1).unwrap();
    w.map.kind[stream] = FRESH;
    w.tiles.wet[stream] = true;
    assert!(w.swims(stream) && !w.stands_in_water(h));
    let under = w.map.grid.tile(built[0].0, built[0].1).unwrap();
    w.map.kind[under] = FRESH;
    w.tiles.wet[under] = true;
    assert!(w.stands_in_water(h));
}

/// Part by part its walls are changed to stone, from the ground up, while it goes on being used. Then it is good for more
/// homes and stands for longer. What nobody brings stone for stays of wood.
#[test]
fn wood_gives_way_to_stone() {
    let (mut w, _, v, h) = with_parts(1);
    w.facts[CORES_FROM] = 2.0; // nobody has hands to spare for anything else
    let homes = w.homes_allowed(v);
    assert!(w.begin_stone(h) && !w.begin_stone(h), "one at a time");
    assert_eq!(w.turning_part(h).map(|p| p.kind), Some(HALL));
    assert!(w.lacks_loads(h)[1] >= w.stone_for(HALL) - 1e-6 && w.hall_of(v) == Some(h));
    assert_eq!(w.homes_allowed(v), homes);
    w.centers[0].parts[0].since = w.tick - STAKES_LAST * DAY - 1;
    for _ in 0..2 * VILLAGE_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.turning_part(h).is_none() && w.center(v).unwrap().parts[0].made == OF_WOOD);
    assert!(w.begin_stone(h));
    w.homes.rock[h] += w.stone_for(HALL);
    for _ in 0..2 * VILLAGE_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert_eq!(w.center(v).unwrap().parts[0].made, OF_STONE);
    assert!(w.homes_allowed(v) > homes);
}

/// The vault lies under the cellar, and the core in it.
#[test]
fn the_vault_lies_deepest() {
    let (mut w, _, v, h) = with_parts(0);
    assert!(w.part_fits(h, VAULT).is_none(), "there is no cellar yet");
    assert!(w.begin_chosen(v, CELLAR) && w.give_center(v));
    assert!(w.begin_chosen(v, VAULT) && w.give_center(v));
    let center = w.center(v).unwrap();
    let deep = center.stands().min_by_key(|p| p.at[2]).unwrap();
    assert_eq!((deep.kind, deep.at[2]), (VAULT, -2));
    assert!(PARTS_OF_CENTER.iter().all(|p| p.safe <= PARTS_OF_CENTER[VAULT as usize].safe));
}

/// A storeroom makes room for food in the store, and a workshop teaches: each part is of use to what stands already.
#[test]
fn rooms_serve_the_village() {
    let (mut w, t, v, _) = with_parts(0);
    let room = |w: &World| {
        let mut w = w.clone();
        w.lay(t, Food { amount: 1.0, ..FOOD });
        w.wants(Good::Food, isosim_engine::world::goods::Spot::Home(t))
    };
    w.villages.keep[v] = 1000.0;
    let before = room(&w);
    while !w.has_part(v, STOREROOM) {
        assert!(w.give_center(v));
    }
    assert!((room(&w) - before - w.facts[STOREROOM_FOOD]).abs() < 1e-6);
}

#[test]
fn without_centers_nothing_is_kept_for_one() {
    let (mut w, _, v) = planned();
    w.has_centers = false;
    for _ in 0..2 * VILLAGE_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.centers.is_empty() && !w.give_center(v) && !w.quarters.contains(&CENTER_HERE));
}

/// The barrels of a storeroom are made at the hall that waits for them, and no more than it waits for.
#[test]
fn a_hall_takes_the_barrels_that_its_storeroom_waits_for() {
    let (mut w, _, v, h) = with_parts(0);
    let (at, i) = (w.homes.tile[h] as usize, w.row_of(w.villages.planner[v]).unwrap());
    (w.agents.tool[i], w.agents.load[i]) = (1.0, 1.0);
    assert!(!w.can_cooper(i, at), "it waits for none");
    assert!(w.begin_chosen(v, STOREROOM));
    assert!(!w.can_cooper(i, at), "as it was before steps were paid for, whatever it waits for");
    (w.has_planners, w.locks, w.points) = (true, true, true);
    assert!(w.can_cooper(i, at));
    w.homes.barrels[h] = w.facts[STOREROOM_BARRELS];
    assert!(!w.can_cooper(i, at));
}
