//! What the hours of a trade promise: work, a break, free time, an evening at home and a watch by night.

use super::jobs::{board, open};
use super::owners::{a_well, hut};
use isosim_engine::constants::*;
use isosim_engine::goals::hours::{has_hours, Habits, Turn};
use isosim_engine::goals::services::Services;
use isosim_engine::goals::steady::Steady;
use isosim_engine::simulation::World;

const ALL: Services = Services { food: false, water: false, graves: false, days: true };

/// A village in which somebody is a mason, at this tick of a day in spring.
fn with_a_mason(at: i32) -> (World, usize, usize, usize) {
    let (mut w, t, _, planner, hand) = board(40.0);
    (w.services, w.keeping, w.habits) = (ALL, Steady::all(true), Habits::all(true));
    w.agents.trade.fill(-1);
    w.agents.mate.fill(-1);
    w.take_up_trade(hand, STONEWORK);
    hours_at(&mut w, at);
    (w, t, planner, hand)
}

/// Goes to this tick of the day, and everybody looks at their hours.
fn hours_at(w: &mut World, at: i32) {
    w.tick = YEAR / 8 / DAY * DAY;
    w.set_hours();
    w.tick += at;
}

#[test]
fn a_day_has_work_a_break_and_free_time() {
    let (mut w, _, planner, hand) = with_a_mason(100);
    assert_eq!(w.turn(hand), Turn::Works);
    assert_eq!(w.turn(planner), Turn::Without, "only a trade has hours");
    let rest = w.agents.works_from[hand] + w.agents.rests_at[hand] + 5;
    hours_at(&mut w, rest);
    w.agents.water[hand] = 0.6 * WATER_FULL;
    assert_eq!(w.turn(hand), Turn::Rests);
    a_well(&mut w, hand);
    w.agents.energy[hand] = w.agents.cap[hand];
    assert_eq!(w.turn(hand), Turn::Works, "who has had enough goes back to work");
    hours_at(&mut w, 470);
    assert_eq!(w.turn(hand), Turn::Off);
    w.habits = Habits::default();
    assert_eq!(w.turn(hand), Turn::Without, "and nobody has any where they are switched off");
}

#[test]
fn nobody_leaves_work_for_a_bite_that_can_wait_but_hunger_cannot() {
    let (mut w, _, _, hand) = with_a_mason(100);
    let here = w.tile(hand);
    w.begin_goal(hand, MEAL, here, None);
    a_well(&mut w, hand);
    assert!(w.can_wait_for_break(hand));
    w.agents.energy[hand] = 0.3 * w.agents.cap[hand];
    w.agents.broth[hand] = 0.0;
    assert!(!w.can_wait_for_break(hand));
}

#[test]
fn a_day_is_longer_where_much_waits_and_shorter_for_the_old_and_where_nothing_does() {
    let (mut w, t, planner, hand) = with_a_mason(100);
    let short = w.agents.works_long[hand];
    let at = open(&w, t);
    let job = |w: &mut World| w.offer_work(planner, MASON, at, None, 1.0, false, 1).unwrap();
    job(&mut w);
    hours_at(&mut w, 0);
    let usual = w.agents.works_long[hand];
    job(&mut w);
    hours_at(&mut w, 0);
    let long = w.agents.works_long[hand];
    assert!(short < usual && usual < long);
    w.agents.age[hand] = GROWN_OLD;
    hours_at(&mut w, 0);
    assert!(w.agents.works_long[hand] < long);
}

#[test]
fn in_the_evening_people_go_home_unless_something_cannot_wait() {
    let (mut w, _, _, hand) = with_a_mason(EVENING + 5);
    hut(&mut w, hand);
    let home = w.tile(hand) as i32;
    w.agents.home[hand] = home;
    (w.agents.x[hand], w.agents.y[hand]) = w.map.grid.centre(home as usize + 3);
    w.look_again();
    a_well(&mut w, hand);
    w.agents.energy[hand] = w.agents.cap[hand];
    assert!(w.is_home_by_dark(hand, DONE, false));
    assert_eq!((w.agents.goal[hand], w.agents.goal_at[hand]), (IDLE, home), "it sits at home");
    w.tick += 480 - EVENING;
    assert!(w.is_home_by_dark(hand, DONE, false));
    assert_eq!(w.agents.goal[hand], NAP, "and sleeps once it is dark");
    // A child that has to be fed, and thirst, come first.
    w.begin_goal(hand, FEED, home as usize, None);
    assert!(!w.is_home_by_dark(hand, CALLED, true));
    w.agents.water[hand] = 0.2 * WATER_FULL;
    w.begin_goal(hand, WATER, home as usize, None);
    assert!(!w.is_home_by_dark(hand, IN_NEED, true));
    a_well(&mut w, hand);
    assert!(w.is_home_by_dark(hand, DONE, true), "but not when it has enough");
}

#[test]
fn guards_take_turns_through_the_night() {
    let (mut w, _, planner, hand) = with_a_mason(300);
    w.villages.grown[0] = WATCHED_FROM;
    for i in [planner, hand] {
        a_well(&mut w, i);
        w.take_up_trade(i, GUARDING);
    }
    w.set_watch();
    assert!(!w.agents.on_watch.iter().any(|&on| on), "nobody by day");
    let mut who = vec![];
    for at in [NIGHTFALL + 10, DAY - 10] {
        hours_at(&mut w, at);
        w.set_watch();
        let on: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.on_watch[i]).collect();
        assert_eq!(on.len(), 1);
        assert_eq!(w.agents.goal[on[0]], GUARD);
        who.push(on[0]);
    }
    assert_ne!(who[0], who[1], "one until midnight and the other until dawn");
    w.tick += 20;
    w.set_watch();
    assert!(!w.agents.on_watch.iter().any(|&on| on));
}

#[test]
fn each_trade_has_its_break_within_its_hours_and_works_by_daylight() {
    for (trade, h) in HOURS.iter().enumerate().filter(|h| has_hours(h.0)) {
        let to = h.from + h.long;
        let breaks =
            h.rests - BREAKS_APART > h.from && h.rests + BREAKS_APART + A_BREAK <= to + MUCH_TO_DO;
        assert!(breaks && to + MUCH_TO_DO <= 480, "{}", TRADE_NAMES[trade]);
    }
}
