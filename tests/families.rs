//! What the world promises about parents and children: see world/families.rs.

use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::families::Care;
use isosim_engine::world::owners::Whose;

/// A summer morning in a lived-in village, a parent with a home, and a child of theirs of seven years that lives there.
fn family() -> (World, usize, usize, usize) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 60, parts: EVERY_PART }, 907);
    w.care = Care::ALL;
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 60;
    w.weather = [0, 0];
    w.step(&vec![REST; w.agents.len()]);
    let housed = |w: &World, i: usize| {
        usize::try_from(w.agents.home[i]).ok().filter(|&t| w.home_on(t).is_some_and(|h| w.homes.village[h] < 0 && w.homes.owner[h] == w.agents.uid[i]))
    };
    let grown = |w: &World, i: usize| w.agents.energy[i] > 0.0 && w.agents.age[i] >= 20 * LIFE_YEAR && w.agents.age[i] < 40 * LIFE_YEAR;
    let (i, t) = (0..w.agents.len()).filter(|&i| grown(&w, i)).find_map(|i| housed(&w, i).map(|t| (i, t))).unwrap();
    let j = (0..w.agents.len()).find(|&j| j != i && w.agents.energy[j] > 0.0 && w.agents.home[j] != t as i32).unwrap();
    for k in 0..w.agents.len() {
        if k != i && w.parent_of(i, k) {
            // Its own children are grown already.
            w.agents.age[k] = w.agents.age[k].max(20 * LIFE_YEAR);
            w.resize(k);
        }
    }
    let uid = w.agents.uid[i];
    let (house, village) = (w.agents.house[i], w.agents.village[i]);
    let a = &mut w.agents;
    (a.age[j], a.mother[j], a.father[j], a.mother_row[j]) = (7 * LIFE_YEAR, uid, -1, -1);
    (a.home[j], a.house[j], a.village[j]) = (t as i32, house, village);
    w.resize(j);
    for k in [i, j] {
        well(&mut w, k);
        (w.agents.x[k], w.agents.y[k]) = w.map.grid.centre(t);
    }
    w.tiles.pile[t] = 0.0;
    w.tiles.pile_look[t] = -1;
    counted(&mut w);
    (w, i, j, t)
}

fn well(w: &mut World, i: usize) {
    let a = &mut w.agents;
    (a.held[i], a.held_look[i], a.load[i], a.asleep[i], a.tired[i], a.poison[i], a.sick[i]) = (0.0, -1, 0.0, 0, 0.0, 0.0, 0);
    (a.water[i], a.energy[i], a.gut[i], a.broth[i], a.hurt[i], a.core[i]) = (WATER_FULL, a.cap[i], 0.0, 0.0, 0.0, 37.0);
    (a.job[i], a.lets_be[i]) = (-1, 0);
}

/// Lets the families be looked at, with everybody at rest.
fn counted(w: &mut World) {
    w.look_around();
    for _ in 0..FAMILIES_EVERY {
        w.step(&vec![REST; w.agents.len()]);
    }
}

fn leaves(amount: f64) -> Food {
    Food { look: 0, amount, toxin: 0.0, bitter: 0.0, foul: 0.0, dry: 0.0 }
}

#[test]
fn a_parent_brings_what_it_holds_to_its_hungry_child() {
    let (mut w, i, j, _) = family();
    assert_eq!(w.agents.brood[i], 1);
    w.agents.energy[j] = 0.3 * w.agents.cap[j];
    counted(&mut w);
    (w.agents.held[i], w.agents.held_look[i], w.agents.held_bitter[i]) = (0.6, 0, 0.0);
    assert!(w.sees_to_children(i, DONE));
    assert_eq!((w.agents.goal[i], w.agents.goal_who[i]), (FEED, w.agents.uid[j]));
    // What is bitter it keeps from the child.
    w.agents.held_bitter[i] = 0.9;
    w.agents.goal[i] = IDLE;
    assert!(!w.sees_to_children(i, DONE) || w.agents.goal[i] != FEED);
    // And who has no need of anything is left to its own.
    w.agents.held_bitter[i] = 0.0;
    w.agents.energy[j] = w.agents.cap[j];
    counted(&mut w);
    w.agents.goal[i] = IDLE;
    assert!(!w.sees_to_children(i, DONE) || w.agents.goal[i] != FEED);
}

#[test]
fn the_larder_is_for_every_mouth() {
    let (mut w, _, j, t) = family();
    let two = w.larder_lacks(t);
    w.agents.home[j] = -1;
    let one = w.larder_lacks(t);
    assert!(two > one && one > 0.0, "{two} for two, {one} for one");
    w.lay_for(t, leaves(9.0), Whose::Nobody);
    assert!(w.larder_lacks(t) <= 0.0);
    // In autumn it has to last for the winter.
    let summer = w.days_wanted();
    w.tick = (0.5 * YEAR as f64) as i32;
    assert!(w.days_wanted() > 2.0 * summer);
}

#[test]
fn whoever_has_more_children_works_longer() {
    let (mut w, i, ..) = family();
    let mut last = 0;
    for brood in 0..6 {
        w.agents.brood[i] = brood;
        let day = w.a_days_work(i);
        assert!(if brood <= CHILDREN_COUNT { day > last } else { day == last });
        last = day;
    }
    w.care = Care::NONE;
    assert_eq!(w.a_days_work(i), A_DAYS_WORK);
}

#[test]
fn a_small_child_eats_with_strangers_only_when_it_starves() {
    let (mut w, _, j, t) = family();
    w.agents.age[j] = 4 * LIFE_YEAR;
    let other = (0..w.homes.len()).find(|&h| w.homes.owner[h] >= 0 && w.homes.village[h] < 0 && w.homes.tile[h] as usize != t && !w.belongs(j, h)).unwrap();
    let there = w.homes.tile[other] as usize;
    w.lay_for(there, leaves(2.0), Whose::Nobody);
    assert!(w.others_table(j, there));
    w.agents.energy[j] = 0.2 * w.agents.cap[j];
    w.agents.broth[j] = 0.0;
    assert!(!w.others_table(j, there));
    // At home it sits down to eat as soon as it is hungry.
    w.lay_for(t, leaves(2.0), Whose::Nobody);
    assert!(w.goes_to_table(j));
    assert_eq!((w.agents.goal[j], w.agents.goal_at[j]), (MEAL, t as i32));
}

#[test]
fn a_child_without_parents_is_taken_in() {
    let (mut w, i, j, t) = family();
    w.agents.energy[i] = 0.0;
    w.agents.home[j] = -1;
    counted(&mut w);
    let who = w.agents.guardian[j];
    let k = w.row_of(who).expect("nobody took it in");
    assert!(k != i && w.minds(k, j) && w.agents.house[k] == w.agents.house[j] && w.agents.home[j] == w.agents.home[k]);
    assert!(w.agents.brood[k] >= 1);
    let _ = t;
}

#[test]
fn without_the_habit_nobody_does_any_of_it() {
    let (mut w, i, j, _) = family();
    w.care = Care::NONE;
    (w.agents.brood[i], w.agents.hungry_brood[i]) = (0, 0);
    w.agents.energy[j] = 0.3 * w.agents.cap[j];
    counted(&mut w);
    assert_eq!((w.agents.brood[i], w.agents.guardian[j]), (0, -1));
    assert!(!w.sees_to_children(i, DONE));
}
