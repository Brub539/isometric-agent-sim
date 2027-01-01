//! What the rules about keeping a village in order promise.

use super::jobs::{board, open, works};
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::owners::Whose;

/// The work for a maintainer that the village offers.
fn chores(w: &World) -> Vec<usize> {
    (0..w.jobs.len()).filter(|&k| w.jobs.number[k] >= 0 && w.jobs.upkeep[k]).collect()
}

/// A hut for somebody of the village, a few steps from the store.
fn hut(w: &mut World, t: usize, who: usize, strength: f64) -> usize {
    let n = open(w, t);
    let h = w.found_home(n);
    (w.homes.strength[h], w.homes.owner[h], w.homes.house[h]) = (strength, w.agents.uid[who], w.agents.house[who]);
    (w.homes.family[h], w.homes.since[h], w.homes.kept[h]) = (w.agents.line[who], w.tick, w.tick);
    w.homes.door[h] = w.sound_door(h);
    w.agents.home[who] = n as i32;
    h
}

#[test]
fn a_door_that_thieves_broke_is_mended_and_nobody_moves() {
    let (mut w, t, v, planner, hand) = board(10.0);
    let host = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.agents.trade.fill(-1);
    let h = hut(&mut w, t, host, SOUND_HUT);
    w.homes.door[h] = 0.0;
    assert!(w.door_is_broken(h));
    w.see_to_village(v, 1.0);
    let at = w.homes.tile[h];
    let k = chores(&w).into_iter().find(|&k| w.jobs.tile[k] == at).expect("somebody has to see to it");
    w.agents.age[hand] = ADULT + 1;
    let lived = w.agents.home[hand];
    assert!(w.take_job(hand, k));
    assert_eq!(w.trade(hand), Some(UPKEEP), "a way in for whoever has no trade");
    w.agents.load[hand] = 1.0;
    works(&mut w, 150);
    assert!(!w.wants_mending(h) || w.homes.door[h] > 0.9 * w.sound_door(h), "{}", w.homes.door[h]);
    assert_eq!((w.homes.owner[h], w.agents.home[hand]), (w.agents.uid[host], lived), "and it is still whose it was");
    assert!(w.agents.owed[hand] + w.agents.credit[hand] > 0.0);
}

#[test]
fn weapons_that_nobody_claims_come_to_the_store_and_the_next_spear_is_at_hand() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let n = open(&w, t);
    // The planner lays down a spear there, and nobody claims it any more.
    (w.agents.x[planner], w.agents.y[planner]) = w.map.grid.centre(n);
    w.agents.spear[planner] = 0.9;
    w.lay_down(planner);
    (w.agents.x[planner], w.agents.y[planner]) = w.map.grid.centre(t);
    let k = w.arms_on(n).unwrap();
    w.arms.whose[k] = 0;
    let from = Spot::Ground(n);
    assert_eq!(w.amount(Good::Gear, from), 1.0);
    let job = w.offer_errand(planner, Good::Gear, Some(from), t, 1.0, 1).unwrap();
    w.jobs.upkeep[job] = true;
    assert!(w.take_job(hand, job));
    works(&mut w, 60);
    assert_eq!((w.amount(Good::Gear, from), w.agents.bundle[hand]), (0.0, [0.0; 4]));
    let lies = w.arms_on(t).expect("it lies in the store");
    assert!(w.arms.spear[lies] > 0.8 && matches!(Whose::from(w.arms.whose[lies]), Whose::Village(_)));
    w.villages.rack[0][3] = 0.7;
    w.arms.spear[lies] = 0.0;
    works(&mut w, 2 * JOBS_EVERY as usize);
    assert!(w.arms.spear[w.arms_on(t).unwrap()] > 0.6, "one that leaned there takes its place");
}

#[test]
fn a_small_village_has_one_maintainer_who_can_learn_a_trade_later() {
    let (mut w, t, v, planner, hand) = board(10.0);
    let other = (0..3).find(|&i| i != planner && i != hand).unwrap();
    w.agents.trade.fill(-1);
    assert_eq!(w.maintainers_wanted(v), 1);
    w.take_up_trade(hand, UPKEEP);
    w.jobs.skill.fill(-1.0);
    let there = open(&w, t);
    w.put_goods(Good::Stone, Spot::Ground(there), 1.0, Whose::Nobody);
    let k = w.offer_errand(planner, Good::Stone, Some(Spot::Ground(there)), t, 1.0, 1).unwrap();
    w.jobs.upkeep[k] = true;
    assert!(!w.can_be_hired(other, k), "that is somebody's work");
    w.jobs.since[k] = w.tick - ASKS_OTHERS;
    assert!(w.take_job(other, k) && w.trade(other).is_none(), "a hand is welcome, and the village has its maintainer");
    let wood = w.offer_errand(planner, Good::Wood, None, there, 1.0, 1).unwrap();
    w.jobs.since[wood] = w.tick - ASKS_LEARNERS;
    assert!(!w.can_be_hired(hand, wood));
    w.agents.trade_since[hand] = w.tick - MOVES_ON;
    assert!(w.take_job(hand, wood) && w.trade(hand) == Some(HAULING), "two days on it goes on to another trade");
}

#[test]
fn whoever_is_at_a_chore_brings_it_to_an_end_before_a_meal() {
    let (mut w, t, _, planner, hand) = board(10.0);
    let there = open(&w, t);
    w.put_goods(Good::Stone, Spot::Ground(there), 1.0, Whose::Nobody);
    let k = w.offer_errand(planner, Good::Stone, Some(Spot::Ground(there)), t, 1.0, 1).unwrap();
    w.agents.trade[hand] = -1;
    w.jobs.upkeep[k] = true;
    w.jobs.since[k] = w.tick - ASKS_LEARNERS;
    assert!(w.take_job(hand, k));
    w.settle_mind(hand, DONE);
    w.agents.energy[hand] = 0.5 * w.agents.cap[hand];
    assert_eq!(w.stirred(hand), None, "the first pang can wait");
    w.agents.energy[hand] = 0.2 * w.agents.cap[hand];
    assert_eq!(w.stirred(hand), Some(IN_NEED), "hunger can't");
}

#[test]
fn without_maintainers_nothing_is_pointed_out() {
    let (mut w, t, v, _, hand) = board(10.0);
    let h = hut(&mut w, t, hand, SOUND_HUT);
    w.homes.door[h] = 0.0;
    w.maintains = false;
    (0..4).for_each(|_| w.see_to_village(v, 1.0));
    assert!(chores(&w).is_empty());
}
