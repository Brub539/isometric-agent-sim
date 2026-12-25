//! What the world promises about animals beside people.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::plants::{Seed, FIRST};

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

fn world(without: u32, seed: u64) -> World {
    let set = Settings { w: 64, h: 64, founders: 0, parts: EVERYTHING & !without };
    World::new(set, seed)
}

/// One grown grazer alone on a tile of grass, on level ground, with a full-grown plant that somebody tended so well.
fn garden(without: u32, care: f64) -> (World, usize, usize) {
    (1..).find_map(|seed| garden_on(seed, without, care)).unwrap()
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
        w.has_grass(t)
            && around.all(|n| {
                n.is_some_and(|n| w.map.kind[n] > FRESH && w.map.level[n] == w.map.level[t])
            })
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
        let (mut w, a, f) = garden(without, 1.0);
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
    };
    assert!(comes(0, false), "it comes");
    assert!(!comes(0, true), "a fence stops it");
}
