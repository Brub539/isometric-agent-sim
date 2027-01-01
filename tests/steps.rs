//! Blocks of ground: every tile lies flat, what is built stands level, and a step is walked, climbed, taken with a
//! ladder or fallen down according to its height.

use isosim_engine::goals::Do;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::{Step, Who};

const CALM: u32 = EVERY_PART & !WEATHER;

fn island(seed: u64, size: usize, founders: usize) -> World {
    World::new(Settings { w: size, h: size, founders, parts: CALM }, seed)
}

fn at(w: &World, t: usize, dx: i32, dy: i32) -> usize {
    let (x, y) = w.map.grid.place(t);
    w.map.grid.tile(x + dx, y + dy).unwrap()
}

fn sides(w: &World, t: usize) -> Vec<usize> {
    let mut all = vec![];
    w.map.grid.sides(t, |n| all.push(n));
    all
}

/// Level grass, seven by seven and four levels up, with one grown person in the middle, well and with free hands, and nobody else.
fn meadow() -> (World, usize) {
    for seed in 0..200 {
        let mut w = island(seed, 64, 8);
        let flat = |t: usize| {
            let (x, y) = w.map.grid.place(t);
            (-3..=3).all(|dy| {
                (-3..=3).all(|dx| {
                    w.map.grid.tile(x + dx, y + dy).is_some_and(|n| {
                        matches!(w.map.kind[n], GRASS | MARSH)
                            && (w.map.level[n] - w.map.level[t]).abs() <= 1
                            && w.map.mines[n] == 0
                            && w.home_on(n).is_none()
                    })
                })
            })
        };
        let Some(t) = (0..w.map.kind.len()).find(|&t| flat(t)) else { continue };
        for (dx, dy) in (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy))) {
            let n = at(&w, t, dx, dy);
            let up = 4 - w.map.level[n] as i32;
            raise(&mut w, n, up);
        }
        for i in 1..w.agents.len() {
            w.agents.energy[i] = 0.0;
        }
        let a = &mut w.agents;
        (a.age[0], a.energy[0], a.water[0], a.mass[0]) = (25 * LIFE_YEAR, a.cap[0], WATER_FULL, 1.0);
        (a.held[0], a.held_look[0], a.load[0], a.pail[0], a.hurt[0]) = (0.0, -1, 0.0, 0.0, 0.0);
        (a.x[0], a.y[0]) = w.map.grid.centre(t);
        w.animals.food.fill(0.0);
        w.look_around();
        return (w, t);
    }
    panic!("no meadow")
}

/// Raises tile t by so many levels, as if it had always been so, or lowers it.
fn raise(w: &mut World, t: usize, levels: i32) {
    let odd = w.map.dug[t] % 2;
    for _ in 0..levels.abs() {
        w.map.dug[t] = odd;
        w.heap_up(t, 2 * levels.signum() as i8);
    }
    w.map.dug[t] = odd;
}

fn acts(w: &World, first: u8) -> Vec<u8> {
    let mut all = vec![REST; w.agents.len()];
    all[0] = first;
    all
}

/// Which way a step leads from tile t to the one beside it.
fn towards(w: &World, t: usize, to: usize) -> u8 {
    (1..AROUND).find(|&a| at(w, t, STEP_X[a], STEP_Y[a]) == to).unwrap() as u8
}

/// Walks on in one direction until it stands on tile `to`, and tells how many ticks that took.
fn goes(w: &mut World, to: usize, most: usize) -> Option<usize> {
    let act = towards(w, w.ground(0), to);
    for ticks in 0..most {
        if w.ground(0) == to {
            return Some(ticks);
        }
        (w.agents.energy[0], w.agents.water[0]) = (w.agents.cap[0], WATER_FULL);
        let all = acts(w, act);
        w.step(&all);
    }
    None
}

#[test]
fn small_steps_are_walked_middle_ones_climbed_and_tall_ones_shut() {
    let (mut w, t) = meadow();
    let (up, me) = (at(&w, t, 1, 0), Who::Person(0));
    raise(&mut w, up, 1);
    assert_eq!((w.step_into(t, up, me), w.step_into(up, t, me)), (Step::Open, Step::Open));
    raise(&mut w, up, 1);
    let (Step::Climb(there), Step::Climb(back)) = (w.step_into(t, up, me), w.step_into(up, t, me)) else {
        panic!("two levels are climbed")
    };
    assert!(there > back && back > 0.0, "up takes {there}, down {back}");
    let ticks = goes(&mut w, up, 400).unwrap();
    assert!((20..200).contains(&ticks), "{ticks} ticks up two levels");
    raise(&mut w, up, 1);
    assert_eq!(w.step_into(t, up, me), Step::Shut);
    assert_eq!(w.step_into(up, t, me), Step::Drop(3.0));
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    assert_eq!(goes(&mut w, up, 400), None, "nobody climbs three levels with bare hands");
    raise(&mut w, up, 2);
    assert_eq!(w.step_into(up, t, me), Step::Shut, "nobody jumps down five");
}

#[test]
fn a_ladder_leads_up_and_down_a_tall_step_and_goes_when_the_ground_moves_or_it_wears_out() {
    let (mut w, t) = meadow();
    let (up, me) = (at(&w, t, 1, 0), Who::Person(0));
    raise(&mut w, up, 3);
    let place = (0..4).map(|k| 4 * t + k).find(|&k| w.ends_of(k) == Some((t, up))).unwrap();
    assert!(w.takes_ladder(place));
    w.set_ladder(place);
    assert!(!w.takes_ladder(place), "one is enough");
    for (from, to) in [(t, up), (up, t)] {
        assert!(matches!(w.step_into(from, to, me), Step::Climb(ticks) if ticks < 25.0));
        assert!(goes(&mut w, to, 60).is_some());
    }
    assert_eq!(w.agents.hurt[0], 0.0);
    let mut worn = w.map.rungs.clone();
    raise(&mut w, up, 2);
    assert!(w.ladders.is_empty() && w.map.rungs.iter().all(|&r| r == 0), "too short now");
    raise(&mut w, up, -2);
    w.set_ladder(place);
    assert_eq!(worn, w.map.rungs);
    w.agents.energy[0] = 0.0;
    for _ in 0..(1.2 * LADDER_LASTS) as usize {
        let all = acts(&w, REST);
        w.step(&all);
        if w.ladders.is_empty() {
            break;
        }
    }
    worn.fill(0);
    assert_eq!(worn, w.map.rungs);
    assert_eq!(w.step_into(t, up, me), Step::Shut);
}

#[test]
fn a_fall_hurts_more_from_higher_up_and_less_into_water() {
    let (mut w, t) = meadow();
    let harm: Vec<f64> = (1..=8).map(|h| w.harm_of_fall(0, h as f64)).collect();
    assert_eq!(harm[0], 0.0);
    assert!(harm.windows(2).all(|h| h[1] > h[0]));
    assert!(harm[2] > 0.1 && harm[3] < 1.0 && harm[7] > 1.0, "{harm:?}");
    let up = at(&w, t, 1, 0);
    raise(&mut w, up, 3);
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(up);
    goes(&mut w, t, 20).unwrap();
    let again = w.harm_of_fall(0, 3.0);
    assert!((w.agents.hurt[0] - again).abs() < 0.02, "{} and {again}", w.agents.hurt[0]);
    assert_eq!(w.agents.fell[0], 3.0);
    let pool = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == FRESH && w.tiles.wet[t]).unwrap();
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(pool);
    assert_eq!(w.harm_of_fall(0, 4.0), 0.0);
    assert!(w.harm_of_fall(0, 7.0) < harm[6] / 2.0);
}

#[test]
fn the_way_leads_round_a_cliff_rather_than_down_it() {
    let (mut w, t) = meadow();
    // A cliff of three levels with a ramp at its far end.
    for dx in -3..=0 {
        for dy in -3..=0 {
            let high = at(&w, t, dx, dy);
            raise(&mut w, high, if dx == -3 { 1 + (dy + 3) / 2 } else { 3 });
        }
    }
    let (top, foot) = (t, at(&w, t, 1, 0));
    assert_eq!(w.step_into(top, foot, Who::Person(0)), Step::Drop(3.0));
    let act = w.step_towards(0, foot).unwrap() as usize;
    assert!(act < AROUND && at(&w, t, STEP_X[act], STEP_Y[act]) != foot, "jumps though it could walk");
}

#[test]
fn nobody_can_be_dug_or_walled_in() {
    let (mut w, t) = meadow();
    // Two tiles that somebody digs in turn, as deep as may be.
    let pair = [t, at(&w, t, 1, 0)];
    for k in 0..40 {
        w.agents.load[0] = 0.0;
        (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(pair[k % 2]);
        for _ in 0..40 {
            if w.agents.load[0] >= 1.0 {
                break;
            }
            w.dig(0, pair[k % 2]);
        }
    }
    let rim = at(&w, t, 0, 1);
    let deep = pair.map(|p| w.map.height(rim) - w.map.height(p));
    let first = deep[0].min(deep[1]);
    assert!((1.0..=CLIMBED).contains(&first) && deep[0].max(deep[1]) - first <= CLIMBED, "a pit of {deep:?} levels");
    // And a ring of earth and stones, raised by whoever watches.
    let (mut w, t) = meadow();
    for _ in 0..4 {
        for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
            let n = at(&w, t, dx, dy);
            w.shape_by_hand(((dx + dy) & 1) as usize * 2, n);
        }
    }
    let out = (1..AROUND).any(|a| w.step_into(t, at(&w, t, STEP_X[a], STEP_Y[a]), Who::Person(0)) != Step::Shut);
    assert!(out, "shut in");
}

/// From every tile that people can live on, somebody without tools gets to most of the land and back.
#[test]
fn no_part_of_a_fresh_island_is_a_trap() {
    for seed in 0..12 {
        let w = island(seed, 96, 0);
        let n = w.map.kind.len();
        // Backwards from the largest walkable land: who gets there without jumping?
        let reach = |start: usize| {
            let mut seen = vec![false; n];
            let mut open = vec![start];
            seen[start] = true;
            while let Some(t) = open.pop() {
                let (x, y) = w.map.grid.place(t);
                for a in 1..AROUND {
                    let Some(m) = w.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
                    if !seen[m] && w.map.kind[m] != SEA && matches!(w.map.step(m, t), Step::Open | Step::Climb(_)) {
                        seen[m] = true;
                        open.push(m);
                    }
                }
            }
            seen
        };
        let most = (0..20).map(|k| w.map.land[k * 7919 % w.map.land.len()] as usize).map(reach);
        let most = most.max_by_key(|s| s.iter().filter(|&&s| s).count()).unwrap();
        for &t in &w.map.land {
            let t = t as usize;
            let own_isle = !most[t] && {
                let own = reach(t);
                own.iter().filter(|&&s| s).count() >= ROOM_ENOUGH || (0..n).any(|m| own[m] && sides(&w, m).iter().any(|&s| w.map.kind[s] == SEA))
            };
            assert!(most[t] || own_isle, "island {seed}: no way off tile {t}");
        }
    }
}

#[test]
fn animals_neither_climb_nor_jump_but_a_hunter_leaps_what_stops_people() {
    let (mut w, t) = meadow();
    let up = at(&w, t, 1, 0);
    let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
    raise(&mut w, up, 1);
    assert_eq!(w.step_into(t, up, Who::Animal(a)), Step::Open);
    raise(&mut w, up, 1);
    assert_eq!((w.step_into(t, up, Who::Animal(a)), w.step_into(up, t, Who::Animal(a))), (Step::Shut, Step::Shut));
    w.animals.kind[a] = HUNTER;
    assert_eq!((w.step_into(t, up, Who::Animal(a)), w.step_into(up, t, Who::Animal(a))), (Step::Open, Step::Open));
    raise(&mut w, up, 2);
    assert_eq!(w.step_into(t, up, Who::Animal(a)), Step::Shut);
}

/// Whatever stands on several squares stands on one height, and so do fields that people laid out.
#[test]
fn buildings_and_fields_lie_level_and_nobody_digs_under_them() {
    for seed in 0..4 {
        let mut w = island(40 + seed, 96, 40);
        w.begin_lived_in(YEAR / 4, YEAR / 2);
        for h in 0..w.homes.len() {
            if w.homes.strength[h] <= 0.0 || w.homes.what[h] as usize == A_CENTER {
                continue; // each of its bays lies level by itself
            }
            let squares: Vec<usize> = w.tiles_of(w.plot_of(h)).collect();
            assert!(squares.iter().all(|&s| w.map.lies(s) == w.map.lies(squares[0])), "home {h} stands aslant");
            for s in squares {
                assert!(!(0..3).any(|what| w.shape_by_hand(what, s)), "the ground moved under home {h}");
            }
        }
    }
    let (mut w, t) = meadow();
    w.on_plan = false;
    let plot = w.plot_around(A_FIELD, t, 0);
    w.put_up(A_FIELD, plot).unwrap();
    for s in w.tiles_of(plot).collect::<Vec<_>>() {
        assert!(w.is_field(s) && !w.shape_by_hand(1, s) && !w.shape_by_hand(2, s), "a field dug up");
    }
}

#[test]
fn whoever_makes_a_house_levels_the_ground_for_it_first() {
    let (mut w, t) = meadow();
    w.put_up(A_HUT, w.plot_around(A_HUT, t, 0)).unwrap();
    let h = w.home_on(t).unwrap();
    assert_eq!(w.house_plan(h).map(|p| p.1), Some(0));
    // A load too much here and one too few there, all around but for the hut and the ground before its door.
    let before: Vec<usize> = w.plot_of(h).front().filter_map(|(x, y)| w.map.grid.tile(x, y)).collect();
    for (k, a) in (1..AROUND).enumerate() {
        let n = at(&w, t, STEP_X[a], STEP_Y[a]);
        if !before.contains(&n) {
            w.heap_up(n, if k % 2 == 0 { 1 } else { -1 });
        }
    }
    let (plot, loads) = w.house_plan(h).expect("room for a house");
    assert!((1..=LEVELS_HOUSE).contains(&loads) && w.must_level(h));
    let off = |w: &World| -> i32 { w.tiles_of(plot).map(|s| (w.map.lies(s) - w.map.lies(t)).abs()).sum() };
    assert_eq!(off(&w), loads);
    w.agents.home[0] = t as i32;
    (w.homes.owner[h], w.homes.family[h]) = (w.agents.uid[0], w.agents.line[0]);
    (w.agents.goal[0], w.agents.goal_at[0], w.agents.goal_had[0]) = (SETTLE, t as i32, w.homes.strength[h]);
    for _ in 0..3000 {
        (w.agents.energy[0], w.agents.water[0], w.agents.tired[0]) = (w.agents.cap[0], WATER_FULL, 0.0);
        let act = match w.pursue(0) {
            isosim_engine::goals::Do::Act(act) => act,
            _ => REST,
        };
        let all = acts(&w, act);
        w.step(&all);
        w.agents.goal[0] = SETTLE;
        w.agents.goal_at[0] = t as i32;
        if off(&w) == 0 {
            break;
        }
    }
    assert_eq!(off(&w), 0, "still uneven");
}

/// Water never runs up, never stands above the dry land beside it for long, and lies level where it stands.
#[test]
fn water_runs_down_the_steps_and_lies_level() {
    for seed in 0..12 {
        let w = island(seed, 96, 0);
        let m = &w.map;
        for t in (0..m.kind.len()).filter(|&t| m.kind[t] == FRESH) {
            let (fx, fy) = (m.flowx[t] as i32, m.flowy[t] as i32);
            if (fx, fy) != (0, 0) {
                let down = at(&w, t, fx, fy);
                assert!(m.level[down] <= m.level[t], "island {seed}: the river climbs at {t}");
            } else {
                for n in sides(&w, t) {
                    let still = m.kind[n] == FRESH && m.flowx[n] == 0.0 && m.flowy[n] == 0.0;
                    assert!(!still || m.level[n] == m.level[t], "island {seed}: a lake lies aslant at {t}");
                }
            }
        }
    }
}

/// Tells person 0 to go to a tile, and says how many ticks that took.
fn gets_to(w: &mut World, to: usize, most: usize) -> Option<usize> {
    w.order(0, EXPLORE, to, None);
    for ticks in 0..most {
        if w.ground(0) == to {
            return Some(ticks);
        }
        let a = &mut w.agents;
        (a.energy[0], a.water[0], a.tired[0], a.hurt[0], a.core[0]) = (a.cap[0], WATER_FULL, 0.0, 0.0, BODY_TEMPERATURE);
        let Do::Act(act) = w.pursue(0) else { return None };
        let all = acts(w, act);
        w.step(&all);
    }
    None
}

#[test]
fn nobody_rocks_at_a_corner_with_a_tall_step_beside_it() {
    // A hollow two levels deep with one way in, across a corner: up to its rim and down into it from here it is one.
    let (mut w, t) = meadow();
    let there = at(&w, t, 1, 1);
    for (dx, dy) in (0..=2).flat_map(|dy| (0..=2).map(move |dx| (dx, dy))) {
        let n = at(&w, t, dx, dy);
        raise(&mut w, n, if n == t { 0 } else if n == there { -1 } else { 1 });
    }
    let (x, y) = w.map.grid.place(t);
    for k in 0..64 {
        let mut w = w.clone();
        (w.agents.x[0], w.agents.y[0]) = (x as f64 + 0.06 + 0.125 * (k % 8) as f64, y as f64 + 0.06 + 0.125 * (k / 8) as f64);
        assert!(gets_to(&mut w, there, 40).is_some(), "from place {k}");
    }
}

#[test]
fn whoever_makes_a_ladder_beside_rock_cuts_wood_for_it() {
    let mut w = World::new(Settings { w: 96, h: 96, founders: 30, parts: EVERY_PART }, 310);
    let (from, to) = (w.map.grid.tile(59, 30).unwrap(), w.map.grid.tile(55, 44).unwrap());
    w.agents.age[0] = w.agents.age[0].max(ADULT + 100);
    let (x, y) = w.map.grid.centre(from);
    for k in 0..9 {
        let mut w = w.clone();
        (w.agents.x[0], w.agents.y[0]) = (x + 0.3 * (k % 3 - 1) as f64, y + 0.3 * (k / 3 - 1) as f64);
        w.look_around();
        assert!(gets_to(&mut w, to, 600).is_some(), "from place {k}");
    }
}
