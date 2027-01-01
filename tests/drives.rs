//! What the world promises about herds that people move together: a plan first, then places for all, and nobody called who can't
//! well leave.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::drives::{Aim, Stage, Why};
use isosim_engine::world::pens::Pen;
use isosim_engine::world::squares::Plot;

const WIDE: i32 = 26;
const DEEP: i32 = 16;

/// Level grass, and nobody around but i, who has a home at one end of it and feels well.
fn meadow() -> (World, usize, impl Fn(i32, i32) -> usize) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 8, parts: EVERY_PART & !NATURE }, 5);
    w.set_chain(true);
    let (x0, y0) = (18, 24);
    let grid = w.map.grid;
    let at = move |x: i32, y: i32| grid.tile(x0 + x, y0 + y).unwrap();
    for a in 0..w.animals.len() {
        w.animals.food[a] = 0.0;
    }
    for i in 1..w.agents.len() {
        w.agents.energy[i] = 0.0;
    }
    for t in (-2..DEEP + 2).flat_map(|y| (-2..WIDE + 2).map(move |x| (x, y))).map(|(x, y)| at(x, y))
    {
        if let Ok(f) = usize::try_from(w.tiles.plant_at[t]) {
            w.uproot(f);
        }
        w.map.kind[t] = GRASS;
        w.map.level[t] = 3;
        (w.map.flowx[t], w.map.flowy[t]) = (0.0, 0.0);
        (w.tiles.trees[t], w.tiles.wet[t], w.tiles.grass[t], w.tiles.rich[t], w.tiles.moist[t]) =
            (0.0, false, 0.8, 0.6, 0.6);
    }
    // Nothing grows anywhere else that is worth a walk.
    for f in 0..w.plants.len() {
        if w.plants.biomass[f] > 0.0 {
            w.uproot(f);
        }
    }
    // No river comes back to its old bed.
    let dry: Vec<u32> =
        (0..w.map.kind.len()).filter(|&t| w.map.kind[t] == GRASS).map(|t| t as u32).collect();
    let spare = (0..w.map.kind.len())
        .find(|&t| w.map.kind[t] == FRESH && w.map.pool[t] >= 0)
        .unwrap() as u32;
    for pool in &mut w.map.pools {
        pool.tiles.retain(|t| dry.binary_search(t).is_err());
        if pool.tiles.is_empty() {
            pool.tiles.push(spare);
        }
    }
    w.look_again();
    w.harvests = true;
    w.wonders = 0;
    w.tick = YEAR / 8 / DAY * DAY + 100;
    let i = 0;
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(3, 3));
    w.agents.age[i] = 2 * ADULT;
    let plot = w.plot_for(A_HUT, at(3, 2), 0);
    w.put_up(A_HUT, plot).unwrap();
    let h = w.home_on(at(3, 2)).unwrap();
    (w.homes.owner[h], w.homes.house[h], w.agents.home[i]) =
        (w.agents.uid[i], w.agents.house[i], at(3, 2) as i32);
    w.look_around();
    (w, i, at)
}

pub(super) fn animal(w: &mut World, t: usize) -> usize {
    let a = (0..w.animals.len()).find(|&a| w.animals.food[a] <= 0.0).unwrap();
    w.animals.clear(a);
    let b = &mut w.animals;
    (b.kind[a], b.age[a], b.food[a], b.uid[a]) = (GRAZER, 3000, 90.0, 900_000 + a as i32);
    (b.x[a], b.y[a]) = w.map.grid.centre(t);
    (b.range_x[a], b.range_y[a]) = (b.x[a], b.y[a]);
    a
}

/// A meadow with four who feel well, and three wild cattle at its far end.
fn herd() -> (World, impl Fn(i32, i32) -> usize, Vec<usize>) {
    let (mut w, i, at) = meadow();
    w.drives = true;
    for j in 0..4 {
        (w.agents.x[j], w.agents.y[j]) = w.map.grid.centre(at(4 + j as i32, 5));
        (w.agents.age[j], w.agents.house[j]) = (2 * ADULT, w.agents.house[i]);
        (w.agents.energy[j], w.agents.water[j]) = (0.9 * w.agents.cap[j], WATER_FULL);
        (w.agents.tired[j], w.agents.hurt[j], w.agents.female[j]) = (0.0, 0.0, false);
        w.agents.asleep[j] = 0;
    }
    let cattle = (0..3).map(|k| animal(&mut w, at(19 + k, 8))).collect();
    w.look_around();
    (w, at, cattle)
}

/// A tick in which everybody goes on with what they are at, and stays well.
fn live(w: &mut World) {
    let mut acts = vec![REST; w.agents.len()];
    for i in 0..4 {
        let a = &mut w.agents;
        (a.energy[i], a.water[i], a.tired[i]) = (0.9 * a.cap[i], WATER_FULL, 0.0);
        if a.goal_at[i] >= 0 {
            if let Do::Act(act) = w.pursue(i) {
                acts[i] = act;
            }
        }
    }
    w.step(&acts);
    // No calves here.
    w.animals.food[3..].fill(0.0);
}

fn middle(w: &World, all: &[usize]) -> (f64, f64) {
    let n = all.len() as f64;
    (
        all.iter().map(|&a| w.animals.x[a]).sum::<f64>() / n,
        all.iter().map(|&a| w.animals.y[a]).sum::<f64>() / n,
    )
}

#[test]
fn a_herd_is_driven_from_where_it_is_to_where_it_should_be() {
    let (mut w, at, cattle) = herd();
    let goal = at(5, 12);
    let q = w.send_drive(middle(&w, &cattle), goal).unwrap();
    let plan = w.plans[q].as_ref().unwrap();
    assert_eq!((plan.aim, plan.to, plan.hands.len()), (Aim::Place, goal, 4));
    let way = w.way_of(plan);
    assert!(way.len() > 8 && way.iter().all(|&t| w.tiles.home[t] < 0), "no way, or through a home");
    let (gx, gy) = w.map.grid.centre(goal);
    let far = |w: &World| {
        let (x, y) = middle(w, &cattle);
        (x - gx).hypot(y - gy)
    };
    let before = far(&w);
    let mut stages = vec![];
    for _ in 0..500 {
        live(&mut w);
        let Some(plan) = w.plans[q].as_ref() else { break };
        if stages.last() != Some(&plan.stage) {
            stages.push(plan.stage)
        }
        if plan.stage == Stage::Drives {
            // Whoever drives stands behind the herd, seen from where it is to go.
            let ours = plan.herd.iter().filter(|(k, _)| cattle.contains(k)).count();
            assert!(ours > 0, "{:?} are driven, and not {cattle:?}", plan.herd);
            let (x, y) = plan.spot;
            let behind = plan
                .hands
                .iter()
                .filter(|h| (h.post.0 - gx).hypot(h.post.1 - gy) > (x - gx).hypot(y - gy) - 1.5);
            assert!(2 * behind.count() >= plan.hands.len());
        }
    }
    assert!(stages.contains(&Stage::Drives), "{stages:?}");
    assert!(far(&w) < 0.7 * before, "{} of {before}, {stages:?}, {:?}, {}", far(&w), w.drive_ends, w.tick);
}

#[test]
fn nobody_sets_out_where_it_makes_no_sense() {
    let (mut w, at, cattle) = herd();
    let there = middle(&w, &cattle);
    assert_eq!(w.send_drive((there.0 - 12.0, there.1), at(5, 12)), Err(Why::NotSeen));
    // Two are too few.
    (w.agents.hurt[2], w.agents.hurt[3]) = (0.9, 0.9);
    assert_eq!(w.send_drive(there, at(5, 12)), Err(Why::TooFew));
    (w.agents.hurt[2], w.agents.hurt[3]) = (0.0, 0.0);
    // A ditch around them that none of them swims.
    for (x, y) in (15..26)
        .flat_map(|x| (4..13).map(move |y| (x, y)))
        .filter(|&(x, y)| x == 15 || x == 25 || y == 4 || y == 12)
    {
        let t = at(x, y);
        (w.map.kind[t], w.map.level[t]) = (ROCK, 9);
    }
    w.look_again();
    assert!(w.send_drive(there, at(5, 12)).is_err());
    assert!(w.plans.iter().flatten().next().is_none());
    w.drives = false;
    assert_eq!(w.send_drive(there, at(5, 12)), Err(Why::NoPen));
}

#[test]
fn women_who_may_bear_a_child_are_not_called() {
    let (mut w, ..) = herd();
    for j in 0..4 {
        w.agents.goal[j] = EXPLORE;
    }
    assert!((0..4).all(|j| w.has_time_to_drive(j)));
    w.agents.female[1] = true;
    assert!(!w.has_time_to_drive(1));
    w.agents.age[1] = FERTILE_END + 1;
    assert!(w.has_time_to_drive(1));
    w.agents.mate[2] = 3;
    assert!(!w.has_time_to_drive(2));
}

#[test]
fn a_small_pen_will_do_where_there_is_no_room_for_a_large_one() {
    let sizes: Vec<i32> = PEN_SIZES.iter().map(|[wide, deep]| (wide - 2) * (deep - 2)).collect();
    assert!(sizes.windows(2).all(|s| s[0] > s[1]), "the largest comes first: {sizes:?}");
    let (mut w, at, _) = herd();
    let corner = w.map.grid.place(at(8, 4));
    for [wide, deep] in PEN_SIZES {
        let plot = Plot { x: corner.0, y: corner.1, wide, deep, way: 0 };
        let gate = w.map.grid.tile(corner.0 + 2, corner.1 + deep - 1).unwrap();
        w.pens.push(Pen { plot, gate, house: w.agents.house[0] });
        let p = w.pens.len() - 1;
        assert!(w.room_in_pen(p) >= 2, "{wide} by {deep}: {}", w.room_in_pen(p));
        assert!(w.before_gate(p).is_some());
        w.pens.pop();
    }
}

#[test]
fn people_hunt_together_only_where_that_is_switched_on() {
    for hunts in [false, true] {
        let (mut w, _, cattle) = herd();
        w.hunts = hunts;
        for j in 0..4 {
            w.agents.goal[j] = EXPLORE;
        }
        let t = w.animal_tile(cattle[0]);
        w.order(0, CHASE, t, Some(cattle[0]));
        w.agents.ordered[0] = false;
        for _ in 0..6 {
            live(&mut w);
        }
        let plan = w.plans.iter().flatten().next();
        assert_eq!(plan.is_some(), hunts);
        assert!(plan.is_none_or(|p| p.aim == Aim::Kill && p.hands.iter().any(|h| h.waits)));
    }
}

#[test]
fn a_family_with_more_cattle_than_it_needs_gives_one_to_those_who_have_none() {
    let (mut w, at, _) = herd();
    let (giver, taker) = (0, 3);
    let new = w.agents.house[giver] + 1_000;
    w.agents.house[taker] = new;
    let plot = w.plot_for(A_HUT, at(12, 2), 0);
    w.put_up(A_HUT, plot).unwrap();
    let h = w.home_on(at(12, 2)).unwrap();
    (w.homes.owner[h], w.homes.house[h]) = (w.agents.uid[taker], new);
    w.agents.home[taker] = at(12, 2) as i32;
    (w.agents.village[giver], w.agents.village[taker]) = (1, 1);
    let own: Vec<usize> = (0..WANTS_CATTLE).map(|k| animal(&mut w, at(2 + k as i32, 6))).collect();
    for &k in &own {
        (w.animals.owner[k], w.animals.calm[k]) = (w.agents.house[giver], 1.0);
    }
    w.farms = true;
    w.tick = w.tick / SEES_TO_FARM * SEES_TO_FARM;
    w.look_around();
    w.see_to_farms();
    assert_eq!(w.given, 0, "it has no more than it needs");
    let calf = animal(&mut w, at(6, 6));
    (w.animals.owner[calf], w.animals.calm[calf], w.animals.age[calf]) =
        (w.agents.house[giver], 1.0, GIVEN_FROM - 1);
    w.animals.age[own[1]] = 3100;
    w.look_around();
    w.see_to_farms();
    // The oldest goes, as it can work soonest, and only one.
    assert_eq!((w.given, w.animals.owner[own[1]]), (1, new));
    w.see_to_farms();
    assert_eq!(w.given, 1);
    // When the giver's family has died out the neighbour takes on the rest of its herd.
    (0..3).for_each(|j| w.agents.energy[j] = 0.0);
    w.step(&vec![REST; w.agents.len()]);
    while w.tick % SEES_TO_FARM != 1 {
        w.agents.energy[taker] = 0.9 * w.agents.cap[taker];
        w.step(&vec![REST; w.agents.len()]);
    }
    assert_eq!(w.handed_down, 1);
    assert!(own.iter().chain([&calf]).all(|&k| w.animals.owner[k] == new));
}
