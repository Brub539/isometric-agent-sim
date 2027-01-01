//! What the world promises about animals beside people.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::plants::{FIRST, Seed};

/// People are all alike here, unless a test is about how they differ.
const EVERYTHING: u32 = EVERY_PART & !NATURE;

fn world(without: u32, seed: u64) -> World {
    let set = Settings { w: 64, h: 64, founders: 8, parts: EVERYTHING & !without };
    World::new(set, seed)
}

/// One grown grazer alone on a tile of grass, on level ground, with a full-grown plant that somebody tended so well.
fn garden(without: u32, care: f64) -> (World, usize, usize) {
    (1..).find_map(|seed| garden_on(seed, without, care)).unwrap()
}

/// Gardens on several islands.
fn gardens(without: u32, care: f64) -> impl Iterator<Item = (World, usize, usize)> {
    (1..).filter_map(move |seed| garden_on(seed, without, care)).take(5)
}

fn garden_on(seed: u64, without: u32, care: f64) -> Option<(World, usize, usize)> {
    let mut w = world(without, seed);
    let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
    for b in (0..w.animals.len()).filter(|&b| b != a) {
        w.animals.food[b] = 0.0;
    }
    let flat = |&t: &usize| {
        let (x, y) = w.map.grid.place(t);
        let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy)));
        let mut around = around.map(|(x, y)| w.map.grid.tile(x, y));
        w.has_grass(t) && around.all(|n| n.is_some_and(|n| w.map.kind[n] > FRESH && w.map.level[n] == w.map.level[t]))
    };
    let t = (0..w.map.kind.len()).find(flat)?;
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(t);
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    w.sprout(t, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 1.0, FIRST);
    let f = w.tiles.plant_at[t] as usize;
    w.plants.care[f] = care;
    w.animals.food[a] = 50.0;
    Some((w, a, f))
}

#[test]
fn grazers_eat_gardens_and_leave_wild_plants() {
    let eaten = |without: u32, care: f64| {
        let (mut w, a, f) = garden(without, care);
        for _ in 0..20 {
            // It stays where the plant is.
            w.animals.mode[a] = 2;
            w.animals.clock[a] = 5;
            w.move_animals();
        }
        1.0 - w.plants.biomass[f]
    };
    assert!(eaten(0, 1.0) > 0.1);
    assert!(eaten(0, 0.2) < 0.5 * eaten(0, 1.0));
    assert_eq!((eaten(0, 0.0), eaten(HERDS, 1.0)), (0.0, 0.0));
}

#[test]
fn a_hungry_grazer_is_drawn_to_a_garden_and_a_fence_stops_it() {
    let comes = |without: u32, fence: bool| {
        gardens(without, 1.0).any(|(mut w, a, f)| {
            let t = w.plants.tile[f] as usize;
            let (x, y) = w.map.grid.place(t);
            if fence {
                let mut around = vec![];
                w.map.grid.sides(t, |n| around.push(n));
                for n in around {
                    w.pile_up(n, 1.0, 0.0, false, None);
                }
            }
            // Four tiles away, on whichever side one can walk.
            let far = [(4, 0), (-4, 0), (0, 4), (0, -4)];
            far.iter().any(|(dx, dy)| {
                let Some(from) = w.map.grid.tile(x + dx, y + dy) else { return false };
                if w.map.kind[from] <= FRESH {
                    return false;
                }
                (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(from);
                (0..60).any(|_| {
                    w.tick += 1;
                    w.move_animals();
                    w.animal_tile(a) == t
                })
            })
        })
    };
    assert!(comes(0, false), "it comes");
    assert!(!comes(0, true), "a fence stops it");
}

/// Puts one grown person beside the grazer, and nobody else on the island.
fn beside(w: &mut World, a: usize) -> usize {
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    for j in (0..w.agents.len()).filter(|&j| j != i) {
        w.agents.energy[j] = 0.0;
    }
    w.agents.genes[i] = [0.5; N_GENES];
    w.resize(i);
    w.agents.energy[i] = 0.5 * w.agents.cap[i];
    (w.agents.x[i], w.agents.y[i]) = (w.animals.x[a], w.animals.y[a]);
    w.agents.held_look[i] = -1;
    w.agents.held[i] = 0.0;
    w.look_around();
    i
}

#[test]
fn only_a_calm_one_in_milk_can_be_milked_and_it_costs_her() {
    let (mut w, a, _) = garden(0, 0.0);
    let i = beside(&mut w, a);
    assert!(w.milch(i).is_none(), "she has no young");
    w.animals.milk[a] = 100;
    assert!(w.milch(i).is_none(), "she is wild");
    w.animals.calm[a] = 1.0;
    w.animals.food[a] = 50.0;
    let mut fed = 0.0;
    while w.milch(i).is_some() {
        let before = (w.agents.broth[i], w.animals.food[a]);
        w.milk(i);
        fed += w.agents.broth[i] - before.0;
        assert!(w.agents.broth[i] - before.0 < before.1 - w.animals.food[a], "nothing is free");
    }
    assert!(fed > 8.0 && w.animals.food[a] >= MILK_FLOOR);
}

#[test]
fn a_grazer_gets_used_to_people_who_do_it_no_harm() {
    let (mut w, a, _) = garden(0, 0.0);
    let i = beside(&mut w, a);
    // Near, but further off than it runs from.
    w.agents.x[i] += 4.5;
    for _ in 0..3 * DAY {
        (w.agents.water[i], w.agents.tired[i]) = (WATER_FULL, 0.0);
        (w.animals.food[a], w.agents.asleep[i]) = (50.0, 0);
        (w.agents.x[i], w.agents.y[i]) = (w.animals.x[a] + 4.5, w.animals.y[a]);
        w.agents.energy[i] = 0.5 * w.agents.cap[i];
        w.step(&vec![REST; w.agents.len()]);
    }
    let used = w.animals.calm[a];
    assert!(used > 0.3, "{used}");
    w.alarm(a);
    assert_eq!(w.animals.calm[a], 0.0, "one blow undoes it");
}

/// Whatever grazers eat and drop, nothing is made out of nothing.
#[test]
fn dung_is_what_was_taken_from_the_ground_elsewhere() {
    let (mut w, a, f) = garden(0, 0.0);
    w.uproot(f);
    let all = |w: &World| {
        w.tiles.rich.iter().sum::<f64>() + w.tiles.dung.iter().sum::<f64>() + w.animals.waste.iter().sum::<f64>()
    };
    let before = all(&w);
    for _ in 0..400 {
        w.move_animals();
    }
    assert!((all(&w) - before).abs() < 1e-9);
    assert!(w.tiles.dung.iter().sum::<f64>() > 0.005);
    let t = (0..w.tiles.dung.len()).max_by(|&t, &u| w.tiles.dung[t].total_cmp(&w.tiles.dung[u]));
    let (t, i) = (t.unwrap(), beside(&mut w, a));
    w.tiles.dung[t] = 0.2;
    let before = all(&w);
    while w.finds_dung(i, t) {
        w.gather_dung(i, t);
    }
    assert!((all(&w) + w.agents.dung[i] - before).abs() < 1e-9 && w.agents.dung[i] > 0.15);
}

#[test]
fn dung_dug_into_a_garden_makes_its_soil_rich() {
    let (mut w, a, f) = garden(0, 0.5);
    let (i, t) = (beside(&mut w, a), w.plants.tile[f] as usize);
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    (w.agents.dung[i], w.tiles.rich[t], w.plants.biomass[f]) = (0.2, 0.3, 0.5);
    for _ in 0..4 {
        w.farm(i, t);
    }
    assert!(w.agents.dung[i] < 1e-9 && w.tiles.rich[t] > 0.35, "{}", w.tiles.rich[t]);
}
