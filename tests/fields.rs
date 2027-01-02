//! What feeds a field: dung from the homes and the herds, water in dry weeks, and a ditch.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

/// A lived-in island on a morning in spring.
fn spring(seed: u64) -> World {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: EVERY_PART }, seed);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR + 100;
    w.weather = [0, 0];
    w.locks = false; // everybody may feed a bed, village or not
    w.to_water.clear();
    w.look_around();
    let acts = vec![REST; w.agents.len()];
    w.step(&acts);
    w
}

fn grown(w: &World) -> usize {
    (0..w.agents.len()).find(|&i| w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT && w.agents.home[i] >= 0 && w.agents.below[i] < 0).unwrap()
}

/// i has its hands free and is well, and stands on tile t.
fn put(w: &mut World, i: usize, t: usize) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    let a = &mut w.agents;
    (a.held[i], a.held_look[i], a.load[i], a.asleep[i], a.dung[i]) = (0.0, -1, 0.0, 0, 0.0);
    (a.bucket[i], a.pail[i], a.water[i], a.energy[i], a.tired[i]) = (0.0, 0.0, 50.0, a.cap[i], 0.0);
}

/// A flat piece of open grass, `wide` tiles each way, with a bed in the middle of it in which something grows.
fn bed(w: &mut World, wide: i32, by_water: bool) -> usize {
    let free = |w: &World, t: usize| {
        w.map.kind[t] == GRASS && w.home_on(t).is_none() && w.tiles.work[t] < 0 && w.site_on(t).is_none() && !w.before_a_door(t) && w.tiles.trees[t] < 0.2 && w.pen_around(t).is_none()
    };
    let t = (0..w.map.kind.len()).find(|&t| {
        let (x, y) = w.map.grid.place(t);
        let open = (0..(2 * wide + 1).pow(2)).all(|k| w.map.grid.tile(x + k % (2 * wide + 1) - wide, y + k / (2 * wide + 1) - wide).is_some_and(|n| free(w, n) && w.map.lies(n) == w.map.lies(t)));
        open && w.tiles.plant_at[t] >= 0 && w.water_from(t) > 2 && (!by_water || w.water_from(t) <= WATER_FOR_BEDS)
    });
    let t = t.expect("no open grass");
    let f = w.tiles.plant_at[t] as usize;
    (w.tiles.tilled[t], w.plants.care[f], w.tiles.rich[t], w.tiles.moist[t]) = (0.5, 0.2, 0.4, 0.9);
    // Nobody else's.
    w.keeps_growth = false;
    w.set_stages(false);
    for n in 0..w.tiles.dung.len() {
        w.tiles.dung[n] = 0.0;
    }
    t
}

/// What i does of its own accord for its goal, for so many ticks at most.
fn goes_on(w: &mut World, i: usize, ticks: usize) {
    for _ in 0..ticks {
        let Do::Act(act) = w.pursue(i) else { return };
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = act;
        w.step(&acts);
    }
}

#[test]
fn what_people_eat_lies_on_a_heap_by_their_home_and_never_by_the_water() {
    let mut w = spring(3);
    let i = grown(&w);
    let home = w.agents.home[i] as usize;
    let Some(heap) = w.heap_by(home) else { panic!("no room for a heap") };
    assert!(w.water_from(heap) > HEAP_FROM_WATER as u8 && !w.is_field(heap) && w.home_on(heap).is_none());
    put(&mut w, i, home);
    w.agents.waste[i] = 0.5;
    let before = w.tiles.dung[heap];
    w.tick = YEAR + 200;
    w.step(&vec![REST; w.agents.len()]);
    assert!(w.tiles.dung[heap] > before + 0.4, "{} {}", before, w.tiles.dung[heap]);
    assert!(w.agents.waste[i] < 0.1);
}

#[test]
fn who_looks_after_a_poor_bed_brings_dung_to_it_first() {
    let after = |on: bool| {
        let mut w = spring(3);
        w.dungs = on;
        let t = bed(&mut w, 1, false);
        let (x, y) = w.map.grid.place(t);
        let heap = (0..49).map(|k| (x + k % 7 - 3, y + k / 7 - 3)).filter_map(|(x, y)| w.map.grid.tile(x, y));
        let heap = heap.filter(|&n| n != t && matches!(w.map.kind[n], GRASS | FOREST) && w.home_on(n).is_none() && w.map.lies(n) == w.map.lies(t)).next().unwrap();
        w.tiles.dung[heap] = 1.0;
        let i = grown(&w);
        put(&mut w, i, t);
        w.agents.age[i] = ADULT + 100;
        w.order(i, TEND, t, None);
        goes_on(&mut w, i, 120);
        (w.tiles.rich[t], w.tiles.dung[heap])
    };
    let (with, left) = after(true);
    let (without, lies) = after(false);
    assert!(with > without + 0.1, "{with} {without}");
    assert!(left < 0.85 && lies > left, "{left} {lies}");
}

#[test]
fn a_dry_bed_is_watered_out_of_a_bucket() {
    let after = |on: bool| {
        let mut w = (3..).find_map(|seed| std::panic::catch_unwind(|| { let mut w = spring(seed); let t = bed(&mut w, 1, true); (w, t) }).ok()).unwrap();
        let t = w.1;
        let w = &mut w.0;
        w.waters_beds = on;
        (w.tiles.rich[t], w.tiles.moist[t]) = (0.9, 0.2);
        let i = grown(w);
        put(w, i, t);
        w.agents.bucket[i] = 1.0;
        w.order(i, TEND, t, None);
        goes_on(w, i, 90);
        w.tiles.moist[t]
    };
    let (with, without) = (after(true), after(false));
    assert!(with > without + 0.15, "{with} {without}");
}

#[test]
fn a_village_leads_water_to_its_fields_and_most_ditches_fill() {
    let (mut dug, mut full) = (0, 0);
    for seed in 1..25 {
        let mut w = spring(seed);
        let homes = (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0).map(|h| w.homes.tile[h] as usize);
        let Some(ditch) = homes.into_iter().find_map(|t| w.best_ditch(t)) else { continue };
        assert!(!ditch.is_empty() && ditch.len() <= DITCH_LONG);
        assert!(ditch.iter().all(|&t| !w.is_field(t as usize) && w.map.kind[t as usize] > FRESH));
        // Somebody digs all of it, load by load.
        for &t in ditch.iter() {
            for _ in 0..DITCH_DEEP {
                if w.map.kind[t as usize] != FRESH {
                    w.heap_up(t as usize, -1);
                    w.turn_rivers();
                }
            }
        }
        dug += 1;
        full += (w.map.kind[ditch[0] as usize] == FRESH) as i32;
    }
    assert!(dug >= 2 && 3 * full >= 2 * dug, "{full} of {dug}");
}

#[test]
fn a_deserted_heap_feeds_the_ground_it_lies_on() {
    let mut w = spring(3);
    let t = bed(&mut w, 1, false);
    w.tiles.dung[t] = 0.3;
    let before = w.tiles.rich[t];
    for _ in 0..DAY / SOIL_EVERY {
        w.renew_soil();
        w.tick += SOIL_EVERY - w.tick % SOIL_EVERY;
    }
    assert!(w.tiles.rich[t] > before && w.tiles.dung[t] < 0.3);
}

/// Where planners choose, a village feeds its fields only in the ways it has opened, and a camp in none.
#[test]
fn a_village_feeds_its_fields_once_it_has_chosen_to() {
    let (mut w, _, v) = super::center::planned();
    (w.has_planners, w.locks) = (true, true);
    w.villages.ways[v] = 0;
    for k in [DUNG_WAY, WATER_WAY, DITCH_WAY] {
        assert!(!w.feeds_beds(Some(v), k) && !w.feeds_beds(None, k));
        w.villages.ways[v] |= 1 << k;
        assert!(w.feeds_beds(Some(v), k) && !w.feeds_beds(None, k));
    }
    w.locks = false;
    assert!(w.feeds_beds(None, DUNG_WAY), "nobody has to choose");
}

/// A village never has less land for having learnt more, and where nobody farms any better it has the land of before.
#[test]
fn each_step_of_better_farming_adds_land() {
    use isosim_engine::world::stages::limits_with;
    let all = |e: &isosim_engine::world::stages::Earned| e.start + e.adds.iter().sum::<u16>();
    let (now, before) = (limits_with(true)[OF_FIELDS], limits_with(false)[OF_FIELDS]);
    assert!(all(&now) <= now.most && all(&before) <= before.most);
    for k in [OXEN_WAY, DUNG_WAY, WATER_WAY, DITCH_WAY] {
        assert!(now.adds[k] > 0, "{}", OPENINGS[k].name);
    }
}

/// Two beds alike through a winter: under a cover greens grow all the time, and in the open there is next to nothing.
#[test]
fn a_field_under_a_cover_bears_in_winter() {
    let gives = |shelter: f64, rich: f64| {
        let mut w = World::new(Settings { w: 64, h: 64, founders: 0, parts: EVERY_PART & !HUNTERS }, 3);
        let t = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == GRASS && w.tiles.plant_at[t] >= 0 && w.tiles.rich[t] > 0.4).unwrap();
        w.tick = (0.6 * YEAR as f64) as i32;
        let mut all = 0.0;
        while w.tick < YEAR {
            let Ok(f) = usize::try_from(w.tiles.plant_at[t]) else { break };
            (w.tiles.rich[t], w.tiles.shelter[t], w.tiles.tilled[t], w.plants.care[f]) = (rich, shelter, 0.8, 0.8);
            if w.tick % 50 == 0 {
                let some = (w.leaves(f) - 0.4).max(0.0);
                if some > 0.0 {
                    w.pick_by_hand(f, some);
                    all += some;
                }
            }
            w.step(&[]);
        }
        all
    };
    let (open, cold, warm) = (gives(0.0, 0.7), gives(1.0, 0.3), gives(1.0, 0.7));
    assert!(warm > 4.0 * open && warm > 2.0 * cold, "{open} {cold} {warm}");
    assert!((gives(0.9, 0.7) - open).abs() < 1e-9, "it does nothing before it is finished");
}

/// It comes last: after dung and ditches, and only to a large village.
#[test]
fn a_village_protects_a_field_only_after_all_the_rest() {
    let (mut w, _, v) = super::center::planned();
    (w.has_planners, w.locks, w.has_stages, w.has_centers) = (true, true, true, true);
    w.villages.ways[v] = 1 << DUNG_WAY;
    w.villages.stage[v] = 5;
    assert!(!w.comes_before(v, COVER_WAY).is_empty());
    w.villages.ways[v] |= 1 << WATER_WAY | 1 << DITCH_WAY;
    assert!(w.comes_before(v, COVER_WAY).is_empty() && w.ways_left(v).contains(&COVER_WAY));
    w.villages.stage[v] = 2;
    assert!(!w.ways_left(v).contains(&COVER_WAY));
    w.villages.stage[v] = 5;
    w.covers_beds = false;
    assert!(!w.ways_left(v).contains(&COVER_WAY));
}

/// Load by load: wood for the poles and mats, stone for the wall, and it keeps nothing off until all of that is there.
#[test]
fn a_cover_goes_up_load_by_load() {
    use isosim_engine::world::covers::Cover;
    let (mut w, _, v) = super::center::planned();
    let i = (0..w.agents.len()).find(|&i| w.agents.village[i] == v as i32 && w.agents.age[i] >= ADULT).unwrap();
    let near = w.villages.tile[v] as usize;
    let free = |&t: &usize| w.map.kind[t] == GRASS && w.home_on(t).is_none() && w.tiles.work[t] < 0 && w.site_on(t).is_none() && !w.before_a_door(t) && !w.in_lane(t);
    let t = (0..w.map.kind.len()).filter(free).min_by_key(|&t| {
        let ((x, y), (a, b)) = (w.map.grid.place(t), w.map.grid.place(near));
        (x - a).pow(2) + (y - b).pow(2)
    });
    let t = t.unwrap();
    w.tiles.tilled[t] = 1.0;
    w.covers.push(Cover { village: v as i32, beds: vec![t as u32], has: [0.0, COVER_TAKES[1]], sound: false });
    let mut loads = 0;
    while !w.covers[0].sound && loads < 20 {
        put(&mut w, i, t);
        (w.agents.load[i], w.agents.rock[i], w.agents.ore[i], w.agents.earth[i], w.agents.coal[i]) = (1.0, false, false, false, false);
        w.agents.age[i] = ADULT + 100;
        w.order(i, RAISE, t, None);
        goes_on(&mut w, i, 40);
        loads += 1;
    }
    assert!(w.covers[0].sound && w.tiles.shelter[t] >= 1.0, "{loads} {:?}", w.covers[0]);
    assert!(loads as f64 >= COVER_TAKES[0]);
}
