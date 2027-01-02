//! What the world promises about water that is carried and fire that gets away.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

/// Builds for a tick, with a load of wood on the shoulder.
macro_rules! build {
    ($w:expr, $i:expr, $t:expr) => {{
        ($w.agents.load[$i], $w.agents.rock[$i]) = (1.0, false);
        $w.build($i, $t)
    }};
}

/// People are all alike here, unless a test is about how they differ.
const EVERYTHING: u32 = EVERY_PART & !NATURE;

/// Dry level grass, five by five, with somebody in the middle and nobody else anywhere.
fn meadow(without: u32) -> (World, usize) {
    (1..).find_map(|seed| meadow_on(seed, without)).unwrap()
}

fn meadow_on(seed: u64, without: u32) -> Option<(World, usize)> {
    let set = Settings { w: 64, h: 64, founders: 8, parts: EVERYTHING & !without };
    let mut w = World::new(set, seed);
    w.sizes = std::array::from_fn(|k| isosim_engine::world::squares::usual_size(k, true)); // one square each: how large ones do is in squares.rs
    let square = |w: &World, t: usize| -> Vec<Option<usize>> {
        let (x, y) = w.map.grid.place(t);
        let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy)));
        around.map(|(x, y)| w.map.grid.tile(x, y)).collect()
    };
    let flat = |&t: &usize| {
        square(&w, t)
            .iter()
            .all(|n| n.is_some_and(|n| w.map.kind[n] == GRASS && w.map.level[n] == w.map.level[t]))
    };
    let t = (0..w.map.kind.len()).find(flat)?;
    for n in square(&w, t).into_iter().flatten() {
        (w.tiles.grass[n], w.tiles.moist[n]) = (1.0, 0.0);
    }
    for i in 0..w.agents.len() {
        w.agents.energy[i] = if i == 0 { w.agents.cap[0] } else { 0.0 };
    }
    for a in 0..w.animals.len() {
        w.animals.food[a] = 0.0;
    }
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    w.agents.age[0] = ADULT + 1;
    w.weather = [0, 0];
    w.look_again();
    Some((w, t))
}

fn burnt(w: &World) -> usize {
    w.blazes.len()
}

#[test]
fn dry_grass_carries_a_fire_and_wet_ground_and_rain_do_not() {
    let spreads = |without: u32, moist: f64, storm: i32| {
        let (mut w, t) = meadow(without);
        w.tiles.moist.fill(moist);
        w.weather[0] = storm;
        w.set_ablaze(t);
        (0..15).for_each(|_| w.burn_on());
        burnt(&w)
    };
    assert!(spreads(0, 0.0, 0) > 1);
    assert_eq!((spreads(0, 0.7, 0), spreads(0, 0.0, 10)), (0, 0));
    // Without this part of the world no fire gets away from a hearth.
    let (mut w, t) = meadow(STOCKS);
    w.tiles.fire[t] = 400;
    w.fires.push(t as u32);
    (0..400).for_each(|_| w.burn_on());
    assert_eq!(w.blazes.len(), 0);
}

#[test]
fn a_pail_of_water_puts_out_one_tile_and_keeps_it_from_burning() {
    let (mut w, t) = meadow(0);
    w.set_ablaze(t);
    (0..5).for_each(|_| w.burn_on());
    assert!(w.tiles.blaze[t] > 0.3);
    let others = w.blazes.len() - 1;
    (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
    assert!(w.possible(0)[POUR as usize]);
    w.pour(0, t);
    assert_eq!(w.agents.pail[0], 0.0);
    (0..10).for_each(|_| w.burn_on());
    assert_eq!(w.tiles.blaze[t], 0.0);
    assert!(w.dryness(t) < 0.6 && w.dryness(t) < 0.7 * w.dryness(t + 2));
    // It does nothing for the tiles beside it.
    assert!(others == 0 || !w.blazes.is_empty());
    assert!(!w.possible(0)[POUR as usize]);
}

#[test]
fn a_fire_takes_grass_leaves_ash_and_burns_whoever_stands_in_it() {
    let (mut w, t) = meadow(0);
    let (grass, rich) = (w.tiles.grass[t], w.tiles.rich[t]);
    w.set_ablaze(t);
    while w.tiles.blaze[t] > 0.0 {
        w.burn_on();
    }
    assert!(w.tiles.grass[t] < 0.4 * grass && w.tiles.rich[t] > rich);
    assert!(w.agents.hurt[0] > 0.1);
}

#[test]
fn a_home_burns_down_unless_somebody_pours() {
    let left_on = |seed: u64, pails: usize| {
        let (mut w, t) = (seed..).find_map(|seed| meadow_on(seed, 0)).unwrap();
        w.agents.home[0] = t as i32;
        w.has_buckets = false; // how much more a building takes since then is in buckets.rs
        while w.roof(t) < HOUSE {
            (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
            build!(w, 0, t);
        }
        w.set_ablaze(t);
        for k in 0..200 {
            if k % 10 == 5 && k / 10 < pails {
                (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
                w.pour(0, t);
            }
            w.burn_on();
        }
        w.roof(t)
    };
    // Where the wind carries it is chance, so several are lit.
    let left = |pails| (0..24).map(|k| left_on(1 + 20 * k, pails)).sum::<f64>() / 24.0;
    assert!(left(0) < 0.1, "{} is left", left(0));
    assert!(left(3) > 0.6 * HOUSE, "{} is left", left(3));
}

#[test]
fn whoever_is_awake_steps_out_of_a_burning_hut_but_not_out_of_a_burning_wood() {
    let hurt_with = |beside: bool, grass: f64, asleep: i32| {
        let (mut w, t) = meadow(0);
        w.has_buckets = beside; // with buckets, the heat of a blaze also hurts whoever stands beside it
        w.agents.home[0] = t as i32;
        while w.roof(t) < SOUND_HUT {
            (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
            build!(w, 0, t);
        }
        if let Ok(f) = usize::try_from(w.tiles.plant_at[t]) {
            w.uproot(f);
        }
        (w.tiles.grass[t], w.tiles.trees[t], w.agents.hurt[0]) = (grass, 0.0, 0.0);
        w.set_ablaze(t);
        w.agents.asleep[0] = asleep;
        (0..10).for_each(|_| w.burn_on());
        (w.agents.hurt[0], w.agents.asleep[0])
    };
    let hurt = |grass, asleep| hurt_with(false, grass, asleep);
    assert_eq!(hurt(0.0, 0).0, 0.0);
    assert!(hurt_with(true, 0.0, 0).0 < 0.05, "next to nothing from beside");
    let (wound, asleep) = hurt(0.0, 20);
    assert!(wound > 0.0 && wound < 0.1 && asleep == 0, "one tick of it wakes: {wound}");
    assert!(hurt(1.0, 0).0 > 0.1, "grass burns all around");
}

#[test]
fn water_is_heavy_and_nobody_fills_a_pail_it_does_not_have() {
    let (mut w, t) = meadow(0);
    let can = w.possible(0);
    assert!(!w.takes_else(0, t) && !can[POUR as usize] && !w.can_hollow(0));
    let light = w.stride(0, GRASS);
    (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
    assert!(w.stride(0, GRASS) < 0.95 * light);
    // It can be drunk far from any water.
    w.agents.water[0] = 50.0;
    assert!(w.possible(0)[DRINK_UP as usize]);
    w.drink(0, t);
    assert!(w.agents.water[0] > 50.0 && w.agents.pail[0] < 1.0);
}

#[test]
fn water_over_a_wall_saves_its_wood_from_a_fire_outside() {
    let left = |poured: bool| {
        let (mut w, t) = meadow(0);
        let (x, y) = w.map.grid.place(t);
        let (wall, fire) = (w.map.grid.tile(x + 1, y).unwrap(), w.map.grid.tile(x + 2, y).unwrap());
        w.pile_up(wall, 2.0, 0.0, false, None);
        w.tiles.grass.fill(0.0);
        w.tiles.fire[fire] = 400;
        w.fires.push(fire as u32);
        w.tick = 1; // no weather meanwhile
        for k in 0..100 {
            if poured && k == 0 {
                (w.agents.bucket[0], w.agents.pail[0]) = (1.0, 1.0);
                assert_eq!(w.pours_at(t), wall);
                w.pour(0, t);
            }
            w.age_works();
        }
        w.works.wood[0]
    };
    assert!(left(false) < 1.1);
    assert!(left(true) > 1.6);
}

/// The meadow with a full wood on the tile east of the middle and no wood anywhere else.
fn grove() -> (World, usize, usize) {
    let (mut w, t) = meadow(0);
    for n in 0..w.map.kind.len() {
        w.set_trees(n, 0.0);
    }
    let (x, y) = w.map.grid.place(t);
    let n = w.map.grid.tile(x + 1, y).unwrap();
    w.set_trees(n, 1.0);
    (w, t, n)
}

#[test]
fn wood_runs_out_where_it_is_cut_and_whoever_looks_for_some_finds_the_next() {
    let (mut w, t, n) = grove();
    assert_eq!((w.map.kind[n], w.map.wood_at(t)), (FOREST, true));
    let mut loads = 0;
    while w.map.wood_at(t) {
        w.fell(t, 1.0);
        loads += 1;
        assert!(loads < 100);
    }
    assert!((3..=4).contains(&loads), "{loads}");
    assert_eq!((w.map.kind[n], w.can_win(0, t)), (GRASS, false));
    // What the whole map knows of the nearest wood is what a fresh look finds.
    for k in [3, 700, 1500, 2500] {
        w.set_trees(k, if w.map.kind[k] == GRASS { 1.0 } else { 0.0 });
    }
    let kept = w.map.wood.clone();
    w.map.find_wood();
    let far = |w: &World, to: &[i32], t: usize| {
        usize::try_from(to[t]).ok().map(|n| {
            let ((x, y), (a, b)) = (w.map.grid.place(t), w.map.grid.place(n));
            (x - a).pow(2) + (y - b).pow(2)
        })
    };
    for t in 0..kept.len() {
        assert_eq!(far(&w, &kept, t), far(&w, &w.map.wood, t));
    }
}

#[test]
fn a_shoot_becomes_a_wood_and_sooner_with_care() {
    let grown = |care: usize| {
        let (mut w, t, n) = grove();
        w.pull_shoot(0, t);
        assert!(w.agents.shoot[0]);
        w.set_trees(n, 0.0);
        if w.tiles.plant_at[t] >= 0 {
            w.uproot(w.tiles.plant_at[t] as usize);
        }
        w.farm(0, t);
        assert!(!w.agents.shoot[0] && w.tiles.trees[t] > 0.0);
        let from = w.tick;
        while w.map.kind[t] != FOREST {
            for _ in 0..care {
                w.farm(0, t);
            }
            for k in 0..w.tiles.moist.len() {
                w.tiles.moist[k] = 0.5;
            }
            w.agents.energy[0] = w.agents.cap[0];
            w.renew_soil();
            w.tick += 1;
            assert!(w.tick - from < 6 * YEAR);
        }
        w.tick - from
    };
    let (alone, tended) = (grown(0), grown(1));
    assert!(alone > DAY / 2, "{alone}");
    assert!(tended < alone / 2, "{tended} {alone}");
}

#[test]
fn worked_ground_grows_over_and_plants_side_by_side_share_its_soil() {
    let (mut w, t) = meadow(0);
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    for _ in 0..5 {
        w.till(t, 1.0);
    }
    assert!(w.tiles.tilled[t] == 1.0 && w.tiles.grass[t] < 1e-9);
    // Bare ground stops a fire.
    assert!(w.fuel(t) * w.dryness(t) < GOES_OUT);
    let mut ticks = 0;
    while w.tiles.tilled[t] > 0.3 {
        w.tick = SOIL_EVERY;
        w.renew_soil();
        ticks += SOIL_EVERY;
    }
    assert!((2 * DAY..YEAR).contains(&ticks), "{ticks}");
    // What a plant takes comes from under it and from beside it, and all of it from somewhere.
    let (mut w, t) = meadow(0);
    let sum = |w: &World| w.tiles.rich.iter().sum::<f64>();
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    let seed = isosim_engine::world::plants::Seed { look: 0, toxin: 0.0, bitter: 0.0 };
    w.sprout(t, seed, 0.3, -2);
    let (before, own) = (sum(&w), w.tiles.rich[t]);
    let f = w.tiles.plant_at[t] as usize;
    let had = w.plants.biomass[f];
    w.grow(f, 20.0);
    let took = HARVEST_NUTRIENT * (w.plants.biomass[f] - had);
    assert!(took > 0.0 && (before - sum(&w) - took).abs() < 1e-9);
    assert!(own - w.tiles.rich[t] < 0.6 * took);
}

/// The same soil makes far more food of a crop than of a wild plant, and only care and worked ground
/// together make it a crop. What a grazer drops never holds more than its food took from the soil.
#[test]
fn a_crop_makes_more_food_of_the_same_soil() {
    let food = |care: f64, tilled: f64| {
        let (mut w, t) = meadow(0);
        // With a harvest most of it stands in the ears, see harvest.rs.
        w.harvests = false;
        if w.tiles.plant_at[t] >= 0 {
            w.uproot(w.tiles.plant_at[t] as usize);
        }
        let seed = isosim_engine::world::plants::Seed { look: 0, toxin: 0.0, bitter: 0.0 };
        w.sprout(t, seed, 0.3, -2);
        let f = w.tiles.plant_at[t] as usize;
        (w.plants.care[f], w.tiles.tilled[t]) = (care, tilled);
        let (before, had) = (w.tiles.rich.iter().sum::<f64>(), w.plants.biomass[f]);
        w.grow(f, 20.0);
        let took = before - w.tiles.rich.iter().sum::<f64>();
        let made = w.plants.biomass[f] - had;
        assert!(made > 0.0 && (took - w.nutrients_in(f) * made).abs() < 1e-9);
        made / took
    };
    let wild = food(0.0, 0.0);
    assert!((wild * HARVEST_NUTRIENT - 1.0).abs() < 1e-6);
    assert!((food(1.0, 1.0) / wild - CROP_FOOD).abs() < 1e-6);
    assert!((food(1.0, 0.0) / wild - 1.0).abs() < 1e-6);
    assert!((food(0.0, 1.0) / wild - 1.0).abs() < 1e-6);
    let half = food(0.5, 1.0) / wild;
    assert!(half > 1.0 && half < CROP_FOOD);
}

#[test]
fn whoever_holds_food_chooses_whether_to_eat_that_or_what_is_here() {
    let (mut w, t) = meadow(0);
    let seed = isosim_engine::world::plants::Seed { look: 0, toxin: 0.0, bitter: 0.0 };
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    w.sprout(t, seed, 0.8, -2);
    let f = w.tiles.plant_at[t] as usize;
    (w.agents.held[0], w.agents.held_look[0], w.agents.gut[0]) = (1.0, 0, 0.0);
    let can = w.possible(0);
    assert!(can[EAT as usize] && can[EAT_HELD as usize]);
    let leaves = w.plants.biomass[f];
    w.eat(0, t);
    assert!(w.agents.held[0] == 1.0 && w.plants.biomass[f] < leaves);
    let leaves = w.plants.biomass[f];
    w.eat_held(0);
    assert!(w.agents.held[0] < 1.0 && w.plants.biomass[f] == leaves);
    // With nothing here there is only the hand, and an armful goes down in one go.
    w.uproot(f);
    assert!(!w.possible(0)[EAT as usize] && w.possible(0)[EAT_HELD as usize]);
    let held = w.agents.held[0];
    w.store(0, t);
    assert!(w.agents.held[0] == 0.0 && w.tiles.pile[t] == held);
    w.take(0, t);
    assert!((w.agents.held[0] - held).abs() < 1e-9 && w.tiles.pile[t] == 0.0);
}

#[test]
fn a_plant_does_not_hide_the_meat_that_lies_under_it() {
    let (mut w, t) = meadow(0);
    let seed = isosim_engine::world::plants::Seed { look: 0, toxin: 0.0, bitter: 0.0 };
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    w.sprout(t, seed, 0.6, -2);
    let meat =
        isosim_engine::agent::hands::Food { look: MEAT, amount: 1.5, toxin: 0.0, bitter: 0.0, dry: 0.0, foul: 0.0 };
    w.lay(t, meat);
    w.agents.gut[0] = 0.0;
    w.eat(0, t);
    assert_eq!(w.agents.ate[0], MEAT as i8);
    w.shrink_pile(t, 1.2);
    w.eat(0, t);
    assert_eq!(w.agents.ate[0], 0);
}

/// The hundred tiles of wood that lie closest together on an island without people.
fn a_wood(seed: u64) -> (World, Vec<usize>) {
    let w = World::new(Settings { w: 64, h: 64, founders: 0, parts: EVERYTHING }, seed);
    let all: Vec<usize> = (0..w.map.kind.len()).filter(|&t| w.map.kind[t] == FOREST).collect();
    assert!(all.len() > 100, "the woods are there from the first day");
    let far = |a: usize, b: usize| {
        let ((x, y), (u, v)) = (w.map.grid.place(a), w.map.grid.place(b));
        (x - u).pow(2) + (y - v).pow(2)
    };
    let around = |c: usize| {
        let mut near = all.clone();
        near.sort_by_key(|&t| far(c, t));
        near.truncate(100);
        near
    };
    let middle = all.iter().min_by_key(|&&c| far(c, around(c)[99])).copied().unwrap();
    let near = around(middle);
    (w, near)
}

/// How much of it is left after four years in which so many loads were taken from it every day.
fn left_of(clears: bool, loads: f64, stumps: bool) -> f64 {
    let (mut w, here) = a_wood(3);
    w.stumps = stumps;
    for tick in 0..4 * YEAR {
        if loads > 0.0 && tick % 8 == 0 {
            let has = |t: usize| w.tiles.trees[t];
            let grown = here.iter().copied().filter(|&t| has(t) > A_WOOD);
            let next = match clears {
                true => here.iter().copied().find(|&t| has(t) > TWIGS),
                false => grown.max_by(|&a, &b| has(a).total_cmp(&has(b))),
            };
            if let Some(t) = next {
                w.fell(t, loads * 8.0 / DAY as f64);
            }
        }
        w.step(&[]);
    }
    here.iter().map(|&t| w.tiles.trees[t]).sum::<f64>() / 100.0
}

#[test]
fn a_wood_stays_where_nobody_cuts_or_where_trees_are_spared_and_not_where_all_are_taken() {
    let (alone, spared, cleared) = (left_of(false, 0.0, false), left_of(false, 40.0, false), left_of(true, 40.0, false));
    assert!(alone > 0.75, "{alone}");
    assert!(spared > 0.6, "{spared}");
    assert!(cleared < 0.5 * spared, "{cleared}");
    let sprouts = left_of(true, 40.0, true);
    assert!(sprouts > 1.3 * cleared, "{sprouts} {cleared}");
}

#[test]
fn old_trees_fall_and_what_lies_there_is_used_first() {
    let (mut w, t, n) = grove();
    w.tiles.old[n] = STANDS_DEAD;
    w.weather[0] = 0;
    w.tick = 0;
    w.renew_soil();
    let (stands, lies) = (w.tiles.trees[n], w.tiles.fallen[n]);
    assert!(stands < 0.5 && lies > 0.5 && w.tiles.old[n] < 0.5);
    w.fell(t, 1.0);
    assert_eq!(w.tiles.trees[n], stands);
    assert!((lies - w.tiles.fallen[n] - 1.0 / LOADS_EACH).abs() < 1e-9);
}

#[test]
fn a_fire_burns_a_log_wherever_it_comes_from() {
    let burnt = |saves: bool| {
        let (mut w, t, n) = grove();
        w.saves_wood = saves;
        w.agents.load[0] = 0.0;
        let mut fed = 0.0;
        while fed < 2.0 {
            w.agents.worked[0] = false;
            w.kindle(0, t);
            fed += w.agents.worked[0] as u8 as f64;
        }
        ((1.0 - w.tiles.trees[n]) * LOADS_EACH / fed, w.tiles.fire[t] > 0)
    };
    let (log, burns) = burnt(true);
    assert!(burns && (log - 1.0 / LOGS).abs() < 0.02, "{log}");
    assert!(burnt(false).0 > 0.99);
}

#[test]
fn a_stump_puts_out_shoots_for_a_while_where_no_seed_gets_to() {
    let grows = |stumps: bool, later: i32| {
        let (mut w, t, n) = grove();
        (w.stumps, w.spares_young) = (stumps, false);
        w.map.woodland[n] = true;
        w.tick = 0;
        while w.map.wood_at(t) {
            w.fell(t, 0.5);
        }
        w.set_trees(n, 0.0);
        w.tick = later;
        w.renew_soil();
        w.tiles.trees[n] > 0.0
    };
    assert!(grows(true, YEAR));
    assert!(!grows(true, 2 * YEAR));
    assert!(!grows(false, YEAR));
}

#[test]
fn young_trees_are_left_and_are_a_wood_again_within_a_year() {
    let (mut w, t, n) = grove();
    while w.map.wood_at(t) {
        w.fell(t, 0.1);
    }
    let left = w.tiles.trees[n];
    assert!(left < SPARED && left > SPARED - 0.06, "{left}");
    w.map.woodland[n] = true;
    for tick in (0..YEAR).step_by(SOIL_EVERY as usize) {
        w.tick = tick;
        w.renew_soil();
    }
    assert!(w.tiles.trees[n] > A_WOOD, "{}", w.tiles.trees[n]);
}
