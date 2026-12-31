//! What people can do to the ground and to water, and what the ground asks of a building.

use isosim_engine::settings::*;
use isosim_engine::simulation::World;

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

fn island(seed: u64, founders: usize, without: u32) -> World {
    World::new(Settings { w: 64, h: 64, founders, parts: EVERYTHING & !without }, seed)
}

fn beside(w: &World, t: usize) -> Vec<usize> {
    let mut all = vec![];
    w.map.grid.sides(t, |n| all.push(n));
    all
}

fn runs(w: &World, t: usize) -> bool {
    w.map.kind[t] == FRESH && (w.map.flowx[t] != 0.0 || w.map.flowy[t] != 0.0)
}

/// One grown person in the middle of tile t, well and with a good tool, and nobody else.
fn alone_on(w: &mut World, t: usize) {
    for i in 0..w.agents.len() {
        w.agents.energy[i] = 0.0;
    }
    let a = &mut w.agents;
    (a.age[0], a.energy[0], a.water[0]) = (25 * LIFE_YEAR, a.cap[0], WATER_FULL);
    (a.held[0], a.held_look[0], a.load[0], a.pail[0]) = (0.0, -1, 0.0, 0.0);
    (a.x[0], a.y[0]) = w.map.grid.centre(t);
    w.animals.food.fill(0.0);
    w.look_around();
}

fn load(w: &mut World, rock: bool, earth: bool) {
    let a = &mut w.agents;
    (a.load[0], a.rock[0], a.earth[0], a.ore[0], a.cut[0]) = (1.0, rock, earth, false, 0.0);
}

/// An island with a tile of open grass, and dry ground of the same level all around it and the next.
fn meadow() -> (World, usize) {
    let found = (0..60).find_map(|seed| {
        let w = island(seed, 20, WEATHER);
        let t = open_ground(&w)?;
        Some((w, t))
    });
    found.expect("no meadow")
}

fn open_ground(w: &World) -> Option<usize> {
    let flat = |t: usize| {
        let (x, y) = w.map.grid.place(t);
        (-1..=1).all(|dy| {
            (-1..=2).all(|dx| {
                let n = w.map.grid.tile(x + dx, y + dy);
                n.is_some_and(|n| {
                    matches!(w.map.kind[n], GRASS | MARSH)
                        && w.map.level[n] == w.map.level[t]
                        && w.map.mines[n] == 0
                        && w.map.level[n] > 1
                })
            })
        })
    };
    (0..w.map.kind.len()).find(|&t| flat(t))
}

/// All water there is, in full tiles.
fn water(w: &World) -> f64 {
    w.waters.iter().sum()
}

#[test]
fn rivers_hold_their_water_through_two_years() {
    let (mut open, mut all) = (0, 0);
    for seed in 0..4 {
        let mut w = island(seed, 0, 0);
        for tick in 0..2 * YEAR {
            w.step(&[]);
            if tick % 400 == 0 {
                all += w.map.kind.iter().filter(|&&k| k == FRESH).count();
                open += (0..w.map.kind.len()).filter(|&t| w.tiles.wet[t] || w.tiles.ice[t]).count();
            }
        }
    }
    let share = open as f64 / all as f64;
    assert!(share > 0.65, "only {share:.2} of all beds hold water");
}

#[test]
fn finding_the_way_of_all_waters_again_changes_nothing_by_itself() {
    for seed in 0..5 {
        let mut w = island(seed, 0, 0);
        (0..500).for_each(|_| w.step(&[]));
        let was = (w.map.kind.clone(), w.map.level.clone(), w.map.flowx.clone(), water(&w));
        w.turn_rivers();
        assert!(was.0 == w.map.kind && was.1 == w.map.level && was.2 == w.map.flowx);
        assert!((was.3 - water(&w)).abs() < 1e-6);
    }
}

#[test]
fn a_wall_across_a_river_turns_it_and_no_water_is_lost() {
    let (mut turned, mut wet, mut beds) = (0, 0, 0);
    for seed in 0..5 {
        let w0 = island(seed, 0, WEATHER);
        let river: Vec<usize> = (0..w0.map.kind.len()).filter(|&t| runs(&w0, t)).collect();
        for &t in river.iter().step_by((river.len() / 5).max(1)) {
            let mut w = w0.clone();
            w.pile_up(t, 0.0, 4.0, false, None);
            let before = water(&w);
            w.turn_rivers();
            assert!((before - water(&w)).abs() < 1.0 + 1e-6, "{before} and {}", water(&w));
            assert_ne!(w.map.kind[t], FRESH, "there is a wall now");
            let new: Vec<usize> = (0..w.map.kind.len())
                .filter(|&n| w0.map.kind[n] != FRESH && w.map.kind[n] == FRESH)
                .collect();
            turned += !new.is_empty() as usize;
            // It takes time to fill the new bed, and then water stands there.
            (0..1500).for_each(|_| w.step(&[]));
            let still = new.iter().filter(|&&n| w.map.kind[n] == FRESH);
            still.for_each(|&n| (wet, beds) = (wet + w.tiles.wet[n] as usize, beds + 1));
        }
    }
    assert!(turned >= 15, "only {turned} turned");
    assert!(2 * wet > beds, "{wet} of {beds} filled");
}

#[test]
fn a_doorway_lets_water_through() {
    let w0 = island(1, 0, WEATHER);
    let t = (0..w0.map.kind.len()).find(|&t| runs(&w0, t)).unwrap();
    let mut w = w0.clone();
    w.pile_up(t, 0.0, 4.0, true, None);
    w.turn_rivers();
    assert!(w.map.kind == w0.map.kind);
}

#[test]
fn a_ditch_leads_water_to_dry_ground_and_wets_the_soil_beside_it() {
    let mut filled = 0;
    for seed in 0..5 {
        let mut w = island(seed, 0, WEATHER);
        let grid = w.map.grid;
        let ditch = (0..w.map.kind.len()).filter(|&t| runs(&w, t)).find_map(|t| {
            let (x, y) = grid.place(t);
            [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().find_map(|(dx, dy)| {
                let line: Vec<usize> =
                    (1..=6).filter_map(|k| grid.tile(x + k * dx, y + k * dy)).collect();
                let gentle = |&n: &usize| {
                    w.map.kind[n] > FRESH && w.map.level[n] == w.map.level[t] && w.map.level[n] > 1
                };
                (line.len() == 6 && line.iter().all(gentle)).then_some(line)
            })
        });
        let Some(ditch) = ditch else { continue };
        let end = ditch[5];
        let mut without = w.clone();
        for &n in &ditch {
            (0..2).for_each(|_| w.heap_up(n, -1));
        }
        (0..2400).for_each(|_| {
            w.step(&[]);
            without.step(&[]);
        });
        if w.tiles.wet[ditch[4]] {
            filled += 1;
            let dry = beside(&w, end).into_iter().filter(|&n| w.map.kind[n] > FRESH);
            let dry: Vec<usize> = dry.collect();
            let moist = |w: &World| dry.iter().map(|&n| w.tiles.moist[n]).sum::<f64>();
            assert!(moist(&w) >= moist(&without), "{} and {}", moist(&w), moist(&without));
        }
    }
    assert!(filled >= 2, "{filled} filled");
}

#[test]
fn digging_takes_earth_that_can_be_heaped_up_elsewhere() {
    let (mut w, t) = meadow();
    alone_on(&mut w, t);
    let (level, other) = (w.map.level[t], t + 1);
    for k in 1..=2 {
        while w.agents.load[0] < 1.0 {
            assert!(w.dig(0, t) > 0.0);
        }
        assert_eq!(w.map.dug[t], -k);
        assert!(!w.can_dig(0, t), "its hands are full");
        assert!(w.fits(0, other) && !w.can_prop(0, other));
        w.agents.aims[0] = other as i32;
        while w.agents.load[0] > 0.0 {
            assert!(w.work_near(0) > 0.0);
        }
        assert_eq!(w.map.dug[other], k);
    }
    assert_eq!((w.map.level[t], w.map.level[other]), (level - 1, level + 1));
    // Two levels apart is a cliff, for steps and for ways.
    assert!(!w.map.passable(
        (t % 64) as i32,
        (t / 64) as i32,
        (t % 64) as i32 + 1,
        (t / 64) as i32
    ));
    assert!(w.way(0, t, other).unwrap().0 > 1.5);
}

#[test]
fn nobody_digs_a_pit_that_one_cannot_get_out_of() {
    let (mut w, t) = meadow();
    alone_on(&mut w, t);
    for _ in 0..400 {
        w.agents.load[0] %= 1.0;
        w.dig(0, t);
    }
    let out = beside(&w, t).iter().any(|&n| (w.map.level[n] - w.map.level[t]).abs() <= 1);
    assert!(out && w.map.dug[t] < 0);
}

#[test]
fn each_building_needs_so_many_patches_of_firm_ground() {
    let (mut w, t) = meadow();
    assert_eq!((w.firm(t), w.carries_home(t)), (16, HOUSE));
    let sides = beside(&w, t);
    w.map.kind[sides[0]] = FRESH;
    assert_eq!((w.firm(t), w.carries_home(t)), (12, SOUND_HUT));
    w.map.kind[sides[1]] = FRESH;
    assert!(w.firm(t) < 12 && w.carries_home(t) == WINDBREAK);
    w.map.kind[sides[2]] = FRESH;
    assert!(w.firm(t) < 8 && w.carries_home(t) == 0.0);
    alone_on(&mut w, t);
    load(&mut w, false, false);
    assert!(!w.can_build(0, t));
    // Pillars make up for it.
    (0..3).for_each(|_| w.set_pillar(t));
    assert_eq!(w.carries_home(t), HOUSE);
    assert!(w.can_build(0, t));
}

#[test]
fn over_water_a_home_stands_on_four_pillars_and_nothing_else() {
    let mut w = island(1, 20, WEATHER);
    let t = (0..w.map.kind.len())
        .find(|&t| runs(&w, t) && beside(&w, t).iter().any(|&n| w.map.kind[n] > SAND))
        .unwrap();
    let bank = beside(&w, t).into_iter().find(|&n| w.map.kind[n] > SAND).unwrap();
    alone_on(&mut w, bank);
    w.agents.aims[0] = t as i32;
    for k in 0..4 {
        assert!(!w.can_build(0, t), "{k} pillars");
        load(&mut w, k % 2 == 0, false);
        while w.agents.load[0] > 0.0 {
            assert!(w.prop_near(0) > 0.0);
        }
    }
    assert!(!w.swims(t) && w.tiles.wet[t], "water runs under it");
    assert_eq!(w.ground_at(t), ROCK);
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    while w.roof(t) < SOUND_HUT - SLIGHT {
        load(&mut w, false, false);
        assert!(w.build(0, t) > 0.0);
    }
    // Seeds want a bed of earth there.
    let deck = beside(&w, t).into_iter().find(|&n| w.map.kind[n] == FRESH).unwrap_or(t);
    if deck != t {
        (0..4).for_each(|_| w.set_pillar(deck));
        assert!(!w.vacant(deck));
        load(&mut w, true, true);
        w.agents.aims[0] = deck as i32;
        while w.agents.load[0] > 0.0 {
            assert!(w.work_near(0) > 0.0);
        }
        assert!(w.vacant(deck) && w.carries_plant(deck));
    }
}

#[test]
fn water_that_rises_over_a_home_takes_it_away() {
    let (mut w, t) = meadow();
    alone_on(&mut w, t);
    while w.roof(t) < SOUND_HUT - SLIGHT {
        load(&mut w, false, false);
        assert!(w.build(0, t) > 0.0);
    }
    let mut dry = w.clone();
    (w.map.kind[t], w.map.pool[t], w.tiles.wet[t]) = (FRESH, 0, true);
    for _ in 0..1000 {
        w.age_homes();
        dry.age_homes();
    }
    assert!(w.roof(t) == 0.0 && dry.roof(t) > 2.0);
}

/// Ways and views are kept between ticks. After any change of the ground they are what they would be if
/// everything were worked out from the start.
#[test]
fn kept_ways_and_views_follow_the_ground() {
    let mut w = island(4, 20, WEATHER);
    // Ways far off go by how the land lay, woods and all, so there are none here.
    (0..w.map.kind.len()).for_each(|t| w.set_trees(t, 0.0));
    w.look_again();
    let mut dice = isosim_engine::rng::Rng::from_seed(9);
    let dry: Vec<usize> = (0..w.map.kind.len()).filter(|&t| w.map.kind[t] > SAND).collect();
    let goals: Vec<usize> = (0..12).map(|_| dry[dice.below(dry.len())]).collect();
    for round in 0..40 {
        for _ in 0..6 {
            let t = dry[dice.below(dry.len())];
            let near = goals[dice.below(goals.len())] + dice.below(3);
            match dice.below(5) {
                0 if w.map.dug[t] > -4 => w.heap_up(t, -1),
                1 if w.map.dug[near] < 4 && w.map.kind[near] > SAND => w.heap_up(near, 1),
                2 if w.map.props[t] < 4 => (0..4).for_each(|_| w.set_pillar(t)),
                3 if w.tiles.work[near] < 0 && w.map.kind[near] > SAND => {
                    w.pile_up(near, 2.0, 0.0, false, None)
                }
                _ => {}
            }
        }
        w.turn_rivers();
        let mut anew = w.clone();
        anew.look_again();
        for t in 0..w.tiles.work.len() {
            if w.tiles.work[t] >= 0 {
                anew.way_changed(t);
            }
        }
        assert!(w.views_of_all() == anew.views_of_all(), "round {round}: views");
        for &goal in &goals {
            for _ in 0..12 {
                let from = dry[dice.below(dry.len())];
                let (kept, new) = (w.way(0, from, goal), anew.way(0, from, goal));
                assert_eq!(kept.map(|v| v.0), new.map(|v| v.0), "round {round}: {from} to {goal}");
            }
        }
    }
}

/// The tools on the page follow the rules for people, and what they made can be taken away again.
#[test]
fn whoever_shapes_the_land_by_hand_keeps_to_its_rules() {
    let mut w = island(1, 0, WEATHER);
    w.sizes = std::array::from_fn(|k| isosim_engine::world::squares::usual_size(k, true)); // one square each: how large ones do is in squares.rs
    let t = (0..w.map.kind.len()).find(|&t| runs(&w, t) && w.firm(t) == 0).unwrap();
    assert!(!w.shape_by_hand(5, t), "no house on open water");
    assert!(w.shape_by_hand(3, t) && w.shape_by_hand(5, t));
    assert!(w.roof(t) == HOUSE && !w.shape_by_hand(0, t), "a house on pillars, and no wall in it");
    assert!(w.shape_by_hand(4, t) && w.shape_by_hand(4, t) && !w.shape_by_hand(4, t));
    assert!(w.roof(t) == 0.0 && w.map.props[t] == 0 && w.map.kind[t] == FRESH);
    let bank = |w: &World| {
        (0..w.map.kind.len()).find(|&t| (12..16).contains(&w.firm(t)) && w.map.kind[t] == GRASS)
    };
    let t = bank(&w).unwrap();
    assert!(w.shape_by_hand(5, t) && w.roof(t) == SOUND_HUT, "a hut is all that a shore carries");
}

/// A ditch beside a river holds the same water: it fills from it, wherever it leads.
#[test]
fn a_ditch_rises_and_falls_with_its_river() {
    let mut led = 0;
    for seed in 0..4 {
        let mut w = island(seed, 0, WEATHER);
        let river: Vec<usize> = (0..w.map.kind.len()).filter(|&t| runs(&w, t)).collect();
        for t in river {
            let dry = |w: &World, n: usize| matches!(w.map.kind[n], GRASS | FOREST);
            let Some(n) = beside(&w, t).into_iter().find(|&n| dry(&w, n)) else { continue };
            while dry(&w, n) && w.shape_by_hand(1, n) {}
            if w.map.kind[n] == FRESH {
                let pool = &w.map.pools[w.map.pool[n] as usize];
                assert!(pool.rain > 1.0 && !pool.left, "water from more than its own tile");
                led += 1;
            }
            if led % 5 == 4 {
                break;
            }
        }
    }
    assert!(led > 8, "only {led} ditches filled");
}
