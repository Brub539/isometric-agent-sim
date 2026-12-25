//! What the world promises about animals beside people.

use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::plants::{Seed, FIRST};

const EVERYTHING: u32 = (1 << PARTS.len()) - 1;

fn world(without: u32) -> World {
    let set = Settings { w: 32, h: 32, founders: 0, parts: EVERYTHING & !without };
    World::new(set, 3)
}

/// One grown grazer alone on a tile of grass, with a full-grown plant that somebody tended so well.
fn garden(without: u32, care: f64) -> (World, usize, usize) {
    let mut w = world(without);
    let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == GRAZER).unwrap();
    for b in (0..w.animals.len()).filter(|&b| b != a) {
        w.animals.food[b] = 0.0;
    }
    let t = w.animal_tile(a);
    if w.tiles.plant_at[t] >= 0 {
        w.uproot(w.tiles.plant_at[t] as usize);
    }
    w.sprout(t, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 1.0, FIRST);
    let f = w.tiles.plant_at[t] as usize;
    w.plants.care[f] = care;
    w.animals.food[a] = 50.0;
    (w, a, f)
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
