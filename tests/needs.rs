//! What the world promises about what a body needs for a day, and how much more hard work takes.

use isosim_engine::constants::*;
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

#[test]
fn a_day_at_rest_takes_three_litres_and_what_a_body_burns_in_a_day() {
    let (mut w, i, _) = morning();
    let (mut water, mut energy) = (0.0, 0.0);
    for _ in 0..20 {
        let before = (w.agents.water[i], w.agents.energy[i]);
        does(&mut w, i, REST);
        water += before.0 - w.agents.water[i];
        energy += before.1 - w.agents.energy[i];
    }
    let day = DAY as f64 / 20.0;
    // A full body holds 9 litres.
    let litres = 9.0 * water * day / WATER_FULL;
    assert!((2.9..4.5).contains(&litres), "{litres} litres");
    // 63 units are 73 W for a day; genes and thinking add to it.
    let rest = energy * day / w.agents.mass[i].powf(0.75);
    assert!((60.0..130.0).contains(&rest), "{rest} units");
}

#[test]
fn breaking_rock_takes_more_than_hoeing_and_hoeing_more_than_rest() {
    let (mut w, i, _) = morning();
    let more = [MAKE, FARM, HEW, CUT].map(|act| w.toil(i, act, WORK_COST));
    assert!(
        more[0] == 0.0 && more[0] < more[1] && more[1] < more[2] && more[2] < more[3],
        "{more:?}"
    );
    w.toils = false;
    assert_eq!(w.toil(i, CUT, WORK_COST), 0.0);
}
