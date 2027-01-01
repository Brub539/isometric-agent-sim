//! Caves and mines: how the ground is made, what digging takes and what it does to those who dig.

use std::sync::Arc;

use isosim_engine::goals::Do;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::below::SHUT_IN;
use isosim_engine::world::owners::Whose;
use isosim_engine::world::Kind;

fn island(seed: u64) -> World {
    let mut w = World::new(Settings { w: 96, h: 96, founders: 60, parts: EVERY_PART }, seed);
    w.know_mines();
    w
}

/// A grown miner with a good pickaxe and a light at some seam of this kind, on the first island that has one, and nobody
/// else.
fn miner(kind: u8, class: usize) -> (World, usize) {
    for seed in 0..30 {
        let mut w = island(seed);
        let finds = |d: &isosim_engine::world::below::ways::Door| d.finds[class][(kind - FIRST_LODE) as usize];
        let door = w.below.doors.iter().filter(|d| finds(d).cell >= 0 && w.map.isle[d.tile as usize] >= 0).min_by_key(|d| finds(d).ticks);
        let Some((tile, cell)) = door.map(|d| (d.tile as usize, finds(d).cell)) else { continue };
        w.agents.energy.fill(0.0);
        w.animals.food.fill(0.0);
        w.agents.clear(0);
        let a = &mut w.agents;
        (a.house[0], a.line[0]) = (0, 0);
        (a.age[0], a.uid[0], a.mass[0], a.genes[0]) = (25 * LIFE_YEAR, 7, 1.0, [0.5; N_GENES]);
        w.resize(0);
        let a = &mut w.agents;
        (a.energy[0], a.water[0], a.tool[0], a.pick[0], a.torch[0]) = (a.cap[0], WATER_FULL, 1.0, 1.0, 9e9);
        (a.x[0], a.y[0]) = w.map.grid.centre(tile);
        a.pick_of[0] = class as f64;
        w.look_around();
        w.begin_goal(0, MINE, tile, None);
        w.agents.seam[0] = cell;
        return (w, tile);
    }
    panic!("no such seam");
}

fn keep_well(w: &mut World) {
    let a = &mut w.agents;
    (a.energy[0], a.water[0], a.core[0], a.tired[0], a.hurt[0], a.asleep[0]) = (a.cap[0], WATER_FULL, BODY_TEMPERATURE, 0.0, 0.0, 0);
}

/// Does what comes next until `enough`, or the goal has ended. Says how many ticks that took.
fn work(w: &mut World, ticks: i32, enough: impl Fn(&World) -> bool) -> Option<i32> {
    for t in 0..ticks {
        if enough(w) {
            return Some(t);
        }
        keep_well(w);
        let act = match w.pursue(0) {
            Do::Act(act) => act,
            _ => return enough(w).then_some(t),
        };
        let mut acts = vec![REST; w.agents.len()];
        acts[0] = act;
        w.step(&acts);
    }
    None
}

#[test]
fn caves_have_entrances_and_every_hollow_leads_out() {
    for seed in 0..6 {
        let w = island(seed);
        let b = &w.below;
        assert!(b.mouths.len() >= 5, "{} entrances", b.mouths.len());
        for m in &b.mouths {
            assert!(w.map.kind[m.tile as usize] > FRESH);
            assert!(b.hollow(&w.map, m.cell as usize));
        }
        let shut = b.hollows.iter().filter(|&&c| b.water[c as usize] == 0 && b.out[c as usize] == SHUT_IN).count();
        assert!(shut * 10 < b.hollows.len(), "{shut} of {} are shut in", b.hollows.len());
        for lode in &LODES {
            assert!(b.rock.contains(&lode.what), "no {} on island {seed}", lode.name);
        }
    }
}

#[test]
fn ore_lies_as_deep_as_it_should() {
    let w = island(3);
    for (c, &rock) in w.below.rock.iter().enumerate() {
        if rock >= FIRST_LODE {
            assert!(w.below.depth(&w.map, c) >= 2);
            assert!(w.below.left[c] > 0);
        }
    }
}

#[test]
fn a_miner_brings_out_a_load() {
    let (mut w, _) = miner(COAL, 0);
    let took = work(&mut w, 2500, |w| w.agents.lode[0] == COAL && w.agents.below[0] < 0);
    assert!(took.is_some_and(|t| t > 20), "{took:?}");
    assert_eq!(w.below.won[(COAL - FIRST_LODE) as usize] as f64, w.agents.load[0] + w.lots.iter().filter(|l| l.good == Good::Coal).map(|l| l.amount).sum::<f64>());
    assert_eq!(w.below.inside, 0);
}

#[test]
fn stone_does_not_break_granite_but_iron_does() {
    let (mut w, _) = miner(COAL, 0);
    work(&mut w, 2000, |w| w.agents.below[0] >= 0 && w.agents.last_action[0] == CUT);
    let c = w.agents.face[0] as usize;
    std::sync::Arc::make_mut(&mut w.below.rock)[c] = GRANITE;
    std::sync::Arc::make_mut(&mut w.below.left)[c] = 0;
    let mut digs = |grade: f64| {
        (w.agents.pick[0], w.agents.pick_of[0]) = (1.0, grade);
        let mut acts = vec![REST; w.agents.len()];
        acts[0] = CUT;
        for _ in 0..150 {
            keep_well(&mut w);
            w.step(&acts);
        }
        w.below.rock[c] == HOLLOW
    };
    assert!(!digs(0.0));
    assert!(digs(1.0));
}

#[test]
fn a_better_head_is_faster() {
    let time = |grade: f64| {
        let (mut w, _) = miner(COAL, 0);
        w.agents.pick_of[0] = grade;
        work(&mut w, 3000, |w| w.agents.lode[0] == COAL).unwrap()
    };
    assert!(time(1.0) < time(0.0));
}

#[test]
fn the_dark_and_foul_air_take_their_toll() {
    let (mut w, _) = miner(COAL, 0);
    work(&mut w, 2000, |w| w.agents.below[0] >= 0);
    let c = w.agents.below[0] as usize;
    assert_eq!(w.air_in(c), 1.0);
    std::sync::Arc::make_mut(&mut w.below.out)[c] = 60;
    assert!(w.air_in(c) < 0.5);
    std::sync::Arc::make_mut(&mut w.below.out)[c] = SHUT_IN;
    w.agents.hurt[0] = 0.0;
    let acts = vec![REST; w.agents.len()];
    for _ in 0..400 {
        w.agents.energy[0] = w.agents.cap[0];
        w.step(&acts);
        if w.agents.energy[0] <= 0.0 {
            break;
        }
    }
    assert_eq!(w.agents.died[0], IN_THE_MINE);
    assert_eq!(w.below.inside, 0);
}

#[test]
fn roofs_come_down_where_nothing_holds_them() {
    let falls = |held: bool| {
        (0..12)
            .filter(|&seed| {
                let mut w = island(3);
                w.rng = isosim_engine::rng::Rng::from_seed(seed);
                w.agents.energy.fill(0.0);
                w.animals.food.fill(0.0);
                let c = *w.below.hollows.iter().find(|&&c| w.is_weak(c as usize) && w.below.water[c as usize] == 0).unwrap() as usize;
                std::sync::Arc::make_mut(&mut w.below.done)[c] = DUG_OUT | if held { PROPPED } else { 0 };
                w.below.dug = 1;
                let acts = vec![REST; w.agents.len()];
                (0..4 * DAY).any(|_| {
                    w.step(&acts);
                    w.events.iter().any(|e| e.kind == Kind::CavedIn)
                })
            })
            .count()
    };
    let (bare, held) = (falls(false), falls(true));
    assert!(bare >= 4, "{bare} of 12 fell");
    assert!(held < bare / 2, "{held} with props, {bare} without");
}

#[test]
fn nobody_digs_under_the_footings_of_a_home() {
    let mut w = island(3);
    let t = *w.map.land.iter().find(|&&t| w.map.level[t as usize] >= 4 && w.tiles.home[t as usize] < 0).unwrap() as usize;
    let c = w.below.cell(t, w.map.level[t] as i32 - 2).unwrap();
    let before = w.may_dig(c);
    w.tiles.home[t] = 0;
    assert!(!w.may_dig(c));
    let deeper = w.below.cell(t, w.map.level[t] as i32 - 4).unwrap();
    assert!(w.may_dig(deeper) || !before);
}

#[test]
fn rails_let_a_cart_take_more_than_a_back() {
    let (mut w, _) = miner(COAL, 0);
    work(&mut w, 2500, |w| w.agents.lode[0] == COAL).unwrap();
    let c = w.agents.below[0] as usize;
    let alone = w.rails_out(c);
    for &h in &w.below.hollows.clone() {
        std::sync::Arc::make_mut(&mut w.below.done)[h as usize] |= RAILS;
    }
    assert!(w.rails_out(c));
    assert!(!alone || w.below.out[c] == 0);
}

#[test]
fn deep_iron_and_coal_make_steel() {
    let mut w = island(3);
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    let t = w.tile(i);
    let edge = |w: &mut World, lode: u8, coal: bool| {
        w.weather = [0, 0];
        if w.agents.home[i] < 0 {
            w.agents.load[i] = 1.0;
            w.build(i, t);
        }
        if let Some(h) = w.home_on(t) {
            let at = w.homes.tile[h] as usize;
            w.take_ore(COAL, at, 9.0);
            w.lay_ore(COAL, at, if coal { 1.0 } else { 0.0 }, Whose::Nobody);
        } else {
            return None;
        }
        (w.tiles.fire[t], w.agents.tool[i], w.agents.iron[i]) = (FUEL_FULL, 1.0, 0.0);
        w.agents.practice[i] = [1.0; TRADES];
        for _ in 0..200 {
            let a = &mut w.agents;
            if a.iron[i] > 0.0 {
                break;
            }
            if a.load[i] < 1.0 {
                (a.load[i], a.cut[i]) = (1.0, 0.0);
            }
            (a.rock[i], a.ore[i], a.lode[i], a.earth[i]) = (true, true, lode, false);
            w.tiles.fire[t] = FUEL_FULL;
            w.smelt(i, t);
        }
        Some(w.agents.iron[i])
    };
    let copper = edge(&mut w, COPPER, false).unwrap();
    let iron = edge(&mut w, IRONSTONE, false).unwrap();
    let steel = edge(&mut w, IRONSTONE, true).unwrap();
    assert!(copper < iron && iron < steel, "{copper} {iron} {steel}");
}

#[test]
fn without_the_switch_nothing_is_there() {
    let w = World::new(Settings { w: 64, h: 64, founders: 20, parts: EVERY_PART }, 5);
    let mut bare = w.clone();
    bare.below = Default::default();
    let acts = vec![REST; bare.agents.len()];
    for _ in 0..50 {
        bare.step(&acts);
    }
    assert!(bare.below.doors.is_empty());
}

#[test]
fn caves_and_old_mines_have_rooms_to_lay_something_in() {
    let mut found = 0;
    for seed in 0..6 {
        let mut w = island(seed);
        w.know_mines();
        let door = w.below.doors.iter().find(|d| d.open).map(|d| d.tile as usize).unwrap();
        let Some((tile, room, _)) = w.room_near(door, 60, |_| true) else { continue };
        found += 1;
        assert!(w.below.doors.iter().any(|d| d.open && d.tile as usize == tile));
        assert!(w.is_a_room(room) && w.below.water[room] == 0);
        // One that is taken is passed over, and one that is dug further is a passage.
        assert_ne!(w.room_near(door, 60, |c| c != room).map(|r| r.1), Some(room));
        let mut next = None;
        w.below.around(room, |d, rise| if rise == 0 && !w.below.hollow(&w.map, d) && w.may_dig(d) { next = Some(d) });
        if let Some(d) = next {
            w.open_up(d);
            assert!(!w.is_a_room(room));
        }
    }
    assert!(found >= 3, "rooms on {found} islands of 6");
}

#[test]
fn land_that_sinks_opens_a_cave_and_land_that_rises_leaves_rock_behind() {
    let mut w = island(1);
    // A hollow close under the grass, away from any home.
    let found = w.below.hollows.iter().map(|&c| (c, w.below.place(c as usize))).find(|&(_, (t, z))| {
        w.map.level[t] as i32 - z == 2 && z >= 1 && w.tiles.home[t] < 0 && w.map.kind[t] > FRESH
    });
    let (c, (t, z)) = found.expect("one lies there");
    let i = 0;
    (w.agents.below[i], w.below.inside) = (c as i32, w.below.inside + 1);
    while w.map.level[t] as i32 > z {
        let was = w.map.level[t];
        (0..2 * EARTH_LEVEL).for_each(|_| w.heap_up(t, -1));
        assert!(w.map.level[t] < was);
    }
    assert_eq!(w.agents.below[i], -1, "it stands in the open now");
    (0..4 * EARTH_LEVEL).for_each(|_| w.heap_up(t, 1));
    for up in z + 1..w.map.level[t] as i32 {
        let Some(d) = w.below.cell(t, up) else { continue };
        assert!(w.below.rock[d] != HOLLOW || w.below.hollows.contains(&(d as u32)));
    }
}

#[test]
fn a_place_to_dig_may_be_buried_higher_than_any_hill() {
    let mut w = island(1);
    let t = w.below.prospects[0] as usize;
    while w.map.level[t] as i32 <= LEVELS + 1 {
        w.heap_up(t, 1);
    }
    // The ways in are listed anew when the land over a hollow moves.
    let over = w.below.hollows[0] as usize % w.below.tiles();
    (0..2 * EARTH_LEVEL).for_each(|_| w.heap_up(over, 1));
    assert!(w.below.doors.iter().all(|d| d.tile != t as u32), "nobody is sent to dig there");
    // And a tunnel in the topmost storey has nothing over it that could come down.
    let c = w.below.cell(t, LEVELS - 1).unwrap();
    Arc::make_mut(&mut w.below.rock)[c] = HOLLOW;
    Arc::make_mut(&mut w.below.done)[c] = DUG_OUT;
    w.below.dug = 1;
    w.below.hollows.push(c as u32);
    assert!(!w.is_weak(c));
    (0..2 * SOIL_EVERY).for_each(|_| w.step(&vec![REST; w.agents.len()]));
    assert_eq!(w.below.rock[c], HOLLOW);
}

#[test]
fn a_village_calls_nobody_to_the_mine_who_was_told_to_do_something_else() {
    let (mut some, mut told) = (0, 0);
    for seed in 0..6 {
        let mut w = World::new(Settings { w: 80, h: 80, founders: 80, parts: EVERY_PART }, 15_000 + seed);
        w.begin_lived_in(YEAR / 4, YEAR / 4 + 1);
        while w.light() < 0.5 {
            w.tick += 20;
        }
        w.know_mines();
        for i in 0..w.agents.len() {
            (w.agents.energy[i], w.agents.water[i], w.agents.asleep[i]) = (w.agents.cap[i], WATER_FULL, 0);
            (w.agents.tired[i], w.agents.load[i], w.agents.job[i]) = (0.0, 0.0, -1);
        }
        if w.villages.len() == 0 {
            w.ask(7, 0);
        }
        let sent = |mut w: World| {
            (0..w.villages.len()).filter(|&v| w.villages.number[v] >= 0).collect::<Vec<_>>().into_iter().for_each(|v| w.send_miners(v));
            w.agents.sent.iter().filter(|&&s| s).count()
        };
        some += sent(w.clone());
        for i in 0..w.agents.len() {
            let t = w.tile(i);
            w.order(i, TOOL, t, None);
        }
        told += sent(w);
    }
    assert!(some > 0 && told == 0, "{some} {told}");
}

#[test]
fn whoever_helps_a_miner_goes_for_the_same_ore() {
    let mut w = World::new(Settings { w: 80, h: 80, founders: 80, parts: EVERY_PART }, 15_002);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + 1);
    w.know_mines();
    let grown: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT && w.agents.energy[i] > 0.0).collect();
    for &i in &grown {
        (w.agents.asleep[i], w.agents.pick[i], w.agents.children[i], w.agents.helps[i]) = (0, 1.0, 0, -1);
    }
    let (i, j) = (grown[0], grown[1]);
    let (at, seam) = w.below.doors.iter().find_map(|d| d.finds.iter().flatten().find(|f| f.cell >= 0).map(|f| (d.tile as usize, f.cell))).unwrap();
    w.order(j, MINE, at, None);
    w.agents.seam[j] = seam;
    w.join_in(i, j);
    assert_eq!((w.agents.goal[i], w.agents.goal_at[i], w.agents.seam[i]), (MINE, at as i32, seam));
    // A load that lies at the entrance is fetched by one.
    w.order(i, IDLE, at, None);
    w.agents.seam[j] = -2;
    assert!(!w.may_join(i, j));
}
