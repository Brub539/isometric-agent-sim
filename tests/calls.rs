//! What is promised about how work is passed on: who hears of it, who is asked, what goes first, and who is fed.

use super::cores::place;
use super::owners::{a_well, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::animals::{CHASING, ROAMING};

/// A village of three by day, with homes to mend of its own, who pass on work. Returns the store and the village.
fn by_day() -> (World, usize, usize) {
    let (mut w, t, v) = place();
    w.set_passes(true);
    w.has_chores = true;
    w.pays = 1.0;
    w.lay(t, Food { amount: 60.0, ..FOOD });
    w.villages.planner[v] = w.agents.uid[0];
    w.tick = (w.tick / DAY + 1) * DAY + DAY / 2;
    assert!(w.light() > 0.5);
    for i in 0..w.agents.len() {
        w.agents.age[i] = 2 * ADULT;
        a_well(&mut w, i);
        (w.agents.heard[i], w.agents.goal_at[i], w.agents.goal[i]) = ([0; NEWS], -1, IDLE);
    }
    (w, t, v)
}

/// So many tiles from t, on the side where the island goes on the furthest.
fn off(w: &World, t: usize, far: f64) -> (f64, f64) {
    let (x, y) = w.map.grid.centre(t);
    let (wide, high) = (w.map.grid.w as f64, w.map.grid.h as f64);
    [(wide - x, (1.0, 0.0)), (x, (-1.0, 0.0)), (high - y, (0.0, 1.0)), (y, (0.0, -1.0))].into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, (dx, dy))| (x + far * dx, y + far * dy)).unwrap()
}

fn apart(w: &mut World, i: usize, t: usize, far: f64) {
    (w.agents.x[i], w.agents.y[i]) = off(w, t, far);
    w.look_around();
    w.agents.ready.fill(false); // for once nobody has somebody else in mind
}

/// The planner offers work for two on a tile so far from the store, and has for a while. Returns its row.
fn offers(w: &mut World, goal: u8, t: usize, far: i32) -> usize {
    let (x, y) = off(w, t, far as f64);
    let n = w.map.grid.tile(x as i32, y as i32).unwrap();
    let k = w.offer_work(0, goal, n, None, 1.0, false, 2).expect("it is near enough");
    w.jobs.since[k] -= 10 * ASKS_LEARNERS;
    k
}

fn hears_all(w: &mut World, i: usize) {
    (0..w.jobs.len()).for_each(|k| w.hears_of(i, k));
}

fn hear(w: &mut World) {
    w.tick = (w.tick / NEWS_EVERY + 1) * NEWS_EVERY;
    w.look_around();
    w.spread_news();
}

#[test]
fn news_of_work_goes_from_one_to_the_next() {
    let (mut w, t, _) = by_day();
    w.village_first = false; // for once they only listen
    (apart(&mut w, 0, t, 0.0), apart(&mut w, 1, t, 16.0), apart(&mut w, 2, t, 23.0));
    let k = offers(&mut w, WALL, t, 9);
    hear(&mut w);
    assert_eq!([0, 1, 2].map(|i| w.has_heard(i, k)), [true, false, false], "who is at the store knows");
    assert!(!w.can_be_hired(1, k));
    apart(&mut w, 0, t, 14.0);
    hear(&mut w);
    assert_eq!([0, 1, 2].map(|i| w.has_heard(i, k)), [true, true, false], "two who pass tell each other");
    apart(&mut w, 1, t, 21.0);
    hear(&mut w);
    assert!(w.has_heard(2, k) && w.can_be_hired(1, k));
    // The same row for something else is news again.
    w.jobs.number[k] = -1;
    let again = offers(&mut w, WALL, t, 9);
    assert_eq!(again, k);
    assert!(!w.has_heard(2, k));
}

#[test]
fn whoever_begins_work_for_several_asks_somebody_by_name() {
    let (mut w, t, _) = by_day();
    (apart(&mut w, 0, t, 0.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 3.0));
    let k = offers(&mut w, WALL, t, 2);
    hears_all(&mut w, 1);
    assert!(w.take_job(1, k));
    let asked: Vec<usize> = (0..3).filter(|&i| w.agents.asked[i] == w.jobs.number[k]).collect();
    assert_eq!(asked.len(), 1);
    let j = asked[0];
    assert_eq!((w.agents.asked_by[j], w.agents.told[1], w.agents.told_of[1]), (w.agents.uid[1], OF_WORK, w.agents.uid[j]));
    assert_eq!(w.stirred(j), Some(CALLED));
    assert!(w.answers(j, CALLED));
    assert_eq!((w.agents.job[j], w.agents.asked[j], w.jobs.taken[k]), (k as i32, -1, 2));
}

#[test]
fn whoever_stops_hands_it_on_and_the_other_goes_on() {
    let (mut w, t, _) = by_day();
    (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 1.0));
    let k = offers(&mut w, WALL, t, 2);
    w.jobs.parts[k] = 1;
    hears_all(&mut w, 1);
    assert!(w.take_job(1, k));
    w.agents.asked.fill(-1);
    w.agents.goal[2] = IDLE;
    // It has to drink.
    w.job_ends(1, false);
    w.begin_goal(1, WATER, t, None);
    w.run_jobs();
    assert_eq!((w.agents.asked[2], w.agents.asked_by[2]), (w.jobs.number[k], w.agents.uid[1]));
    assert!(w.answers(2, CALLED));
    assert_eq!(w.agents.job[2], k as i32);
}

#[test]
fn nobody_does_it_for_somebody_they_cannot_stand_nor_from_their_child() {
    for what in 0..3 {
        let (mut w, t, _) = by_day();
        (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 1.0));
        let k = offers(&mut w, WALL, t, 2);
        hears_all(&mut w, 1);
        match what {
            0 => {
                w.standing = true;
                w.resent(2, 1, 1.0, 5.0);
                assert!(w.likes(2, 1) < DISLIKES);
            }
            1 => w.agents.pregnant[2] = 10,
            _ => w.agents.energy[2] = 0.3 * w.agents.cap[2],
        }
        assert!(w.take_job(1, k));
        assert_eq!(w.agents.asked[2], -1, "case {what}");
    }
}

#[test]
fn a_crying_child_comes_before_whoever_calls() {
    let (mut w, t, _) = by_day();
    (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 1.0));
    let k = offers(&mut w, WALL, t, 2);
    w.agents.asked[2] = w.jobs.number[k];
    assert!(!w.answers(2, IN_NEED));
    assert_eq!((w.agents.job[2], w.agents.asked[2]), (-1, -1));
}

#[test]
fn the_work_of_the_village_goes_first_and_the_store_feeds_who_does_it() {
    let (mut w, t, v) = by_day();
    (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 23.0));
    let k = offers(&mut w, WALL, t, 2);
    hears_all(&mut w, 1);
    let hungry = 0.6 * w.agents.cap[1];
    w.agents.energy[1] = hungry;
    w.feeds_workers = false;
    assert!(!w.sees_it_through(1, DONE), "where the village gives nothing nobody works hungry");
    w.feeds_workers = true;
    assert!(w.sees_it_through(1, DONE));
    assert_eq!((w.agents.goal[1], w.agents.had_job[1]), (MEAL, w.jobs.number[k]), "first a meal");
    assert!(w.allowance(1, v) > 0.0);
    a_well(&mut w, 1);
    assert!(w.sees_it_through(1, DONE));
    assert_eq!(w.agents.job[1], k as i32);
    // Without any of this nobody thinks of the village first.
    let (mut w, t, _) = by_day();
    w.set_passes(false);
    apart(&mut w, 1, t, 2.0);
    offers(&mut w, WALL, t, 2);
    assert_eq!(w.next_for_village(1), None);
}

#[test]
fn work_of_ones_own_trade_goes_before_what_is_nearer() {
    let (mut w, t, _) = by_day();
    apart(&mut w, 1, t, 0.0);
    let near = offers(&mut w, WALL, t, 2);
    let far = offers(&mut w, HAUL_STONE, t, 6);
    hears_all(&mut w, 1);
    w.agents.trade[1] = w.trade_in(HAUL_STONE).unwrap() as i8;
    assert!(w.can_be_hired(1, far));
    assert_eq!(w.next_for_village(1), Some(far));
    w.jobs.step[near] = 1;
    assert_eq!(w.next_for_village(1), Some(near), "but the village's next step goes before that");
}

#[test]
fn nobody_gets_up_from_a_meal_for_a_trifle() {
    for (steady, first) in [(true, None), (false, Some(IN_NEED))] {
        let (mut w, t, _) = by_day();
        w.steady = steady;
        apart(&mut w, 1, t, 0.0);
        w.begin_goal(1, MEAL, t, None);
        w.settle_mind(1, DONE);
        w.agents.water[1] = 0.45 * WATER_FULL;
        assert_eq!(w.stirred(1), first);
        // For real thirst everybody does, and whoever feels sick stops eating.
        w.agents.water[1] = 0.2 * WATER_FULL;
        assert_eq!(w.stirred(1), Some(IN_NEED));
        w.agents.water[1] = WATER_FULL;
        w.agents.poison[1] = 0.2;
        assert_eq!(w.stirred(1), Some(IN_NEED));
    }
}

#[test]
fn the_planner_hears_when_something_is_done() {
    let (mut w, t, v) = by_day();
    (apart(&mut w, 0, t, 20.0), apart(&mut w, 1, t, 10.0), apart(&mut w, 2, t, 23.0));
    w.agents.reports[1] = true;
    hear(&mut w);
    assert!(w.agents.reports[1] && w.villages.told[v] < w.tick);
    apart(&mut w, 1, t, 2.0);
    hear(&mut w);
    assert_eq!((w.agents.reports[1], w.villages.told[v]), (false, w.tick));
}

#[test]
fn whoever_the_head_calls_begins_before_any_news_of_it() {
    for (full, passes) in [(0.6, true), (1.0, true), (1.0, false)] {
        let (mut w, _, v) = by_day();
        w.set_passes(passes);
        w.has_centers = !passes;
        (w.has_planners, w.calls_people, w.has_cores) = (true, true, true);
        (w.villages.ways[v], w.villages.plan[v]) = (1 << TOWER_WAY, TOWER_WAY as i32);
        for i in 0..w.agents.len() {
            w.known.set(i, 0, 0.9);
        }
        let i = 1;
        (w.agents.called_for[i], w.agents.trade[i]) = (TOWER_WAY as i8, OPENINGS[TOWER_WAY].trade as i8);
        // Its stomach has enough in it, so that it doesn't go for a meal first.
        (w.agents.energy[i], w.agents.broth[i], w.agents.gut[i]) = (full * w.agents.cap[i], 0.0, 0.5 * GUT * w.agents.mass[i]);
        assert!(w.does_its_duty(i), "{full} full");
        assert!(w.agents.job[i] >= 0, "it has the work itself, {full} full, and not a meal");
        // Without buildings of the village there is none of that work.
        w.has_cores = false;
        assert_eq!(w.core_work(v), None);
    }
}

/// Somebody at work for the village, a job for two near the store. Returns the village's world, the store and the row of the job.
fn at_work(goal: u8) -> (World, usize, usize) {
    let (mut w, t, _) = by_day();
    w.carries_on = true;
    (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 20.0));
    let k = offers(&mut w, goal, t, 2);
    hears_all(&mut w, 1);
    assert!(w.take_job(1, k));
    w.settle_mind(1, DONE);
    (w, t, k)
}

#[test]
fn at_work_only_a_real_need_or_danger_stops_anybody() {
    for (held, trifle) in [(true, false), (false, true)] {
        let (mut w, _, _) = at_work(WALL);
        w.carries_on = held;
        // The first yawn, a storm, a theft and a gift.
        w.agents.tired[1] = 0.65;
        assert_eq!(w.stirred(1).is_some(), trifle);
        w.agents.tired[1] = 0.0;
        w.settle_mind(1, DONE);
        w.weather[0] = 50;
        assert_eq!(w.stirred(1).is_some(), trifle);
        w.weather[0] = 0;
        (w.agents.robbed_by[1], w.agents.vexed[1]) = (w.agents.uid[2], true);
        assert_eq!(w.stirred(1).is_some(), trifle);
        w.agents.robbed_by[1] = -1;
        w.agents.helped[1] = w.agents.uid[2];
        assert_eq!(w.stirred(1).is_some(), trifle);
        w.agents.helped[1] = -1;
        // A blow, and being worn out.
        w.agents.harmed[1] = w.agents.uid[2];
        assert_eq!(w.stirred(1), Some(STARTLED));
        w.agents.harmed[1] = -1;
        w.agents.tired[1] = 0.9;
        assert_eq!(w.stirred(1), Some(IN_NEED));
    }
}

#[test]
fn a_try_that_was_interrupted_does_not_make_the_work_hopeless() {
    let (mut w, _, k) = at_work(WALL);
    w.job_ends(1, false);
    w.run_jobs();
    assert_eq!(w.jobs.failed[k], 0, "to go and drink says nothing about the work");
    assert!(w.take_job(1, k));
    w.fails(1);
    w.job_ends(1, false);
    w.run_jobs();
    assert_eq!(w.jobs.failed[k], 1, "what could not be done does");
}

#[test]
fn whoever_works_for_the_village_goes_home_at_night_and_asks_itself_as_soon_as_anybody_hired() {
    for goal in [WALL, CARRY] {
        let (mut w, _, _) = at_work(WALL);
        w.agents.goal[1] = goal;
        w.agents.patient[1] = 1.0;
        let asked = |w: &mut World, after: f64| {
            w.agents.got_on[1] = w.tick - after as i32;
            w.stirred(1)
        };
        let long = PATIENCE[1] * HIRED_STAYS;
        assert_eq!((asked(&mut w, long - 1.0), asked(&mut w, long + 1.0)), (None, Some(RESTLESS)));
        w.tick += DAY / 2;
        assert!(w.light() < 0.05);
        assert_eq!(asked(&mut w, 0.0), Some(NEW_HOUR));
    }
}

#[test]
fn a_wolf_that_hunts_no_people_stops_nobody_at_work() {
    for (food, mode, prey, flees) in [(0.0, ROAMING, -1, true), (1e9, ROAMING, -1, false), (1.0, CHASING, -2, false), (1.0, CHASING, 1, true)] {
        let (mut w, _, _) = at_work(WALL);
        let (x, y) = (w.agents.x[1], w.agents.y[1]);
        let a = (0..w.animals.len()).find(|&a| w.animals.kind[a] == HUNTER).expect("there are wolves");
        (w.animals.x[a], w.animals.y[a], w.animals.food[a]) = (x + 1.5, y, if food > 0.0 { food } else { 1.0 });
        (w.animals.mode[a], w.animals.prey[a]) = (mode, prey);
        assert_eq!(w.is_after_people(a), flees);
    }
}

#[test]
fn a_woman_who_could_have_a_child_is_not_called_away_and_eats_well_before_she_works() {
    let (mut w, t, _) = by_day();
    w.carries_on = true;
    (apart(&mut w, 0, t, 23.0), apart(&mut w, 1, t, 2.0), apart(&mut w, 2, t, 20.0));
    let k = offers(&mut w, WALL, t, 2);
    hears_all(&mut w, 1);
    (w.agents.female[1], w.agents.ready[1], w.agents.mate[1]) = (true, true, -1);
    assert_eq!(w.next_for_village(1), None);
    w.agents.ready[1] = false;
    w.agents.energy[1] = 0.74 * w.agents.cap[1];
    (w.agents.rest[1], w.keeps_grain, w.harvests) = (0, true, true);
    assert_eq!(w.next_for_village(1), Some(k));
    assert!(w.serves(1));
    assert_eq!(w.agents.goal[1], MEAL, "fed enough to work, and not yet for a child");
}
