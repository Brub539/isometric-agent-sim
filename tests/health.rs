//! What pots and healers promise.

use super::cores::place;
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::simulation::World;
use isosim_engine::world::Kind;

const ROOTS: Food = Food { look: 0, amount: 1.0, toxin: 0.8, bitter: 0.0, dry: 0.0, foul: 0.0 };

/// A village of three where everything of this front is open.
fn healthy() -> (World, usize, usize) {
    let (mut w, t, v) = place();
    (w.pots, w.healers, w.has_planners) = (true, true, false);
    while w.light() < 0.9 {
        w.tick += 10;
    }
    (w, t, v)
}

fn well(w: &mut World, i: usize) {
    super::owners::a_well(w, i);
    (w.agents.tired[i], w.agents.asleep[i]) = (0.0, 0);
}

/// Everybody goes on with what they are at, for so many ticks. Says what happened.
fn goes_on(w: &mut World, ticks: usize, mut each: impl FnMut(&mut World)) -> Vec<(Kind, i32, i32)> {
    let mut all = vec![];
    for _ in 0..ticks {
        each(w);
        let mut acts = vec![REST; w.agents.len()];
        for i in 0..acts.len() {
            if w.agents.energy[i] > 0.0 && w.agents.goal_at[i] >= 0 && w.agents.asleep[i] <= 0 {
                match w.pursue(i) {
                    Do::Act(act) => acts[i] = act,
                    end => {
                        w.job_ends(i, end == Do::Done);
                        w.agents.goal_at[i] = -1;
                    }
                }
            }
        }
        w.step(&acts);
        all.extend(w.events.iter().map(|e| (e.kind, e.who, e.whom)));
    }
    all
}

fn poison_of(w: &mut World, i: usize) -> f64 {
    w.agents.poison[i] = 0.0;
    w.swallow(i, ROOTS, true);
    std::mem::take(&mut w.agents.poison[i])
}

#[test]
fn a_pot_boils_most_of_the_poison_out_and_wears_out_in_a_year() {
    let (mut w, t, _) = healthy();
    let h = w.home_on(t).unwrap();
    w.homes.wood[h] = 2.0;
    let raw = poison_of(&mut w, 0);
    w.homes.pot[h] = 1.0;
    let boiled = poison_of(&mut w, 0);
    assert!((boiled / raw - (1.0 - POT_SAFER)).abs() < 1e-9, "{boiled} of {raw}");
    w.pots = false;
    assert_eq!(poison_of(&mut w, 0), raw, "switched off it is as it was");
    w.pots = true;
    for _ in 0..POT_LASTS as usize + 1 {
        w.age_homes();
    }
    assert_eq!(w.homes.pot[h], 0.0);
}

#[test]
fn whoever_sets_out_for_pots_digs_clay_burns_wood_and_every_home_gets_one() {
    let (mut w, t, _) = healthy();
    let h = w.home_on(t).unwrap();
    w.homes.wood[h] = 1.0;
    w.agents.home[0] = t as i32;
    // Water three steps away.
    let (x, y) = w.map.grid.place(t);
    let pool = w.map.grid.tile(x + 4, y).unwrap();
    (w.map.kind[pool], w.tiles.wet[pool], w.tiles.plant_at[pool]) = (FRESH, true, -1);
    w.begin_goal(0, COOPER, t, None);
    let all = goes_on(&mut w, 400, |w| {
        (0..3).for_each(|i| well(w, i));
    });
    let made = all.iter().find(|e| e.0 == Kind::Potted);
    assert!(made.is_some() && w.homes.pot[h] > 0.9, "{:?} clay {} baked {}", made, w.agents.clay[0], w.agents.baked[0]);
    assert!(w.homes.wood[h] < 1.0 - 0.9 * KILN_TAKES && w.agents.clay[0] == 0.0);
}

/// Somebody lies badly ill beside the store; how wounded they are when it is over, with a healer in the village or without.
fn outcome(healers: bool, herbs: f64) -> (f64, usize) {
    let (mut w, _, v) = healthy();
    (w.healers, w.pays) = (healers, 1.0);
    w.villages.grown[v] = FEWEST_TO_HEAL as i32;
    (w.agents.sick[1], w.agents.fever[1], w.agents.genes[1][RESISTANCE]) = (SICK_FOR, 1.0, 0.2);
    w.agents.trade[0] = HEALCRAFT as i8;
    w.agents.worked_at[0] = w.tick;
    w.agents.immune[0] = 10_000;
    w.agents.immune[2] = 10_000;
    w.agents.herbs[0] = herbs;
    let mut treated = 0;
    w.send_healers(v);
    for _ in 0..SICK_FOR as usize - 1 {
        if w.tick % 25 == 0 {
            w.villages.grown[v] = FEWEST_TO_HEAL as i32;
        }
        if w.agents.goal_at[0] < 0 {
            // It has its herbs, or is done with somebody: the village sends it on.
            w.agents.sent[0] = false;
            w.send_healers(v);
        }
        let all = goes_on(&mut w, 1, |w| (0..3).for_each(|i| well(w, i)));
        treated += all.iter().filter(|e| e.0 == Kind::Treated).count();
    }
    (w.agents.hurt[1], treated)
}

#[test]
fn a_healer_comes_to_the_sick_and_keeps_off_part_of_the_harm() {
    let (alone, none) = outcome(false, 0.0);
    let (bare, once) = outcome(true, 0.0);
    let (herbs, more) = outcome(true, 6.0);
    assert!(none == 0 && once > 0 && more > 0, "{none} {once} {more}");
    assert!(bare < 0.9 * alone && herbs < bare - 0.05, "{alone} {bare} {herbs}");
}

#[test]
fn herbs_at_home_help_whoever_has_somebody_awake_there() {
    let (mut w, t, _) = healthy();
    let h = w.home_on(t).unwrap();
    w.homes.herbs[h] = 2.0;
    (w.agents.home[0], w.agents.home[1]) = (t as i32, t as i32);
    (w.agents.sick[1], w.agents.fever[1]) = (SICK_FOR, 1.5);
    (w.agents.genes[1][RESISTANCE], w.agents.asleep[0], w.agents.asleep[1]) = (0.0, 5, 5);
    w.agents.home[2] = -1;
    w.run_healers();
    assert_eq!(w.homes.herbs[h], 2.0, "both are asleep");
    w.agents.asleep[0] = 0;
    w.run_healers();
    assert!(w.homes.herbs[h] == 1.0 && w.agents.cared[1] == TAKEN_AT_HOME && w.agents.cared[0] == 0.0);
    w.run_healers();
    assert_eq!(w.homes.herbs[h], 1.0, "one is enough for a while");
}

#[test]
fn only_a_village_with_healers_can_keep_herbs_at_home() {
    let (mut w, _, v) = healthy();
    // What each stage opens is tried in rise.rs.
    (w.has_planners, w.locks, w.has_stages) = (true, true, false);
    w.villages.ways[v] = FREE_WAYS;
    assert!(w.ways_left(v).contains(&HEALER_WAY) && !w.ways_left(v).contains(&HERBS_WAY) && !w.ways_left(v).contains(&POTS_WAY));
    w.villages.ways[v] |= 1 << HEALER_WAY;
    assert!(w.ways_left(v).contains(&HERBS_WAY));
    (w.pots, w.healers) = (false, false);
    assert!(!w.ways_left(v).contains(&HERBS_WAY));
}
