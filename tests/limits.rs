//! So many at once and no more (constants/limits.rs): each has a place of its own, and nobody comes to harm for it.

use isosim_engine::settings::*;
use isosim_engine::simulation::World;

/// A lived-in island in the morning, with its limits, whatever the surroundings of the test say.
fn morning(seed: u64) -> World {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: EVERY_PART }, seed);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 150;
    w.look_around();
    assert!(w.has_limits);
    w
}

fn grown(w: &World) -> Vec<usize> {
    (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT && w.agents.energy[i] > 0.0).collect()
}

fn put(w: &mut World, i: usize, t: usize) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
}

/// Dry level land with nothing on it for two tiles around.
fn open_land(w: &World) -> usize {
    let g = w.map.grid;
    let dry = |n: usize| w.map.kind[n] != SEA && w.tiles.home[n] < 0 && w.tiles.work[n] < 0 && !w.tiles.wet[n] && w.tiles.plant_at[n] < 0;
    let around = |t: usize| {
        let (x, y) = g.place(t);
        (-2..=2).all(|dy| (-2..=2).all(|dx| g.tile(x + dx, y + dy).is_some_and(dry)))
    };
    (0..w.map.kind.len()).find(|&t| around(t)).unwrap()
}

/// The home with the most people that belong to it.
fn full_home(w: &World) -> (usize, usize) {
    let lives = |t: usize| w.agents.home.iter().filter(|&&h| h == t as i32).count();
    let t = (0..w.map.kind.len()).filter(|&t| w.home_on(t).is_some()).max_by_key(|&t| lives(t)).unwrap();
    (t, w.home_on(t).unwrap())
}

fn rest(w: &mut World, ticks: usize) {
    for _ in 0..ticks {
        for i in 0..w.agents.len() {
            (w.agents.water[i], w.agents.energy[i]) = (80.0, w.agents.cap[i].max(1.0) * (w.agents.energy[i] > 0.0) as u8 as f64);
        }
        let acts = vec![REST; w.agents.len()];
        w.step(&acts);
    }
}

#[test]
fn a_full_place_takes_nobody_else_until_somebody_leaves() {
    let mut w = morning(3);
    let (t, who) = (open_land(&w), grown(&w));
    let most = LIMITS[AT_PLANT].most as usize;
    for &i in &who[..most] {
        put(&mut w, i, t);
        assert!(w.take_place(i, AT_PLANT, t));
    }
    let late = who[most];
    assert!(!w.has_room(late, AT_PLANT, t) && !w.take_place(late, AT_PLANT, t));
    let mut spots: Vec<u8> = who[..most].iter().map(|&i| w.agents.spot_no[i]).collect();
    spots.dedup();
    assert_eq!(spots.len(), most, "each has another spot");
    assert_eq!(w.taken(AT_PLANT, t), most);
    w.leave_place(who[0]);
    assert!(w.take_place(late, AT_PLANT, t));
}

#[test]
fn a_place_is_kept_only_a_short_while_for_whoever_does_not_come() {
    let mut w = morning(3);
    let (t, who) = (open_land(&w), grown(&w));
    assert!(w.take_place(who[0], AT_PLANT, t));
    rest(&mut w, KEPT_FOR as usize + 2);
    assert_eq!(w.taken(AT_PLANT, t), 0);
}

#[test]
fn whose_it_is_comes_before_strangers_on_their_way_but_not_before_those_at_work() {
    let mut w = morning(4);
    let (t, _) = full_home(&w);
    let h = w.home_on(t).unwrap();
    let (own, others): (Vec<_>, Vec<_>) = grown(&w).into_iter().partition(|&i| w.belongs(i, h));
    let away = open_land(&w);
    for &i in &others[..2] {
        put(&mut w, i, away);
        assert!(w.take_place(i, AT_HUT_SITE, t));
    }
    assert!(!w.take_place(others[2], AT_HUT_SITE, t), "another stranger waits");
    assert!(w.take_place(own[0], AT_HUT_SITE, t), "one of the family doesn't");
    w.leave_place(own[0]);
    for &i in &others[..2] {
        put(&mut w, i, t);
        w.take_place(i, AT_HUT_SITE, t);
    }
    assert!(!w.take_place(own[0], AT_HUT_SITE, t), "whoever is at work goes on");
}

#[test]
fn a_whole_field_has_a_limit_beside_that_of_its_beds() {
    let mut w = morning(5);
    w.on_plan = false;
    let field = open_land(&w);
    let (x, y) = w.map.grid.place(field);
    let beds: Vec<usize> = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).map(|(dx, dy)| w.map.grid.tile(x + dx, y + dy).unwrap()).collect();
    beds.iter().for_each(|&t| w.tiles.tilled[t] = 1.0);
    w.set_limit(AT_FIELD, 1);
    let who = grown(&w);
    assert!(w.take_place(who[0], AT_BED, field));
    let shut: Vec<usize> = beds.into_iter().filter(|&t| t != field && !w.has_room(who[1], AT_BED, t)).collect();
    assert_eq!(shut.len(), 5, "the other beds of that field are full with it, and no others");
    w.set_limit(AT_FIELD, 12);
    assert!(shut.iter().all(|&t| w.has_room(who[1], AT_BED, t)), "for the harvest it takes more");
}

#[test]
fn a_full_home_still_lets_in_its_children_and_its_own_out_of_the_cold() {
    let mut w = morning(6);
    let (t, h) = full_home(&w);
    let most = w.room_in(h);
    let who = grown(&w);
    let away = open_land(&w);
    for i in 0..w.agents.len() {
        put(&mut w, i, away);
    }
    // All of them live here now, and as many as fit are inside.
    let all = &who[..most + FROM_THE_COLD + 1];
    for &i in all {
        (w.agents.home[i], w.agents.core[i]) = (t as i32, 37.0);
    }
    for &i in &all[..most] {
        put(&mut w, i, t);
    }
    w.look_around();
    assert!(w.light() > 0.05, "it is day");
    let next = all[most];
    assert!(!w.may_enter(next, t), "full by day");
    w.agents.core[next] = 35.0;
    assert!(w.may_enter(next, t), "whoever freezes comes in");
    w.agents.core[next] = 37.0;
    let age = std::mem::replace(&mut w.agents.age[next], 3 * LIFE_YEAR);
    assert!(w.may_enter(next, t), "so does a small child");
    w.agents.age[next] = age;
    w.tick += DAY / 2 + 100;
    w.look_around();
    assert!(w.light() < 0.05, "it is night");
    for &i in &all[most..most + FROM_THE_COLD] {
        assert!(w.may_enter(i, t), "at night the household moves closer together");
        put(&mut w, i, t);
        w.look_around();
    }
    assert!(!w.may_enter(all[most + FROM_THE_COLD], t), "but not without end");
}

#[test]
fn at_a_full_shore_only_whoever_is_dying_of_thirst_drinks() {
    let mut w = morning(7);
    let who = grown(&w);
    let i = who[2];
    let shore = (0..w.map.kind.len()).find(|&t| w.map.kind[t] != SEA && w.tiles.home[t] < 0 && w.tiles.work[t] < 0 && !w.swims(t) && w.drinks_from(i, t).is_some());
    let t = shore.expect("a shore with water to drink");
    for &j in &who[..3] {
        put(&mut w, j, t);
        (w.agents.pail[j], w.agents.water[j]) = (0.0, 0.5 * WATER_FULL);
    }
    let drink = |w: &mut World| {
        for &j in &who[..2] {
            put(w, j, t);
            assert!(w.take_place(j, AT_SHORE, t));
        }
        put(w, i, t);
        let before = w.agents.water[i];
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = DRINK_UP;
        w.step(&acts);
        w.agents.water[i] > before
    };
    assert!(!drink(&mut w), "it waits its turn");
    w.agents.water[i] = 0.1 * WATER_FULL;
    assert!(drink(&mut w), "it cannot wait");
}

#[test]
fn people_put_into_one_spot_stand_apart_a_while_later() {
    let mut w = morning(8);
    let (t, who) = (open_land(&w), grown(&w));
    let some = &who[..8];
    for &i in some {
        put(&mut w, i, t);
    }
    let nearest = |w: &World| {
        let mut least = f64::MAX;
        for (k, &i) in some.iter().enumerate() {
            for &j in &some[..k] {
                least = least.min((w.agents.x[i] - w.agents.x[j]).hypot(w.agents.y[i] - w.agents.y[j]));
            }
        }
        least
    };
    assert!(nearest(&w) < 0.01);
    rest(&mut w, 40);
    assert!(nearest(&w) > 1.6 * GIRTH, "{}", nearest(&w));
    let mut off = morning(8);
    off.has_limits = false;
    for &i in some {
        put(&mut off, i, t);
    }
    rest(&mut off, 40);
    assert!(nearest(&off) < 0.1, "without limits they stay where they are");
}

#[test]
fn without_limits_there_is_always_room_and_each_number_can_be_changed() {
    let mut w = morning(9);
    let (t, who) = (open_land(&w), grown(&w));
    w.set_limit(AT_PLANT, 1);
    assert!(w.take_place(who[0], AT_PLANT, t) && !w.has_room(who[1], AT_PLANT, t));
    w.set_limit(AT_PLANT, 0);
    assert!(w.has_room(who[1], AT_PLANT, t), "0 is no limit");
    assert!(!w.set_limit(USES, 1));
    w.has_limits = false;
    assert!(who.iter().all(|&i| w.take_place(i, AT_PLANT, t)));
    assert!(w.places_on(t).is_none());
}

#[test]
fn the_page_names_the_limits_in_the_order_of_the_table() {
    let page = std::fs::read_to_string("web/src/limits.js").unwrap();
    let list = page.split("export const LIMITS = [").nth(1).unwrap().split("\n];").next().unwrap();
    let names: Vec<&str> = list.lines().filter_map(|l| l.split('"').nth(1)).collect();
    assert_eq!(names, LIMITS.iter().map(|l| l.name).collect::<Vec<_>>());
    let planned = (PLANNED..SIZES.len()).filter(|&k| core_number(k).is_none()).map(|k| SIZES[k].name);
    assert!(planned.eq(PLANNED_LIMITS.iter().map(|&(name, ..)| name)));
}

#[test]
fn whoever_finds_others_at_the_nearest_tree_cuts_the_next_one() {
    use isosim_engine::goals::Do;
    let mut w = morning(6);
    let who = grown(&w);
    let i = who[2];
    // The edge of a wood: from here one tree is nearest.
    let from = (0..w.map.kind.len()).find(|&t| {
        let near = usize::try_from(w.map.wood[t]).ok().filter(|&n| n != t && w.home_on(n).is_none());
        w.may_post(i, t) && near.is_some_and(|n| (0..4).filter(|&d| [1, -1, 64, -64].get(d).is_some_and(|s| w.map.wood_at((n as i32 + s).max(0) as usize))).count() >= 2)
    });
    let from = from.unwrap();
    let tree = w.map.wood[from] as usize;
    put(&mut w, i, from);
    for &j in &who[..2] {
        put(&mut w, j, tree);
    }
    (w.agents.held[i], w.agents.held_look[i], w.agents.load[i], w.agents.pail[i]) = (0.0, -1, 0.0, 0.0);
    w.order(i, MARK_LAND, from, None);
    for _ in 0..120 {
        for &j in &who[..2] {
            put(&mut w, j, tree);
            assert!(w.take_place(j, AT_TREES, tree));
        }
        (w.agents.water[i], w.agents.energy[i]) = (80.0, w.agents.cap[i]);
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => break,
            Do::Stuck => panic!("gave up beside a wood with room in it"),
        }
        w.step(&acts);
        assert!(w.tile(i) != tree || w.agents.load[i] <= 0.0);
        if w.agents.load[i] > 0.0 {
            return;
        }
    }
    panic!("no wood");
}
