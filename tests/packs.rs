//! What the world promises about the pack in which people take food and water along.

use isosim_engine::agent::hands::Food;
use isosim_engine::agent::weapons::Craft;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;

/// A summer morning, a grown person who is well, and bare dry ground with no water beside it.
fn morning() -> (World, usize, usize) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 60, parts: EVERY_PART }, 901);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 60;
    w.weather = [0, 0];
    w.step(&vec![REST; w.agents.len()]);
    // Nor does it nurse anybody.
    let nurses = |w: &World, i: usize| {
        (0..w.agents.len()).any(|k| w.agents.age[k] < NURSING && w.mother_near(k) == Some(i))
    };
    let i = (0..w.agents.len())
        .find(|&i| {
            w.agents.age[i] >= 20 * LIFE_YEAR
                && w.agents.age[i] < 30 * LIFE_YEAR
                && w.agents.energy[i] > 0.0
                && w.agents.pregnant[i] == 0
                && !nurses(&w, i)
        })
        .unwrap();
    let t = (0..w.map.kind.len()).find(|&t| is_bare(&w, i, t)).unwrap();
    put(&mut w, i, t);
    (w, i, t)
}

fn is_bare(w: &World, i: usize, t: usize) -> bool {
    w.map.kind[t] == GRASS
        && w.home_on(t).is_none()
        && w.tiles.work[t] < 0
        && w.drinks_from(i, t).is_none()
        && w.tiles.plant_at[t] < 0
        && w.tiles.pile[t] <= 0.0
        && !w.map.reeds_at(t)
        && !w.map.trees_at(t)
}

fn put(w: &mut World, i: usize, t: usize) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    let a = &mut w.agents;
    (a.held[i], a.held_look[i], a.load[i], a.asleep[i], a.tired[i], a.poison[i], a.sick[i]) =
        (0.0, -1, 0.0, 0, 0.0, 0.0, 0);
    (a.water[i], a.energy[i], a.gut[i], a.broth[i], a.tool[i]) =
        (WATER_FULL, a.cap[i], 0.0, 0.0, 1.0);
    w.look_around();
}

fn does(w: &mut World, i: usize, act: u8) {
    let mut acts = vec![REST; w.agents.len()];
    acts[i] = act;
    w.step(&acts);
}

fn meat(amount: f64) -> Food {
    Food { look: MEAT, amount, toxin: 0.0, bitter: 0.0, foul: 0.0, dry: 0.0 }
}

#[test]
fn a_hide_makes_a_pack_and_what_it_holds_keeps_its_bearer_going_far_from_water() {
    let (mut w, i, t) = morning();
    w.lay_for(t, meat(1.0), isosim_engine::world::owners::Whose::Nobody);
    w.agents.shield[i] = 1.0;
    w.agents.makes[i] = 1 + Craft::Pack as u8;
    assert_eq!(w.craft(i, t), Some(Craft::Pack));
    for _ in 0..8 {
        does(&mut w, i, MAKE);
    }
    assert!(w.has_pack(i) && w.agents.pack[i] > 0.95);
    // What lies there goes into it, and nothing is made of nothing.
    let before = w.tiles.pile[t];
    does(&mut w, i, PACK_UP);
    let packed = w.agents.pack_food[i];
    assert!(
        packed > 0.5
            && packed <= w.pack_holds(i) + 1e-9
            && packed + w.tiles.pile[t] <= before + 1e-9,
        "{packed} of {before}"
    );
    // It drinks and eats while it goes on with what it is at, as soon as it gets low.
    w.agents.skin[i] = 20.0;
    w.agents.water[i] = 0.5 * WATER_FULL;
    w.agents.energy[i] = 0.5 * w.agents.cap[i];
    does(&mut w, i, REST);
    assert!(w.agents.water[i] > 55.0 && w.agents.skin[i] < 13.0);
    assert!(w.agents.pack_food[i] < packed && w.agents.broth[i] > 0.0);
}

#[test]
fn whoever_drinks_at_the_water_fills_the_skin_too() {
    let (mut w, i, _) = morning();
    let shore = (0..w.map.kind.len())
        .find(|&t| {
            w.map.kind[t] > FRESH
                && w.home_on(t).is_none()
                && !w.tiles.wet[t]
                && w.drinks_from(i, t).is_some()
        })
        .unwrap();
    put(&mut w, i, shore);
    (w.agents.pack[i], w.agents.water[i]) = (1.0, 80.0);
    w.begin_goal(i, WATER, shore, None);
    for _ in 0..12 {
        let Do::Act(act) = w.pursue(i) else { break };
        does(&mut w, i, act);
    }
    assert!(
        w.agents.water[i] > 90.0 && w.agents.skin[i] >= 0.85 * w.skin_holds(i),
        "{}",
        w.agents.skin[i]
    );
}

#[test]
fn a_pack_goes_to_the_children_and_without_packs_nobody_has_one() {
    let (mut w, i, t) = morning();
    let j = (0..w.agents.len())
        .find(|&j| j != i && w.agents.energy[j] > 0.0 && w.agents.age[j] >= ADULT)
        .unwrap();
    put(&mut w, j, t);
    w.agents.house[j] = w.agents.house[i];
    (w.agents.pack[i], w.agents.skin[i], w.agents.pack[j]) = (0.8, 30.0, 0.0);
    w.die(i, OLD);
    assert!(w.agents.pack[i] == 0.0 && w.agents.pack[j] == 0.8 && w.agents.skin[j] > 20.0);
    w.has_packs = false;
    w.agents.makes[j] = 1 + Craft::Pack as u8;
    w.agents.held_look[j] = MEAT as i8;
    w.agents.held[j] = 1.0;
    assert!(!w.has_pack(j) && w.craft(j, t) != Some(Craft::Pack));
}
