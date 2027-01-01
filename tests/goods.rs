//! What the one rule for goods promises: a thing is the same wherever it is, and it always is somewhere.

use super::owners::{go, hut, people, village, FOOD};
use isosim_engine::agent::hands::Food;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::owners::Whose;

fn hands(w: &World, i: usize) -> Spot {
    Spot::Hands(w.agents.uid[i])
}

#[test]
fn every_good_has_a_row() {
    assert_eq!(GOODS.len(), Good::ALL.len());
    for (n, good) in Good::ALL.into_iter().enumerate() {
        assert_eq!((good as usize, Good::from(n as u8)), (n, good));
    }
}

#[test]
fn a_place_is_kept_as_a_number() {
    for spot in [Spot::Hands(0), Spot::Hands(91), Spot::Ground(0), Spot::Home(2047)] {
        assert_eq!(Spot::from(spot.code()), Some(spot));
    }
    assert_eq!(Spot::from(-1), None);
}

/// From the ground onto somebody and from there into a home: nothing appears and nothing is lost.
#[test]
fn whatever_it_is_it_can_be_brought_home() {
    // Weapons come as one bundle, see tests/upkeep.rs.
    for good in Good::ALL.into_iter().filter(|&g| !matches!(g, Good::Food | Good::Gear)) {
        let (mut w, t) = people(1);
        hut(&mut w, 0);
        w.agents.load[0] = 0.0;
        let (out, home, me) = (Spot::Ground(t + 1), w.spot_on(t), hands(&w, 0));
        let before = w.amount(good, home);
        assert_eq!(w.put_goods(good, out, 1.5, Whose::Nobody), 1.5, "{good:?}");
        assert_eq!(w.move_goods(good, out, me, 9.0), 1.0, "one load or pouchful of {good:?}");
        assert_eq!((w.amount(good, out), w.amount(good, me)), (0.5, 1.0));
        assert_eq!(w.move_goods(good, me, home, 9.0), 1.0);
        assert_eq!((w.amount(good, me), w.amount(good, home) - before), (0.0, 1.0));
        assert_eq!(w.whose(good, home), Whose::House(w.agents.house[0]), "what lies at home is the family's");
    }
}

#[test]
fn food_goes_the_same_way_with_all_that_is_in_it() {
    let (mut w, t) = people(1);
    let (out, me) = (Spot::Ground(t + 1), hands(&w, 0));
    w.lay(t + 1, Food { amount: 1.0, toxin: 0.3, ..FOOD });
    assert_eq!(w.move_goods(Good::Food, out, me, 0.4), 0.4);
    assert!((w.amount(Good::Food, out) - 0.6).abs() < 1e-9);
    assert_eq!((w.agents.held_look[0], w.agents.held_toxin[0]), (0, 0.3));
    w.move_goods(Good::Food, me, Spot::Ground(t + 2), 9.0);
    assert_eq!((w.agents.held[0], w.agents.held_look[0]), (0.0, -1));
    assert!((w.tiles.pile[t + 2] - 0.4).abs() < 1e-9);
}

#[test]
fn one_load_at_a_time_but_a_pouch_beside_it() {
    let (mut w, _) = people(1);
    let me = hands(&w, 0);
    w.put_goods(Good::Coal, me, 1.0, Whose::Nobody);
    assert_eq!(w.room_for(Good::Wood, me), 0.0);
    assert_eq!(w.room_for(Good::Copper, me), 0.0);
    assert_eq!(w.room_for(Good::Salt, me), 1.0);
}

#[test]
fn it_stays_whose_it_was_until_it_lies_with_somebody() {
    let (mut w, t) = people(2);
    let (out, me, other) = (Spot::Ground(t + 1), hands(&w, 0), Whose::House(w.agents.house[1]));
    for good in [Good::Wood, Good::Bait] {
        w.put_goods(good, out, 1.0, other);
        w.move_goods(good, out, me, 1.0);
        assert_eq!(w.whose(good, me), other);
        w.move_goods(good, me, Spot::Ground(t + 2), 1.0);
        assert_eq!(w.whose(good, Spot::Ground(t + 2)), other);
    }
}

#[test]
fn whoever_dies_leaves_it_there() {
    let (mut w, t) = people(1);
    w.put_goods(Good::Salt, hands(&w, 0), 0.5, Whose::Nobody);
    w.die(0, 1);
    assert_eq!(w.amount(Good::Salt, w.spot_on(t)), 0.5);
}

#[test]
fn rain_takes_salt_in_the_open_and_not_at_home() {
    let (mut w, t) = people(1);
    hut(&mut w, 0);
    let (home, out) = (w.spot_on(t), Spot::Ground(t + 2));
    w.put_goods(Good::Salt, home, 1.0, Whose::Nobody);
    w.put_goods(Good::Salt, out, 1.0, Whose::Nobody);
    go(&mut w, 400, &[]);
    assert!(w.amount(Good::Salt, out) < 0.5);
    assert_eq!(w.amount(Good::Salt, home), 1.0);
}

#[test]
fn barrels_hold_one_kind_each() {
    let (mut w, t) = people(1);
    hut(&mut w, 0);
    let home = w.spot_on(t);
    w.put_goods(Good::Barrel, home, 3.0, Whose::Nobody);
    w.put_goods(Good::Rod, home, 2.0, Whose::Nobody);
    w.put_goods(Good::Salt, home, 0.5, Whose::Nobody);
    w.lay(t, Food { amount: 30.0, ..FOOD });
    assert_eq!(w.in_which_barrels(home), [(Good::Rod, 1.0), (Good::Salt, 1.0), (Good::Food, 1.0)]);
}

#[test]
fn a_place_says_what_it_lacks() {
    let (mut w, t, v) = village(3);
    let store = w.spot_on(t);
    w.villages.keep[v] = 1.0;
    let people = w.villages.people[v] as f64;
    let winter = A_WINTER * people;
    assert_eq!(w.wants(Good::Food, store), winter - w.tiles.pile[t], "it would like to last through the winter");
    w.lay(t, Food { amount: winter + 6.0, ..FOOD });
    assert_eq!(w.wants(Good::Food, store), 0.0);
    assert!(w.wants(Good::Barrel, store) >= 3.0);
    assert!(w.wants(Good::Salt, store) > 0.5);
    assert_eq!(w.wants(Good::Salt, Spot::Ground(t + 1)), 0.0, "nobody needs anything in the open");
}

#[test]
fn whoever_bends_down_for_something_else_leaves_the_food_in_the_store_alone() {
    let (mut w, t, v) = village(3);
    w.lay(t, Food { amount: 10.0, ..FOOD });
    w.tiles.dung[t] = 1.0;
    let i = (0..w.agents.len()).find(|&i| w.at_store(i) == Some(v) && w.takes_else(i, t)).expect("somebody in the store");
    w.agents.goal[i] = PICK_UP;
    w.take_up(i, t);
    assert!(w.agents.held[i] <= 0.0 && w.villages.robbed[v] == 0.0, "that is not what it came for");
}

#[test]
fn of_two_who_reach_for_one_bucket_the_slower_one_goes_without() {
    let (mut w, t, v) = village(3);
    w.lay(t, Food { amount: 10.0, ..FOOD });
    let i = (0..w.agents.len()).find(|&i| w.at_store(i) == Some(v) && !w.takes_else(i, t)).expect("somebody in the store");
    w.agents.goal[i] = PICK_UP;
    w.take_up(i, t);
    assert!(w.agents.held[i] <= 0.0 && w.villages.robbed[v] == 0.0, "and does not take food for it");
}
