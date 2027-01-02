//! What the wall around the center of a village promises.

use super::center::planned;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::{Step, Who};
use isosim_engine::world::Kind;

/// A village with a hall and a wall around it, and the row of somebody who is no member of it.
fn walled() -> (World, usize, usize) {
    let (mut w, _, v) = planned();
    w.has_rings = true;
    assert!(w.give_center(v), "there is room for a hall");
    assert!(w.give_ring(v), "{:?}", w.ring(v));
    let stranger = (0..w.agents.len()).find(|&i| w.agents.village[i] == v as i32).unwrap();
    (w.agents.village[stranger], w.agents.home[stranger], w.agents.line[stranger]) = (-1, -1, 9999);
    (w, v, stranger)
}

fn member(w: &World, v: usize) -> usize {
    (0..w.agents.len()).find(|&i| w.agents.village[i] == v as i32).unwrap()
}

/// A gate, and the squares inside and outside of it.
fn a_gate(w: &World, v: usize) -> (usize, usize, usize) {
    let hall = w.homes.tile[w.hall_of(v).unwrap()] as usize;
    let far = |t: usize| {
        let ((x, y), (a, b)) = (w.map.grid.place(t), w.map.grid.place(hall));
        (x - a).pow(2) + (y - b).pow(2)
    };
    let gates = w.ring(v).unwrap().squares.iter().filter(|s| s.1).map(|s| s.0 as usize);
    for gate in gates.filter(|&t| w.work_on(t).is_some()) {
        let mut sides = vec![];
        w.map.grid.sides(gate, |n| sides.push(n));
        sides.retain(|&n| w.work_on(n).is_none() && w.home_on(n).is_none());
        sides.sort_by_key(|&n| far(n));
        if let (Some(&inside), Some(&outside)) = (sides.first(), sides.last()) {
            if inside != outside && w.map.lies(inside) == w.map.lies(outside) {
                return (gate, inside, outside);
            }
        }
    }
    panic!("no gate with a way through");
}

#[test]
fn its_own_people_go_through_the_gates_and_strangers_climb() {
    let (w, v, stranger) = walled();
    let (gate, _, outside) = a_gate(&w, v);
    let ours = member(&w, v);
    assert_eq!(w.step_into(outside, gate, Who::Person(ours)), Step::Open);
    assert!(matches!(w.step_into(outside, gate, Who::Person(stranger)), Step::Climb(_)));
    for &(t, _) in &w.ring(v).unwrap().squares {
        assert!(w.is_closed(t as usize), "nobody walks in anywhere");
    }
}

/// They know of the gates when they plan their way, and not only once they stand before them.
#[test]
fn ways_lead_through_the_gates_of_ones_own_village() {
    let (w, v, stranger) = walled();
    let (_, inside, outside) = a_gate(&w, v);
    let ours = member(&w, v);
    let way = |i: usize| w.way(i, outside, inside).map_or(f64::INFINITY, |w| w.0);
    assert!(way(ours) + 10.0 < way(stranger), "{} and {}", way(ours), way(stranger));
}

/// Whoever lives inside the wall has a key, member or not.
#[test]
fn whoever_lives_inside_goes_in_and_out() {
    let (mut w, v, stranger) = walled();
    let (gate, inside, outside) = a_gate(&w, v);
    w.agents.home[stranger] = inside as i32;
    assert_eq!(w.step_into(outside, gate, Who::Person(stranger)), Step::Open);
}

#[test]
fn a_village_begins_one_only_after_it_was_robbed() {
    let (mut w, _, v) = planned();
    w.has_rings = true;
    w.give_center(v);
    w.tick = (w.tick / 40 + 1) * 40;
    w.look_over_rings();
    assert!(w.ring(v).unwrap().squares.is_empty(), "nobody has done it any harm");
    let store = w.villages.tile[v] as usize;
    for _ in 0..8 {
        w.note(Kind::Stole, -7, -1, store);
    }
    w.look_over_rings();
    let r = w.ring(v).unwrap();
    assert!(r.squares.len() > 20 && r.squares.iter().filter(|s| s.1).count() >= 2, "{r:?}");
    assert!(w.ring_lacks(v) > 10);
}

/// One load closes two squares at first, and a gate gets its door.
#[test]
fn a_load_goes_into_two_pieces() {
    let (mut w, v, _) = walled();
    let squares = w.ring(v).unwrap().squares.clone();
    for &(t, _) in &squares {
        w.pile_up(t as usize, -9.0, -9.0, false, None);
    }
    let i = member(&w, v);
    let gate = squares.iter().find(|s| s.1).unwrap().0 as usize;
    (w.agents.chore[i], w.agents.village[i]) = (WALL as i32, v as i32);
    (w.agents.goal[i], w.agents.goal_at[i]) = (WALL, gate as i32);
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(gate);
    (w.agents.load[i], w.agents.rock[i], w.agents.aims[i]) = (1.0, false, gate as i32);
    w.agents.laid[i] = 0.0;
    for _ in 0..4 {
        w.work_near(i);
    }
    let k = w.work_on(gate).expect("something stands there");
    assert!(w.works.gate[k] && w.works.door[k] > 0.9 && w.works.village[k] == v as i32);
    assert!((w.agents.load[i] + w.works.wood[k] - 1.0).abs() < 1e-9, "no wood is lost");
}

/// The gates of a village that is no more keep nobody out.
#[test]
fn gates_stand_open_when_the_village_is_gone() {
    let (mut w, v, stranger) = walled();
    let (gate, _, outside) = a_gate(&w, v);
    w.villages.number[v] = -1;
    w.look_over_rings();
    assert!(w.rings.is_empty());
    assert_eq!(w.step_into(outside, gate, Who::Person(stranger)), Step::Open);
}

/// Nobody takes down the wall of its own village for firewood, and strangers can break it.
#[test]
fn only_strangers_strike_at_it() {
    let (mut w, v, stranger) = walled();
    let (_, _, outside) = a_gate(&w, v);
    let ours = member(&w, v);
    for i in [ours, stranger] {
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(outside);
    }
    assert!(w.piece_at_hand(ours).is_none());
    assert!(w.piece_at_hand(stranger).is_some());
}

/// An ox on the rope of somebody of the village goes along through the gate, and one of a stranger
/// doesn't.
#[test]
fn oxen_go_through_with_their_own_people() {
    let (mut w, v, stranger) = walled();
    let (gate, _, outside) = a_gate(&w, v);
    let (ours, a) = (member(&w, v), 0);
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(outside);
    w.animals.kind[a] = GRAZER;
    w.animals.food[a] = 100.0;
    for (i, goes) in [(ours, true), (stranger, false)] {
        (w.animals.led[a], w.animals.led_row[a]) = (w.agents.uid[i], i as i32);
        (w.agents.leads[i], w.agents.asleep[i]) = (a as i32, 0);
        assert_eq!(w.step_into(outside, gate, Who::Animal(a)) == Step::Open, goes);
    }
    w.animals.led[a] = -1;
    assert_eq!(w.step_into(outside, gate, Who::Animal(a)), Step::Shut, "no wild one comes in");
}
