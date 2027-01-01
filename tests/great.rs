//! Large maps: how they are laid out, and what deep water does.

use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::Step;
use isosim_engine::world::terrain::{Grid, Land};
use isosim_engine::world::Kind;

const GRID: Grid = Grid { w: 256, h: 256 };

fn land(seed: u64, wonders: u32) -> Land {
    Land::generate_great(GRID, wonders, true, &mut Rng::from_seed(seed))
}

#[test]
fn a_large_map_has_land_sea_and_isles_apart() {
    let (mut several, mut lakes, mut broad) = (0, 0, 0);
    for seed in 0..24 {
        let map = land(seed, EVERY_WONDER);
        let count = |f: &dyn Fn(usize) -> bool| (0..map.kind.len()).filter(|&t| f(t)).count();
        let dry = count(&|t| map.kind[t] > FRESH) as f64 / map.kind.len() as f64;
        assert!((0.15..0.6).contains(&dry), "{seed}: {dry} of the map is land");
        // Isles are apart: nobody walks from one to another, and there is no land at the edge.
        let isles = map.isle.iter().max().unwrap() + 1;
        assert!(isles >= 1);
        let large = |k: i8| count(&|t| map.isle[t] == k) > 2500;
        several += ((0..isles).filter(|&k| large(k)).count() > 1) as i32;
        assert!((0..256).all(|x| map.kind[x] == SEA && map.kind[255 * 256 + x] == SEA));
        lakes += (count(&|t| map.kind[t] == FRESH && map.deep[t] > SWUM_FROM_SHORE) > 0) as i32;
        broad += (map.first.beds.len() > 100) as i32;
        // A river lies level from bank to bank, but for where another one runs into it.
        let level = |&&(t, m): &&(u32, u32)| map.level[t as usize] == map.level[m as usize];
        let even = map.first.beds.iter().filter(level).count();
        assert!(even as f64 >= 0.9 * map.first.beds.len() as f64, "{seed}: {even}");
    }
    assert!(several >= 6, "one great island on nearly every map");
    assert!(lakes >= 15, "only {lakes} of 24 maps have a great lake");
    assert!(broad >= 15, "only {broad} of 24 maps have broad rivers");
}

#[test]
fn a_map_without_a_wonder_is_the_same_map_otherwise() {
    let (with, without) = (land(4, EVERY_WONDER), land(4, EVERY_WONDER & !GREAT_LAKES));
    assert!(without.first.made.iter().all(|m| m.wonder != GREAT_LAKES));
    let same = (0..with.kind.len()).filter(|&t| (with.kind[t] == SEA) == (without.kind[t] == SEA));
    assert!(same.count() as f64 > 0.97 * with.kind.len() as f64);
}

#[test]
fn every_band_lands_where_there_is_water_food_and_wood() {
    for seed in 0..6 {
        let set = Settings { w: 256, h: 256, founders: 182, parts: EVERY_PART };
        let w = World::new(set, seed);
        for i in 0..w.agents.len() {
            let (x, y) = w.map.grid.place(w.ground(i));
            let near = |r: i32, good: &dyn Fn(usize) -> bool| {
                (-r..=r).any(|dy| (-r..=r).any(|dx| w.map.grid.tile(x + dx, y + dy).is_some_and(good)))
            };
            assert!(near(12, &|t| w.tiles.wet[t]), "{seed}: no water near {x}, {y}");
            assert!(near(8, &|t| w.tiles.plant_at[t] >= 0), "{seed}: no food near {x}, {y}");
            assert!(near(14, &|t| w.map.wood_at(t)), "{seed}: no wood near {x}, {y}");
        }
    }
}

/// A map that is all sea but for a strip of land on each side, `wide` tiles apart, and one healthy person
/// ashore on the left who does nothing but walk to the right.
fn swims(wide: usize, load: f64) -> (f64, u8) {
    let mut w = World::new(Settings { w: 160, h: 160, founders: 5, parts: EVERY_PART & !WEATHER & !CLIMATE }, 3);
    let row = 80 * 160;
    for t in 0..w.map.kind.len() {
        let x = t % 160;
        let sea = x >= 40 && x < 40 + wide;
        w.map.kind[t] = if sea { SEA } else { GRASS };
        w.map.level[t] = if sea { 0 } else { 1 };
        w.map.deep[t] = if sea { (x - 39).min(40 + wide - x) as u8 } else { 0 };
        (w.map.flowx[t], w.map.flowy[t], w.map.warmth[t]) = (0.0, 0.0, 23.0);
        (w.tiles.wet[t], w.tiles.ice[t], w.tiles.home[t], w.tiles.work[t]) = (false, false, -1, -1);
    }
    w.animals.food.fill(0.0);
    for i in 1..w.agents.len() {
        w.agents.energy[i] = 0.0;
    }
    let a = &mut w.agents;
    (a.age[0], a.water[0], a.tired[0], a.hurt[0]) = (25 * LIFE_YEAR, WATER_FULL, 0.0, 0.0);
    a.genes[0] = [0.5; N_GENES];
    a.frailty[0] = 0.0; // nothing else is to end this swim
    w.resize(0);
    let a = &mut w.agents;
    (a.energy[0], a.load[0], a.held[0], a.pail[0]) = (0.9 * a.cap[0], load, 0.0, 0.0);
    (a.x[0], a.y[0]) = (39.5, (row / 160) as f64 + 0.5);
    w.look_again();
    let from = w.agents.energy[0];
    let n = w.agents.len();
    for _ in 0..600 {
        w.step(&vec![1; n]);
        if w.agents.died[0] != LIVING {
            return (from, w.agents.died[0]);
        }
        if w.agents.x[0] > (40 + wide) as f64 {
            return (from - w.agents.energy[0], LIVING);
        }
    }
    (from, if w.agents.x[0] < 40.0 { OLD } else { LIVING })
}

#[test]
fn a_healthy_person_swims_ten_tiles_and_nobody_thirty() {
    let (cost, how) = swims(9, 0.0);
    assert_eq!(how, LIVING, "nine tiles can be swum");
    let (dry, _) = swims(1, 0.0);
    assert!(cost > 6.0 * dry.max(1.0), "it costs {cost}, next to {dry} for one tile");
    // Further out than half of the strength takes one, the nearest shore is the one behind, and whoever is
    // driven on goes under.
    assert_ne!(swims(30, 0.0).1, LIVING, "nobody swims thirty tiles");
    assert_ne!(swims(9, 1.0).1, LIVING, "not with a load on the shoulder");
}

#[test]
fn no_way_leads_over_a_great_lake_but_one_leads_back() {
    let map = (0..20).map(|s| land(s, EVERY_WONDER)).find(|m| m.kind.iter().zip(&m.deep).any(|(&k, &d)| k == FRESH && d > 8)).unwrap();
    let out = (0..map.kind.len()).find(|&t| map.kind[t] == FRESH && map.deep[t] > 8).unwrap();
    use isosim_engine::agent::swimming::dares;
    let mut t = out;
    // From the middle there is always a step towards a shore.
    while map.deep[t] > 1 {
        let mut next = None;
        map.grid.sides(t, |n| if map.deep[n] < map.deep[t] { next = Some(n) });
        let n = next.expect("no shore in sight");
        assert!(dares(&map, t, n).is_some());
        if map.deep[t] > SWUM_FROM_SHORE + 1 {
            assert!(dares(&map, n, t).is_none(), "somebody would set out for the middle of a lake");
        }
        t = n;
    }
}

/// Tiles that one can walk to from tile t without swimming, up to so many steps off.
fn walks(map: &Land, t: usize, steps: usize) -> Vec<Option<usize>> {
    let mut far = vec![None; map.kind.len()];
    let mut line = std::collections::VecDeque::from([t]);
    far[t] = Some(0);
    while let Some(t) = line.pop_front() {
        let (x, y) = map.grid.place(t);
        for a in 1..AROUND {
            let Some(n) = map.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            let open = map.passable(x, y, x + STEP_X[a], y + STEP_Y[a]) && map.deep[n] <= 1 && map.kind[n] != SEA;
            if open && far[n].is_none() && far[t].unwrap() < steps {
                far[n] = Some(far[t].unwrap() + 1);
                line.push_back(n);
            }
        }
    }
    far
}

#[test]
fn a_mountain_range_has_passes_that_can_be_walked_and_nothing_else() {
    let (mut ranges, mut passes, mut open) = (0, 0, 0);
    for seed in 0..40 {
        let map = land(seed, EVERY_WONDER);
        let all: Vec<_> = map.first.made.iter().filter(|m| m.wonder == MOUNTAINS).collect();
        ranges += !all.is_empty() as i32;
        for pass in all {
            passes += 1;
            let t = pass.at.1 as usize * 256 + pass.at.0 as usize;
            let far = walks(&map, t, 24);
            // From the middle of a pass one gets a good way off to two opposite sides.
            let sides: Vec<bool> = (1..5).map(|a| {
                let off = |s: f64| (0..far.len()).any(|n| {
                    let (x, y) = map.grid.centre(n);
                    let (dx, dy) = (x - pass.at.0, y - pass.at.1);
                    far[n].is_some() && s * (dx * DX[a] + dy * DY[a]) > 14.0
                });
                off(1.0) && off(-1.0)
            }).collect();
            open += sides.contains(&true) as i32;
        }
    }
    assert!(ranges >= 12, "{ranges} of 40 maps have a range");
    assert!(open as f64 >= 0.8 * passes as f64, "{open} of {passes} passes can be walked");
}

#[test]
fn currents_run_at_sea_and_neither_into_the_land_nor_faster_than_they_may() {
    for seed in 0..6 {
        let map = land(seed, EVERY_WONDER);
        let speed = |t: usize| map.driftx[t].hypot(map.drifty[t]);
        assert!((0..map.kind.len()).all(|t| speed(t) <= SEA_CURRENT + 1e-9 && (map.kind[t] == SEA || speed(t) == 0.0)));
        let sea = (0..map.kind.len()).filter(|&t| map.kind[t] == SEA).count();
        let fast = (0..map.kind.len()).filter(|&t| speed(t) > SEA_CURRENT / 2.0).count();
        assert!(fast * 20 > sea, "{seed}: hardly any of the sea moves");
        // Nearly all that drifts for days is still at sea.
        let (mut all, mut ashore) = (0, 0);
        for from in (0..map.kind.len()).filter(|&t| map.kind[t] == SEA && map.deep[t] > 6).step_by(997) {
            let (mut x, mut y) = map.grid.centre(from);
            all += 1;
            for _ in 0..2000 {
                let t = map.grid.tile(x as i32, y as i32).unwrap();
                if map.kind[t] != SEA {
                    ashore += 1;
                    break;
                }
                let (dx, dy) = map.carries(t);
                (x, y) = ((x + dx).clamp(0.0, 255.9), (y + dy).clamp(0.0, 255.9));
            }
        }
        assert!(ashore * 8 <= all, "{seed}: {ashore} of {all} washed ashore");
    }
}

#[test]
fn a_great_lake_freezes_from_the_shore_and_holds_whoever_waits_long_enough() {
    let set = Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART & !HUNTERS };
    let mut w = (0..20).map(|s| World::new(set, s)).find(|w| !w.frost.is_empty()).unwrap();
    // Of the lake that is left when it is lowest, late in summer.
    let lowest = |p: &isosim_engine::world::rivers::Pool| p.tiles[..p.tiles.len() * 2 / 5].to_vec();
    let pools = (0..w.map.pools.len()).filter(|&k| w.map.lake_of(k) == Some(1)).map(|k| lowest(&w.map.pools[k]));
    let lake: Vec<usize> = pools.max_by_key(|p| p.len()).unwrap().into_iter().map(|t| t as usize).collect();
    let (near, far) = (*lake.iter().min_by_key(|&&t| w.map.deep[t]).unwrap(), *lake.iter().max_by_key(|&&t| w.map.deep[t]).unwrap());
    (w.climate, w.lies) = ([-4.0, 0.0], [-4.0, 0.0]);
    let (mut thin, mut bare) = (false, false);
    let mut held = (0, 0);
    for k in 0..YEAR {
        if k > YEAR / 4 + 10 {
            w.winter = HARD;
        }
        w.step(&[]);
        bare |= w.tiles.ice[near] && !w.tiles.ice[far];
        thin |= w.tiles.ice[far] && !w.map.is_firm(far);
        let when = |held: &mut i32, t: usize| if *held == 0 && w.map.is_firm(t) { *held = k };
        when(&mut held.0, near);
        when(&mut held.1, far);
    }
    assert!(bare && thin, "it froze all at once");
    assert!(0 < held.0 && held.0 < held.1, "{held:?}");
}

#[test]
fn great_herds_are_in_the_hills_in_summer_and_back_by_winter() {
    let mut w = World::new(Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART }, 3);
    assert!(!w.trails.is_empty());
    // How far along its trail the middle one of a herd is, from 0 to 1.
    let along = |w: &World, d: usize| {
        let of = |&a: &usize| w.animals.food[a] > 0.0 && w.animals.drove[a] == d as i8;
        let mut miles: Vec<u16> = (0..w.animals.len()).filter(of).map(|a| w.animals.mile[a]).collect();
        miles.sort();
        miles[miles.len() / 2] as f64 / (w.trails[d].len() - 1) as f64
    };
    for (until, summer) in [(YEAR / 2 - 100, true), (YEAR - 400, false)] {
        while w.tick < until {
            w.step(&[]);
        }
        for d in 0..w.trails.len() {
            let there = along(&w, d);
            assert!(if summer { there > 0.8 } else { there < 0.2 }, "{until}: herd {d} is at {there}");
        }
    }
}

#[test]
fn salt_lies_in_dry_flats_where_nothing_grows_and_keeps_food() {
    let salt = |map: &Land, t: usize| map.mines[t] == isosim_engine::world::mines::SALT;
    let mut flats = 0;
    for seed in 0..12 {
        let map = land(seed, EVERY_WONDER);
        let all: Vec<usize> = (0..map.kind.len()).filter(|&t| salt(&map, t)).collect();
        flats += (all.len() > 40) as i32;
        assert!(all.iter().all(|&t| map.kind[t] == SAND && map.rain[t] == 0.0));
    }
    assert!(flats >= 10, "only {flats} of 12 maps have salt");
    let mut w = World::new(Settings { w: 256, h: 256, founders: 182, parts: EVERY_PART }, 3);
    for _ in 0..200 {
        w.step(&vec![0; w.agents.len()]);
    }
    assert!((0..w.map.kind.len()).filter(|&t| salt(&w.map, t)).all(|t| w.tiles.plant_at[t] < 0));
    // Two homes with as much food, one of them salted.
    let left = |salted: bool| {
        let mut w = World::new(Settings { w: 256, h: 256, founders: 5, parts: EVERY_PART & !HUNTERS }, 3);
        let t = w.map.land.iter().map(|&t| t as usize).find(|&t| w.map.kind[t] == GRASS && w.tiles.plant_at[t] < 0).unwrap();
        let h = w.homes.push();
        (w.homes.tile[h], w.homes.strength[h], w.homes.owner[h], w.tiles.home[t]) = (t as u32, HUT, 1, h as i32);
        w.homes.salt[h] = if salted { 2.0 } else { 0.0 };
        (w.tiles.pile[t], w.tiles.pile_look[t]) = (5.0, MEAT as i8);
        for _ in 0..800 {
            w.rot_piles();
            w.tick += 1;
        }
        w.tiles.pile[t]
    };
    let (fresh, kept) = (left(false), left(true));
    assert!(kept > 4.7 && fresh < 4.5, "{fresh} fresh, {kept} salted");
}

#[test]
fn a_great_river_falls_into_a_canyon_with_walls_that_nobody_walks_up() {
    let (mut falls, mut deltas) = (0, 0);
    for seed in 0..16 {
        let map = land(seed, EVERY_WONDER);
        deltas += (map.mud.len() > 60) as i32;
        assert!(map.mud.iter().all(|&t| map.level[t as usize] <= 2), "{seed}: a delta among hills");
        for s in map.sights.iter().filter(|s| s[0] == WATERFALLS as i32) {
            falls += 1;
            let head = s[2] as usize * 256 + s[1] as usize;
            let (mut t, mut walls, mut steps) = (head, 0, 0);
            for _ in 0..8 {
                let (x, y) = map.grid.place(t);
                let next = map.grid.tile(x + map.flowx[t] as i32, y + map.flowy[t] as i32).unwrap();
                if next == t || map.kind[next] != FRESH {
                    break;
                }
                steps = steps.max(map.level[t] - map.level[next]);
                t = next;
                let (x, y) = map.grid.place(t);
                walls += (-3..=3).any(|b| (-3..=3).any(|a| {
                    map.grid.tile(x + a, y + b).is_some_and(|n| map.level[n] >= map.level[t] + 2 && map.kind[n] != FRESH)
                })) as i32;
            }
            assert!(steps >= 2 && walls >= 4, "{seed}: falls {steps} levels, with walls beside {walls} tiles");
        }
    }
    assert!(falls >= 5 && deltas >= 9, "{falls} falls and {deltas} deltas on 16 maps");
}

#[test]
fn the_rivers_flood_low_land_in_spring_and_fill_with_fish_in_autumn() {
    let set = Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART & !HUNTERS };
    let mut w = (0..20).map(|s| World::new(set, s)).find(|w| w.map.mud.len() > 60).unwrap();
    let poor = w.map.kind.iter().map(|_| 0.2).collect();
    w.tiles.rich = poor;
    let (mut under, mut fish) = (vec![], [0; 3]);
    for _ in 0..YEAR - 200 {
        w.step(&[]);
        if w.flooded.len() > under.len() {
            under = w.flooded.clone();
        }
        let heaps = w.runs.iter().filter(|r| w.tiles.pile[r.0 as usize] > 0.1).count();
        match w.tick {
            t if t == RUN_BEGINS - 100 => fish[0] = heaps,
            t if t == RUN_BEGINS + RUN_LASTS => fish[1] = heaps,
            t if t == YEAR - 400 => fish[2] = heaps,
            _ => {}
        }
    }
    assert!(under.len() > 100 && w.flooded.is_empty(), "{} tiles went under", under.len());
    assert!(under.iter().all(|&t| w.map.kind[t as usize] > FRESH && !w.tiles.wet[t as usize]));
    let rich = |t: &&u32| w.tiles.rich[**t as usize] > 0.5;
    assert!(under.iter().filter(rich).count() * 10 > under.len() * 8, "no mud");
    assert!(fish[0] == 0 && fish[1] * 2 > w.runs.len() && fish[2] == 0, "{fish:?} of {}", w.runs.len());
}

#[test]
fn ground_that_people_raised_stays_dry_in_a_flood_and_nobody_climbs_out_of_a_canyon() {
    let set = Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART & !HUNTERS };
    let find = |bit: u32| (0..30).find(|&s| World::new(set, s).map.sights.iter().any(|v| v[0] == bit as i32)).unwrap();
    let seed = find(DELTAS);
    let floods = |raised: &[usize]| {
        let mut w = World::new(set, seed);
        for &t in raised {
            w.map.dug[t] = 1;
            w.map.level[t] += 1;
        }
        let mut under = vec![];
        for _ in 0..800 {
            w.step(&[]);
            under.extend(w.flooded.iter().map(|&t| t as usize));
        }
        under.sort_unstable();
        under.dedup();
        under
    };
    let under = floods(&[]);
    let raised: Vec<usize> = under.iter().copied().step_by(9).collect();
    let now = floods(&raised);
    assert!(raised.iter().all(|t| now.binary_search(t).is_err()) && now.len() * 2 > under.len());

    // Along the canyon, whoever stands at the river gets up no wall of three levels without a ladder.
    let w = World::new(set, find(CANYONS));
    let at = w.map.sights.iter().find(|v| v[0] == CANYONS as i32).unwrap();
    let mut walls = 0;
    for (a, b) in (-9..=9).flat_map(|b| (-9..=9).map(move |a| (a, b))) {
        let Some(t) = w.map.grid.tile(at[1] + a, at[2] + b).filter(|&t| w.map.kind[t] == FRESH) else { continue };
        w.map.grid.sides(t, |n| {
            if w.map.level[n] >= w.map.level[t] + 3 {
                walls += 1;
                assert!(matches!(w.map.step(t, n), isosim_engine::world::passage::Step::Shut));
            }
        });
    }
    assert!(walls >= 4, "{walls} tall walls along the canyon");
}

#[test]
fn the_sea_bares_a_way_to_an_isle_at_low_water_and_takes_it_back() {
    let set = Settings { w: 256, h: 256, founders: 1, parts: EVERY_PART & !HUNTERS };
    let mut w = (0..20).map(|s| World::new(set, s)).find(|w| w.map.sights.iter().any(|v| v[0] == TIDES as i32)).unwrap();
    let at = *w.map.sights.iter().find(|v| v[0] == TIDES as i32).unwrap();
    let middle = w.map.grid.tile(at[1], at[2]).unwrap();
    assert!(w.map.kind[middle] == SEA);
    let (mut bare, mut turns) = (0, 0);
    for _ in 0..DAY {
        let before = w.is_bare(middle);
        w.step(&vec![REST; w.agents.len()]);
        let now = w.is_bare(middle);
        bare += now as i32;
        turns += (now != before) as i32;
        assert!(w.swims(middle) != now && now == (w.map.footing_kind(middle) == SAND));
    }
    assert!(turns == 4 && (DAY / 8..DAY / 2).contains(&bare), "bare for {bare} ticks of a day, {turns} turns");
    // Mussels are only where the sea has been.
    let lie = w.map.flats.iter().filter(|&&t| w.tiles.pile[t as usize] > 0.0).count();
    assert!(w.map.flats.iter().all(|&t| w.is_bare(t as usize) || w.tiles.pile[t as usize] == 0.0), "{lie}");
}

#[test]
fn fog_and_reeds_hide_people_and_a_swamp_makes_them_ill() {
    let set = Settings { w: 256, h: 256, founders: 2, parts: EVERY_PART & !HUNTERS };
    let mut w = (0..20).map(|s| World::new(set, s)).find(|w| w.map.bog.len() > 100).unwrap();
    let put = |w: &mut World, i: usize, t: usize| (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    let reeds = |w: &World, t: usize| w.map.kind[t] == MARSH && w.haze[t][0] > 0;
    // Somebody four tiles away on open ground, and somebody among the reeds.
    let far = (0..w.map.bog.len()).find_map(|k| {
        let t = w.map.bog[k] as usize;
        let (x, y) = w.map.grid.place(t);
        let n = w.map.grid.tile(x + 5, y).filter(|&n| w.map.kind[n] > FRESH && w.haze[n][0] == 0 && w.clear_view(n, t))?;
        reeds(&w, t).then_some((t, n))
    });
    let (hidden, open) = far.unwrap();
    w.tick = DAY / 2;
    put(&mut w, 0, hidden);
    put(&mut w, 1, open);
    let sees = |w: &World, from: usize, to: usize| w.sees_through(from, to) > 5.0;
    assert!(!sees(&w, open, hidden) && sees(&w, hidden, open));
    assert!(w.bad_air(hidden) > 5.0 && w.bad_air(open) == 1.0);
    let (x, y) = w.map.grid.centre(open);
    w.fogs = vec![[x, y, 12.0]];
    w.tick = DAY;
    w.often = 1;
    for _ in 0..60 {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert!(w.fog_now() > 0.9 && !sees(&w, hidden, open), "{} {:?}", w.fog_now(), w.haze[open]);
}

#[test]
fn a_dry_year_shrinks_the_lakes_but_not_the_springs_of_a_desert() {
    let set = Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART & !HUNTERS };
    let fed = |w: &World| -> Vec<usize> { w.map.springs.iter().filter_map(|&t| usize::try_from(w.map.pool[t as usize]).ok()).collect() };
    let lakes = |w: &World| (0..w.waters.len()).filter(|&k| w.map.lake_of(k).is_some()).map(|k| w.waters[k]).sum::<f64>();
    let mut w = (0..20).map(|s| World::new(set, s)).find(|w| fed(w).len() > 1 && lakes(w) > 300.0).unwrap();
    let mut usual = w.clone();
    for _ in 0..YEAR - 200 {
        w.dry_year = true;
        w.step(&[]);
        usual.step(&[]);
    }
    assert!(lakes(&w) < 0.85 * lakes(&usual), "{} next to {}", lakes(&w), lakes(&usual));
    assert!(fed(&w).iter().all(|&k| w.waters[k] > 0.9 * w.map.pools[k].tiles.len() as f64), "a spring ran dry");
    // Around a spring it is green, and beyond that sand.
    let t = w.map.springs[0] as usize;
    let desert = w.map.sights.iter().find(|v| v[0] == DESERTS as i32).unwrap();
    let sand = (0..w.map.kind.len()).filter(|&n| {
        let (x, y) = w.map.grid.place(n);
        (x - desert[1]).pow(2) + (y - desert[2]).pow(2) < (desert[3] / 2).pow(2) && w.map.kind[n] > FRESH
    });
    let all: Vec<bool> = sand.map(|n| matches!(w.map.kind[n], SAND | ROCK)).collect();
    assert!(all.iter().filter(|&&s| s).count() * 2 > all.len());
    assert!((1..5).any(|d| w.map.grid.tile(w.map.grid.place(t).0 + d, w.map.grid.place(t).1).is_some_and(|n| matches!(w.map.kind[n], GRASS | FOREST | MARSH))));
}

fn empty(seed: u64, wonders: u32) -> World {
    let set = Settings { w: 256, h: 256, founders: 0, parts: EVERY_PART };
    let mut w = World::new(set, seed);
    w.wonders = wonders;
    w
}

#[test]
fn a_hot_spring_stays_open_and_warms_whoever_is_near_it_in_winter() {
    let mut found = 0;
    for seed in 0..6 {
        let mut w = empty(seed, EVERY_WONDER);
        let Some(&spring) = w.map.hot.first() else { continue };
        let spring = spring as usize;
        found += 1;
        // The middle of a hard winter, at night.
        (w.tick, w.winter) = (3 * YEAR / 4 - 2 * SOIL_EVERY, HARD);
        for _ in 0..2 * SOIL_EVERY + 1 {
            w.step(&[]);
        }
        assert!(w.tiles.wet[spring] && !w.tiles.ice[spring], "{seed}: it froze");
        let (x, y) = w.map.grid.place(spring);
        let beside = w.map.grid.tile(x + 3, y).unwrap();
        let far = w.map.grid.tile(x + 12, y).unwrap();
        let level = |t: usize| w.map.warmth[t];
        assert!(w.air(beside, 0.0) - level(beside) > w.air(far, 0.0) - level(far) + 6.0, "{seed}: no warmer than elsewhere");
    }
    assert!(found >= 4, "hot springs on {found} of 6 maps");
}

#[test]
fn a_slope_slides_in_a_storm_only_where_its_trees_were_cut() {
    for cut in [false, true] {
        let mut slid = 0;
        for seed in 0..4 {
            let mut w = empty(seed, LANDSLIDES);
            w.quakes_at = -1;
            w.volcano = None;
            let slopes: Vec<usize> = w.slopes.iter().map(|s| s.0 as usize).collect();
            assert!(!slopes.is_empty());
            for &t in slopes.iter().filter(|_| cut) {
                let (x, y) = w.map.grid.place(t);
                for a in 0..AROUND {
                    let n = w.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]).unwrap();
                    w.set_trees(n, 0.0);
                    w.roots[n] = 0.0;
                    w.tiles.moist[n] = 0.9;
                }
            }
            let before = w.map.level.clone();
            for _ in 0..400 {
                w.weather = [50, 0];
                w.step(&[]);
                slid += w.events.iter().filter(|e| e.kind == Kind::Slid).count();
            }
            let moved = (0..before.len()).filter(|&t| before[t] != w.map.level[t]).count();
            assert_eq!(moved > 0, slid > 0);
        }
        assert_eq!(slid > 0, cut, "{slid} slides, trees cut: {cut}");
    }
}

#[test]
fn a_volcano_covers_its_sides_in_lava_and_leaves_the_best_soil() {
    let seed = (0..20).find(|&seed| empty(seed, EVERY_WONDER).volcano.is_some()).expect("no volcano on 20 maps");
    let mut w = empty(seed, VOLCANO);
    w.quakes_at = -1;
    w.volcano.as_mut().unwrap().wakes = w.tick + 1;
    let dry = |w: &World| (0..w.map.kind.len()).filter(|&t| w.ash[t] > 0.3).count();
    let before = dry(&w);
    for _ in 0..ERUPTS + 1 {
        w.step(&[]);
    }
    let lava = w.map.molten.clone();
    assert!(lava.len() > 30, "only {} tiles of lava", lava.len());
    assert!(dry(&w) > 2 * before, "ash on {} tiles, before on {before}", dry(&w));
    // Nobody steps on it.
    for &t in &lava {
        let mut beside = vec![];
        w.map.grid.sides(t as usize, |n| beside.push(n));
        assert!(beside.iter().all(|&n| !matches!(w.map.step(n, t as usize), Step::Open | Step::Climb(_) | Step::Drop(_))));
        assert_eq!(w.map.kind[t as usize], ROCK);
    }
    for _ in 0..LAVA_GLOWS + 2 * SOIL_EVERY {
        w.step(&[]);
    }
    assert!(w.map.molten.is_empty(), "it has not cooled");
    for _ in 0..(CRUMBLES.0 + CRUMBLES.1 + DAY) {
        w.step(&[]);
    }
    let soil = lava.iter().map(|&t| t as usize).filter(|&t| w.map.kind[t] != ROCK && w.map.kind[t] != SNOW);
    let good = soil.filter(|&t| w.ash[t] > 0.6 && w.growth(t) >= 1.4 * GROWTH[w.map.kind[t] as usize]).count();
    assert!(2 * good > lava.len(), "{good} of {} tiles are good soil", lava.len());
}

#[test]
fn an_earthquake_brings_down_stone_rather_than_wood_and_lifts_the_ground() {
    let mut turned = 0;
    for seed in 0..6 {
        let mut w = empty(seed, EARTHQUAKES);
        w.volcano = None;
        assert!(!w.map.fault.is_empty());
        // Walls of both kinds all along the fault, where none of them dams a river.
        let (mut wood, mut stone) = (vec![], vec![]);
        for k in (0..w.map.fault.len()).step_by(3) {
            let (x, y) = w.map.fault[k];
            let Some(t) = w.map.grid.tile(x as i32, y as i32) else { continue };
            if w.map.kind[t] > FRESH && w.tiles.work[t] < 0 {
                let rocky = k % 2 == 0;
                w.pile_up(t, if rocky { 0.0 } else { 2.0 }, if rocky { 2.0 } else { 0.0 }, false, None);
                if rocky { stone.push(t) } else { wood.push(t) }
            }
        }
        let (level, kind) = (w.map.level.clone(), w.map.kind.clone());
        (w.quakes_at, w.aftershock) = (w.tick, false);
        w.step(&[]);
        assert!(w.events.iter().any(|e| e.kind == Kind::Shook));
        let left = |all: &[usize]| all.iter().map(|&t| w.work_on(t).map_or(0.0, |k| w.works.wood[k] + w.works.stone[k])).sum::<f64>() / all.len() as f64;
        assert!(left(&wood) > 1.85, "{seed}: {} left of wood", left(&wood));
        assert!(left(&stone) < left(&wood) - 0.2, "{seed}: {} left of stone", left(&stone));
        let lifted = (0..level.len()).filter(|&t| w.map.level[t] > level[t]).count();
        assert!(lifted > 10, "{seed}: {lifted} tiles lifted");
        for _ in 0..DAY {
            w.step(&[]);
        }
        turned += ((0..kind.len()).filter(|&t| (kind[t] == FRESH) != (w.map.kind[t] == FRESH)).count() > 5) as i32;
    }
    assert!(turned >= 3, "rivers moved on {turned} of 6 maps");
}
