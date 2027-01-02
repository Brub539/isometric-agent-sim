//! What the rules about the core buildings of a village promise.

use super::owners::{a_well, village, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::owners::Whose;
use isosim_engine::world::Kind;
use isosim_engine::world::mines::{BOULDERS, IRON};

/// Everybody goes on with what they are at, for so many ticks; the others rest. Says what happened.
fn works(w: &mut World, ticks: usize) -> Vec<Kind> {
    let mut all = vec![];
    for _ in 0..ticks {
        // They don't forget each other over a long piece of work.
        for j in 1..3 {
            if w.agents.village[j] >= 0 {
                (0..j).for_each(|i| w.known.set(i, j, 0.9));
            }
        }
        let mut acts = vec![REST; w.agents.len()];
        for i in 0..w.agents.len() {
            if w.agents.energy[i] <= 0.0 || w.agents.goal_at[i] < 0 || w.agents.asleep[i] > 0 {
                continue;
            }
            match w.pursue(i) {
                Do::Act(act) => acts[i] = act,
                end => {
                    if end == Do::Stuck {
                        let a = &w.agents;
                        println!("{} at {}: stuck with {}, step {}, did {}, load {:.2} {:?}, tool {:.2}, to {} bumps {} held {}", w.tick, w.tile(i), GOAL_KINDS[a.goal[i] as usize].0, a.goal_step[i], a.goal_did[i], a.load[i], w.ware_of(i), a.tool[i], a.goal_to[i], a.bumps[i], a.held[i]);
                    }
                    w.job_ends(i, end == Do::Done);
                    w.agents.goal_at[i] = -1;
                }
            }
        }
        w.step(&acts);
        all.extend(w.events.iter().map(|e| e.kind));
        for i in 0..acts.len() {
            if w.agents.energy[i] > 0.0 {
                a_well(w, i);
            }
        }
    }
    all
}

/// A village of three, with trees beside the store and nothing else in the way.
pub fn place() -> (World, usize, usize) {
    let (mut w, t, v) = village(3);
    (w.has_cores, w.on_grid, w.pays) = (true, true, 0.0);
    w.facts = std::array::from_fn(|k| FACTS[k].value);
    w.weather = [0, 0];
    (w, t, v)
}

/// The nearest tile to the store on which this building could be begun.
fn ground(w: &World, v: usize, k: usize) -> usize {
    w.core_ground(v, k).expect("there is room for it")
}

/// The village has this building, finished. Returns its row and its tile.
fn has(w: &mut World, v: usize, k: usize) -> (usize, usize) {
    let t = ground(w, v, k);
    let plot = w.plot_for(CORES[k], t, 4);
    w.put_up(CORES[k], plot).unwrap();
    w.tick = (w.tick / 40 + 1) * 40;
    works(w, 1);
    let h = w.core_of(v, k).expect("what nobody owns near a village is the village's");
    (h, w.homes.tile[h] as usize)
}

fn put(w: &mut World, i: usize, t: usize) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    w.agents.goal_at[i] = -1;
}

#[test]
fn a_granary_goes_up_load_by_load_and_becomes_the_store() {
    let (mut w, old, v) = place();
    w.lay(old, Food { amount: 5.0, ..FOOD });
    let t = ground(&w, v, 0);
    w.map.mines[old] = BOULDERS;
    w.map.quarry.fill(old as i32);
    w.map.stones.fill(old as i32);
    w.begin_goal(0, RAISE, t, None);
    let mut all = vec![];
    for _ in 0..40 {
        all.extend(works(&mut w, 50));
        if w.agents.goal_at[0] < 0 {
            break;
        }
        if let Some(h) = w.core_on(t).filter(|&h| !w.homes.sound[h]) {
            assert_eq!(w.roof(t), 0.0, "there is no roof before all of it stands");
            assert_eq!(w.homes.village[h], v as i32);
        }
    }
    let h = w.core_on(t).expect("it stands");
    assert!(w.homes.sound[h] && all.contains(&Kind::CoreBuilt), "it lacks {:?}", w.lacks_loads(h));
    assert_eq!(w.storehouse(v), Some(h));
    assert!(w.stored(v) > 4.0 && w.tiles.pile[old] == 0.0, "the food is carried over");
    assert!(w.homes.village[w.home_on(old).unwrap()] < 0);
    assert!(w.belongs(1, h) && w.shut(h));
}

#[test]
fn food_keeps_in_a_granary_and_rots_where_it_does_not_fit() {
    let left = |granary: bool| {
        let (mut w, mut t, v) = place();
        if granary {
            t = has(&mut w, v, 0).1;
            w.facts[MICE_EAT] = 0.0;
        }
        for i in 0..3 {
            put(&mut w, i, 0);
        }
        w.lay(t, Food { amount: 60.0, ..FOOD });
        for _ in 0..DAY {
            w.rot_piles();
            w.tick += 1;
        }
        w.tiles.pile[t]
    };
    let (hut, granary) = (left(false), left(true));
    assert!(granary > 59.5, "{granary} of 60");
    assert!(hut < 45.0 && hut > 30.0, "{hut} of 60");
}

#[test]
fn mice_come_when_nobody_does_and_go_when_somebody_is_there() {
    let (mut w, _, v) = place();
    let (h, t) = has(&mut w, v, 0);
    w.lay(t, Food { amount: 100.0, ..FOOD });
    let far = w.villages.tile[v] as usize + 5;
    for i in 0..3 {
        put(&mut w, i, far);
    }
    works(&mut w, 1600);
    let (mice, food) = (w.homes.mice[h], w.tiles.pile[t]);
    assert!(mice > 0.5 && food < 97.0, "{mice} mice, {food} left");
    put(&mut w, 0, t);
    works(&mut w, 120);
    assert_eq!(w.homes.mice[h], 0.0);
}

#[test]
fn metal_from_deep_down_becomes_steel_in_the_smithy_and_is_enough_for_many() {
    let (mut w, _, v) = place();
    let (smithy, s) = has(&mut w, v, 2);
    w.store_in(smithy, Good::Coal, 1.0);
    put(&mut w, 1, s);
    let a = &mut w.agents;
    (a.load[1], a.rock[1], a.ore[1], a.lode[1]) = (1.0, true, true, IRONSTONE);
    a.iron.fill(0.0);
    for _ in 0..400 {
        if w.agents.load[1] <= 0.0 { break }
        let mut acts = vec![REST; w.agents.len()];
        acts[1] = MAKE;
        put(&mut w, 1, s);
        w.step(&acts);
    }
    assert!(w.agents.iron[1] >= RICH_EDGE + STEEL && w.agents.lode[1] == 0, "{}", w.agents.iron[1]);
    assert!((0..w.agents.len()).any(|i| i != 1 && w.agents.iron[i] >= RICH_EDGE), "others get some too");
    assert!(w.kept_in(smithy, Good::Coal) < 0.6);
}

#[test]
fn a_pit_makes_charcoal_of_wood_and_a_smithy_makes_blades_of_ore() {
    let (mut w, old, v) = place();
    let (pit, p) = has(&mut w, v, 1);
    let (smithy, s) = has(&mut w, v, 2);
    w.begin_goal(0, BURN_COAL, p, None);
    let all = works(&mut w, 900);
    assert!(all.contains(&Kind::Charred), "fill {}", w.kept_in(pit, Good::Wood));
    assert!((w.kept_in(pit, Good::Coal) - w.facts[PIT_GIVES]).abs() < 1e-6);
    // Ore lies by the store, and stones to sharpen a tool with.
    w.map.mines[old + 1] = IRON;
    w.map.vein.fill(old as i32 + 1);
    w.agents.tool[1] = 1.0;
    w.agents.practice[1][IRONWORK] = 1.0;
    w.begin_goal(1, SMITH, s, None);
    let all = works(&mut w, 600);
    assert!(all.contains(&Kind::Forged));
    assert!(w.agents.iron[1] == 1.0 && w.agents.tool[1] > 0.9, "the smith has the first");
    assert!(w.kept_in(smithy, Good::Blade) >= 0.9, "and another one is for the village: {}", w.kept_in(smithy, Good::Blade));
    w.store_in(smithy, Good::Blade, 1.0 - w.kept_in(smithy, Good::Blade));
    (w.agents.asleep[2], w.agents.tired[2]) = (0, 0.0);
    w.begin_goal(2, COLLECT, s, None);
    works(&mut w, 60);
    assert!(w.agents.iron[2] == 1.0 && w.kept_in(smithy, Good::Blade) == 0.0);
}

#[test]
fn an_open_fire_makes_iron_half_as_good() {
    let smelted = |cores: bool| {
        let (mut w, t, _) = place();
        w.has_cores = cores;
        let n = t + 3;
        put(&mut w, 0, n);
        w.tiles.fire[n] = 200;
        w.fires.push(n as u32);
        let a = &mut w.agents;
        (a.load[0], a.rock[0], a.ore[0], a.iron[0], a.tool[0]) = (1.0, true, true, 0.0, 1.0);
        while w.agents.load[0] > 0.0 {
            w.smelt(0, n);
        }
        w.agents.iron[0]
    };
    assert!((smelted(true) - 0.5 * smelted(false)).abs() < 1e-9);
}

/// A village with a watchtower and somebody on it, and a stranger a good way off who comes to rob the store.
fn watched(far: i32) -> (World, usize, usize, usize) {
    let (mut w, _, v) = place();
    let (_, t) = has(&mut w, v, 3);
    let level = w.map.level[t];
    w.map.level.fill(level);
    w.look_again();
    w.tick = w.tick / DAY * DAY + DAY / 4;
    let (x, y) = w.map.grid.place(t);
    let there = w.map.grid.tile(x + if x > 24 { -far } else { far }, y).unwrap();
    put(&mut w, 2, there);
    w.agents.village[2] = -1;
    w.agents.house[2] = 99;
    w.agents.line[2] = 99;
    (0..2).for_each(|i| w.known.set(i, 2, 0.0));
    put(&mut w, 0, t);
    w.begin_goal(0, GUARD, t, None);
    let store = w.villages.tile[v] as usize;
    w.begin_goal(2, RAID, store, None);
    (w, v, t, there)
}

#[test]
fn a_lookout_sees_who_comes_to_rob_from_far_off() {
    let sees = |far: i32| {
        let (mut w, _, _, there) = watched(far);
        for _ in 0..16 {
            put(&mut w, 2, there);
            w.agents.goal_at[2] = w.villages.tile[0] as i32;
            let acts = vec![REST; w.agents.len()];
            w.step(&acts);
        }
        (w.agents.spies[0], w.danger_known(0))
    };
    let (spies, danger) = sees(15);
    assert!(spies >= 0 && danger.is_some_and(|d| d.0 == 1), "{danger:?}");
    assert_eq!(sees(22).0, -1, "nobody sees so far");
}

#[test]
fn a_horn_wakes_a_village_and_a_drum_carries_less_far() {
    let woken = |horn: bool, far: i32| {
        let mut woke = 0;
        for round in 0..60 {
            let (mut w, _, t, _) = watched(15);
            if horn {
                w.agents.horn[0] = 1.0;
            } else {
                let h = w.home_on(t).unwrap();
                w.homes.drum[h] = 1.0;
            }
            (0..round).for_each(|_| { w.rng.unit(); });
            works(&mut w, 9);
            let (x, y) = w.map.grid.place(t);
            let bed = w.map.grid.tile(x, if y > 24 { y - far } else { y + far }).unwrap();
            put(&mut w, 1, bed);
            (w.agents.asleep[1], w.agents.tired[1]) = (200, 0.9);
            w.begin_goal(0, SOUND_ALARM, t, None);
            works(&mut w, 11);
            woke += (w.agents.asleep[1] <= 0) as usize;
            if w.agents.asleep[1] <= 0 {
                assert_eq!(w.agents.alarm_what[1], 1, "it hears that people come");
                assert_eq!(w.agents.alarm_by[1], w.agents.uid[0]);
            }
        }
        woke
    };
    let (horn, drum) = (woken(true, 12), woken(false, 12));
    assert!(horn >= 21, "{horn} of 60 woke from the horn");
    assert!(drum < horn && drum >= 3, "{drum} of 60 woke from the drum");
    assert_eq!(woken(false, 22), 0);
}

#[test]
fn whoever_hears_an_alarm_looks_up_and_is_told_of_the_place() {
    let (mut w, _, t, _) = watched(15);
    w.agents.horn[0] = 1.0;
    let (x, y) = w.map.grid.place(t);
    let there = w.map.grid.tile(x, if y > 24 { y - 6 } else { y + 6 }).unwrap();
    put(&mut w, 1, there);
    works(&mut w, 9);
    w.begin_goal(1, IDLE, w.tile(1), None);
    w.settle_mind(1, 0);
    w.begin_goal(0, SOUND_ALARM, t, None);
    let mut stirred = false;
    for _ in 0..4 {
        works(&mut w, 1);
        stirred |= w.stirred(1) == Some(CALLED);
    }
    assert!(stirred);
    let mut out = Default::default();
    w.sense(1, &mut out);
    assert!(out.me[S_ALARM] > 0.3 && out.me[S_OUR_ALARM] == 1.0);
    w.offer_alarm_to(1, &mut out);
    assert!(out.goals[ALARM_AT] >= 0 && out.places[ALARM_AT][P_RAIDED] > 0.0);
}

#[test]
fn a_drum_is_hollowed_out_of_a_log_and_cracks_in_time() {
    let (mut w, t, v) = place();
    let h = w.storehouse(v).unwrap();
    w.agents.tool[0] = 1.0;
    w.begin_goal(0, MAKE_DRUM, t, None);
    works(&mut w, 200);
    assert!(w.homes.drum[h] > 0.9, "{}", w.homes.drum[h]);
    assert!(w.hangs_at(1, t).is_some());
    w.facts[DRUM_LASTS] = 0.5;
    works(&mut w, 500);
    assert_eq!(w.homes.drum[h], 0.0);
}

#[test]
fn horns_come_from_deer_and_a_thief_has_to_look_for_one_in_a_barrel() {
    let (mut w, t, v) = place();
    let h = w.storehouse(v).unwrap();
    let deer = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0);
    if let Some(a) = deer {
        w.facts[HORN_ODDS] = 1.0;
        w.animals.age[a] = 100_000;
        let there = w.animal_tile(a);
        w.wound_animal(0, a, 100.0);
        assert!(w.arms_on(there).is_some_and(|k| w.arms.horn[k] > 0.0));
        put(&mut w, 0, there);
        w.begin_goal(0, PICK_UP, there, None);
        works(&mut w, 3);
        assert_eq!(w.agents.horn[0], 1.0);
    }
    w.agents.horn[0] = 1.0;
    put(&mut w, 0, t);
    w.begin_goal(0, PUT_BY, t, None);
    works(&mut w, 2);
    assert_eq!(w.agents.horn[0], 0.0);
    assert!(w.hangs_at(1, t).is_some(), "everybody of the village can use it there");
    // The thief is in: with barrels there it takes a while.
    w.agents.village[2] = -1;
    (w.agents.house[2], w.agents.line[2]) = (99, 99);
    (0..2).for_each(|i| w.known.set(i, 2, 0.0));
    w.homes.barrels[h] = 2.0;
    put(&mut w, 2, t);
    w.begin_goal(2, RAID, t, None);
    assert!(w.is_hidden_from(2, t));
    w.facts[HORN_FOUND] = 0.0;
    works(&mut w, 40);
    assert_eq!(w.agents.horn[2], 0.0);
    w.homes.barrels[h] = 0.0;
    w.homes.door[h] = 0.0;
    put(&mut w, 2, t);
    w.begin_goal(2, RAID, t, None);
    works(&mut w, 3);
    assert_eq!(w.agents.horn[2], 1.0);
}

#[test]
fn fire_takes_the_wood_of_a_granary_and_then_it_falls_in() {
    let (mut w, _, v) = place();
    let (h, t) = has(&mut w, v, 0);
    w.lay(t, Food { amount: 50.0, ..FOOD });
    w.tiles.moist.fill(0.0);
    w.set_ablaze(t);
    assert!(w.tiles.blaze[t] > 0.0);
    for _ in 0..200 {
        w.tiles.doused[t] = 0.0;
        let acts = vec![REST; w.agents.len()];
        w.step(&acts);
        w.weather = [0, 0];
    }
    assert!(!w.homes.sound[h] && w.homes.rock[h] > 0.5 * w.loads_of(0)[1], "the stones are left");
    assert!(w.tiles.pile[t] < 25.0, "{} left", w.tiles.pile[t]);
}

#[test]
fn a_neglected_building_falls_in_and_a_mended_one_does_not() {
    let (mut w, _, v) = place();
    let (h, _) = has(&mut w, v, 3);
    w.facts[CORES_LAST] = 2.0;
    works(&mut w, DAY as usize);
    let share = w.share_up(h);
    assert!(w.homes.sound[h] && share < 0.8 && share > 0.5, "{share}");
    assert!(w.lacks_work(h));
    let t = w.homes.tile[h] as usize;
    w.begin_goal(0, RAISE, t, None);
    let mended = (0..30).map(|_| { works(&mut w, 10); w.share_up(h) }).fold(0.0, f64::max);
    assert!(mended > 0.85, "{mended}");
    works(&mut w, 2 * DAY as usize);
    assert!(!w.homes.sound[h]);
}

#[test]
fn the_planner_offers_to_raise_what_the_village_lacks() {
    let (mut w, t, v) = place();
    let h = w.storehouse(v).unwrap();
    w.homes.barrels[h] = 4.0;
    w.villages.keep[v] = 0.0;
    w.lay(t, Food { amount: 20.0, ..FOOD });
    for i in 0..3 {
        w.agents.home[i] = t as i32;
    }
    w.see_to_village(v, 1.0);
    let raises: Vec<usize> = (0..w.jobs.len()).filter(|&k| w.jobs.number[k] >= 0 && w.jobs.goal[k] == RAISE).collect();
    assert_eq!(raises.len(), 1, "the store is nearly full");
    assert_eq!(w.raises_at(w.jobs.tile[raises[0]] as usize), 0);
}

#[test]
fn a_number_in_the_table_can_be_changed_within_its_range() {
    let (mut w, _, _) = place();
    assert!(w.set_fact(HORN_REACH, 1000.0));
    assert_eq!(w.facts[HORN_REACH], 128.0);
    assert!(!w.set_fact(N_FACTS, 1.0));
}

/// What is in the buildings are goods like any other, so that whoever carries things for others finds them there.
#[test]
fn a_pit_and_a_smithy_tell_what_they_have_a_use_for() {
    let (mut w, _, v) = place();
    let (pit, p) = has(&mut w, v, 1);
    let (smithy, s) = has(&mut w, v, 2);
    assert_eq!(w.wants(Good::Wood, Spot::Home(p)), w.facts[PIT_TAKES]);
    assert_eq!(w.wants(Good::Ore, Spot::Home(s)), 2.0);
    w.store_in(pit, Good::Coal, 2.0);
    let uid = w.agents.uid[0];
    (w.agents.load[0], w.agents.rock[0]) = (0.0, false);
    assert_eq!(w.move_goods(Good::Coal, Spot::Home(p), Spot::Hands(uid), 1.0), 1.0);
    assert!(w.agents.coal[0] && w.agents.load[0] == 1.0, "a load of charcoal goes on the shoulder");
    assert_eq!(w.move_goods(Good::Coal, Spot::Hands(uid), Spot::Home(s), 1.0), 1.0);
    assert!(!w.agents.coal[0] && w.kept_in(smithy, Good::Coal) == 1.0 && w.kept_in(pit, Good::Coal) == 1.0);
    assert_eq!(w.wants(Good::Coal, Spot::Home(s)), 0.0, "that is enough for two loads of ore");
    // Put down in the open it lies there, and somebody can take it up again.
    put(&mut w, 0, p + 3);
    assert_eq!(w.move_goods(Good::Coal, Spot::Home(p), Spot::Hands(uid), 1.0), 1.0);
    w.put_down(0);
    assert_eq!(w.amount(Good::Coal, w.spot_on(p + 3)), 1.0);
}

#[test]
fn iron_from_the_mine_goes_to_the_smithy_and_a_smith_fetches_it() {
    for on in [true, false] {
        let (mut w, old, v) = place();
        let (smithy, s) = has(&mut w, v, 2);
        has(&mut w, v, 1);
        (w.ironwork, w.map.vein) = (on, vec![-1; w.map.vein.len()]);
        w.below.doors.clear();
        w.store_in(smithy, Good::Coal, 1.0);
        w.agents.iron.fill(0.0);
        assert!(!w.has_iron_near(v) && !w.could_smith(1, s, true), "there is none yet");
        w.lay_ore(IRONSTONE, old, 1.0, Whose::Nobody);
        assert!(w.has_iron_near(v) && w.iron_of(v) == Some(old));
        assert_eq!(w.could_smith(1, s, true), on);
        w.agents.tool[1] = 1.0;
        w.begin_goal(1, SMITH, s, None);
        let all = works(&mut w, 600);
        assert_eq!(all.contains(&Kind::Forged), on);
        assert_eq!(w.agents.iron[1] >= RICH_EDGE, on);
        assert_eq!(w.ore_at(IRONSTONE, old) < 0.5, on);
    }
}

#[test]
fn a_mine_brings_ironworks_with_it_where_there_is_iron() {
    for (on, iron, mine) in [(true, true, true), (true, false, true), (true, true, false), (false, true, true)] {
        let (mut w, old, v) = place();
        (w.has_planners, w.locks, w.ironwork) = (true, true, on);
        w.map.vein.fill(-1);
        w.below.doors.clear();
        if iron {
            w.lay_ore(IRONSTONE, old, 1.0, Whose::Nobody);
        }
        (w.villages.ways[v], w.villages.chose[v]) = ((mine as u32) << MINE_WAY, 9);
        w.iron_comes_with_a_mine(v);
        assert_eq!(w.has_way(v, IRON_WAY), on && iron && mine);
        assert_eq!(w.villages.chose[v], 9, "nobody has to give up a choice for it");
    }
}

#[test]
fn whoever_is_called_to_the_smithy_sees_it_through() {
    let (mut w, _, v) = place();
    let (_, s) = has(&mut w, v, 2);
    w.begin_goal(1, SMITH, s, None);
    assert!(!w.is_on_duty(1), "its own idea");
    w.agents.called_for[1] = IRON_WAY as i8;
    assert!(w.is_on_duty(1));
    w.begin_goal(1, TEND, s, None);
    assert!(!w.is_on_duty(1));
    w.begin_goal(1, RAISE, s, None);
    assert!(w.is_on_duty(1));
    w.ironwork = false;
    assert!(!w.is_on_duty(1));
}

#[test]
fn iron_from_a_mine_becomes_tools_only_in_a_smithy() {
    for only in [true, false] {
        let (mut w, t, v) = place();
        w.smithy_only = only;
        let n = t + 3;
        let begin = |w: &mut World, lode: u8| {
            w.tiles.fire[n] = 200;
            let a = &mut w.agents;
            (a.load[0], a.rock[0], a.ore[0], a.lode[0], a.cut[0], a.iron[0], a.tool[0]) = (1.0, true, true, lode, 0.0, 0.0, 1.0);
            put(w, 0, n);
        };
        w.fires.push(n as u32);
        begin(&mut w, IRONSTONE);
        assert_eq!((w.needs_smithy(0), w.can_smelt(0, n)), (only, !only));
        assert_eq!(w.smelt(0, n) > 0.0, !only, "no open fire is hot enough");
        // What lies in the grass and copper still do in any fire.
        for lode in [0, COPPER] {
            begin(&mut w, lode);
            assert!(!w.needs_smithy(0) && w.can_smelt(0, n));
        }
        // In the smithy it works, and when enough waits there nobody digs for more.
        let (smithy, s) = has(&mut w, v, 2);
        w.store_in(smithy, Good::Coal, 1.0);
        begin(&mut w, IRONSTONE);
        put(&mut w, 0, s);
        assert!(w.can_smelt(0, s));
        assert!(!w.has_iron_enough(v));
        w.lay_ore(IRONSTONE, t, IRON_WAITS, Whose::Nobody);
        assert_eq!(w.has_iron_enough(v), only);
    }
}

#[test]
fn without_a_smithy_iron_from_a_mine_waits_at_the_store() {
    let (mut w, t, _) = place();
    put(&mut w, 1, t + 4);
    let a = &mut w.agents;
    (a.load[1], a.rock[1], a.ore[1], a.lode[1]) = (1.0, true, true, IRONSTONE);
    w.begin_goal(1, MINE, t + 4, None);
    works(&mut w, 120);
    assert!(w.agents.load[1] <= 0.0 && w.ore_at(IRONSTONE, t) >= 0.5, "{} {}", w.agents.load[1], w.ore_at(IRONSTONE, t));
}
