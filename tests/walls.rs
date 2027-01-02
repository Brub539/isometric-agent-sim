//! What walls, doors and towers do to a step, a look, a blow and an arrow.

use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::{Step, Who};
use isosim_engine::world::paths::NO_WAY;
use isosim_engine::world::plants::{Seed, FIRST};

/// Builds for a tick, with a load of wood on the shoulder.
macro_rules! build {
    ($w:expr, $i:expr, $t:expr) => {{
        ($w.agents.load[$i], $w.agents.rock[$i]) = (1.0, false);
        $w.build($i, $t)
    }};
}

/// People are all alike here, unless a test is about how they differ.
const EVERYTHING: u32 = EVERY_PART & !NATURE;

/// An island with one grown person in the middle of level grass, nine tiles across, and a stranger
/// four tiles to the east. Returns the tile of the first.
fn meadow() -> (World, usize) {
    for seed in 1..200 {
        let set = Settings { w: 48, h: 48, founders: 12, parts: EVERYTHING & !WEATHER };
        let mut w = World::new(set, seed);
        let flat = |t: usize| {
            let (x, y) = w.map.grid.place(t);
            (-4..=4).all(|dy| {
                (-4..=4).all(|dx| {
                    let n = w.map.grid.tile(x + dx, y + dy);
                    n.is_some_and(|n| w.map.level[n] == w.map.level[t] && w.map.kind[n] > FRESH)
                })
            })
        };
        let Some(t) = (0..48 * 48).find(|&t| flat(t)) else { continue };
        let grown: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).collect();
        let Some(&other) = grown.iter().find(|&&j| w.agents.line[j] != w.agents.line[0]) else {
            continue;
        };
        assert_eq!(grown[0], 0);
        for i in 0..w.agents.len() {
            if i != 0 && i != other {
                w.agents.energy[i] = 0.0;
            }
        }
        let (x, y) = w.map.grid.centre(t);
        (w.agents.x[0], w.agents.y[0]) = (x, y);
        (w.agents.x[other], w.agents.y[other]) = (x + 4.0, y);
        for a in 0..w.animals.len() {
            w.animals.food[a] = 0.0;
        }
        return (w, t);
    }
    panic!("no meadow anywhere");
}

fn stranger(w: &World) -> usize {
    (1..w.agents.len()).find(|&j| w.agents.energy[j] > 0.0).unwrap()
}

fn at(w: &World, t: usize, dx: i32, dy: i32) -> usize {
    let (x, y) = w.map.grid.place(t);
    w.map.grid.tile(x + dx, y + dy).unwrap()
}

/// Walls of so many loads of wood around tile t, of the person who stands there.
fn ring(w: &mut World, t: usize, loads: f64, sides: &[(i32, i32)]) {
    for &(dx, dy) in sides {
        let n = at(w, t, dx, dy);
        w.pile_up(n, loads, 0.0, false, Some(0));
    }
}

const CROSS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[test]
fn four_walls_close_a_tile_and_one_gap_opens_it() {
    let (mut w, t) = meadow();
    ring(&mut w, t, 2.0, &CROSS);
    let me = Who::Person(0);
    for a in 1..AROUND {
        assert!(!w.passes(t, at(&w, t, STEP_X[a], STEP_Y[a]), me), "step {a}");
    }
    let gap = at(&w, t, 1, 0);
    w.pile_up(gap, -2.0, 0.0, false, None);
    assert!(w.passes(t, gap, me));
    assert!(w.passes(t, at(&w, t, 1, 1), me), "past the end of a wall there is room");
    assert!(!w.passes(t, at(&w, t, -1, 1), me), "a corner is closed");
}

#[test]
fn nobody_is_ever_shut_in_for_good() {
    let (mut w, t) = meadow();
    ring(&mut w, t, 2.0, &CROSS);
    let out = at(&w, t, 3, 0);
    let mut ticks = 0;
    while w.tile(0) != out && ticks < 400 {
        let mut acts = vec![REST; w.agents.len()];
        acts[0] = w.step_towards(0, out).unwrap();
        (w.agents.energy[0], w.agents.water[0]) = (w.agents.cap[0], WATER_FULL);
        w.step(&acts);
        ticks += 1;
    }
    assert!((CLIMB as i32 / 2..160).contains(&ticks), "out after {ticks} ticks, over the wall");
}

#[test]
fn a_door_opens_to_those_who_raised_it_and_to_all_once_broken() {
    let (mut w, t) = meadow();
    ring(&mut w, t, 2.0, &CROSS);
    let gate = at(&w, t, 1, 0);
    w.pile_up(gate, 0.0, 0.0, true, Some(0));
    let (me, other) = (Who::Person(0), Who::Person(stranger(&w)));
    let outside = at(&w, t, 2, 0);
    assert!(w.passes(t, gate, me) && w.passes(gate, outside, me));
    assert_eq!(w.step_into(outside, gate, other), Step::Climb(CLIMB));
    let (cheap, dear) = (w.way(0, outside, t).unwrap(), w.way(stranger(&w), outside, t).unwrap());
    assert!(cheap.0 + 5.0 < dear.0, "{} and {}", cheap.0, dear.0);
    w.harm_door(w.work_on(gate).unwrap(), 1.0);
    assert!(w.passes(outside, gate, other));
    assert!(w.way(stranger(&w), outside, t).unwrap().0 < cheap.0 + 0.1, "the way is known anew");
}

#[test]
fn a_fence_stops_grazers_and_a_wall_hunters() {
    let (mut w, t) = meadow();
    for a in 0..w.animals.len() {
        w.animals.food[a] = 100.0;
    }
    let of = |w: &World, kind: u8| {
        Who::Animal((0..w.animals.len()).find(|&a| w.animals.kind[a] == kind).unwrap())
    };
    let (grazer, hunter) = (of(&w, GRAZER), of(&w, HUNTER));
    let n = at(&w, t, 1, 0);
    assert!(w.passes(t, n, grazer) && w.passes(t, n, hunter));
    w.pile_up(n, 1.0, 0.0, false, None);
    assert!(!w.passes(t, n, grazer) && w.passes(t, n, hunter));
    w.pile_up(n, 1.0, 0.0, false, None);
    assert!(!w.passes(t, n, hunter));
}

#[test]
fn a_wall_hides_and_shields_and_whoever_stands_on_it_sees_over() {
    let (mut w, t) = meadow();
    let (far, wall) = (at(&w, t, 4, 0), at(&w, t, 3, 0));
    assert_eq!(w.hidden(t, far), 0.0);
    assert!(w.clear_view(t, far));
    w.pile_up(wall, 1.0, 0.0, false, None);
    assert!(w.clear_view(t, far) && (0.1..0.9).contains(&w.hidden(t, far)), "{}", w.hidden(t, far));
    w.pile_up(wall, 1.0, 0.0, false, None);
    assert!(!w.clear_view(t, far) && !w.clear_view(far, t));
    assert_eq!(w.hidden(t, far), 1.0);
    // From a tower one sees and shoots over it.
    w.pile_up(t, 4.0, 0.0, false, None);
    assert!(w.clear_view(t, at(&w, t, 4, 1)));
    assert!(w.hidden(t, far) < 1.0);
    assert!(w.hidden(far, t) >= 0.5, "teeth hide half of whoever stands up there");
    w.pile_up(t, -4.0, 0.0, false, None);
    w.pile_up(wall, -2.0, 0.0, false, None);
    assert!(w.clear_view(t, far) && w.hidden(t, far) == 0.0, "all as before");
}

#[test]
fn views_worked_out_bit_by_bit_are_those_worked_out_at_once() {
    let (mut w, t) = meadow();
    let before = w.views_of_all();
    let spots: Vec<usize> =
        [(1, 0), (2, 1), (-3, 2), (0, 3), (1, 1)].map(|(x, y)| at(&w, t, x, y)).into();
    for (k, &n) in spots.iter().enumerate() {
        w.pile_up(n, 1.0 + (k % 4) as f64, 0.0, k == 1, None);
    }
    for &n in spots.iter().rev() {
        w.pile_up(n, -4.0, 0.0, false, None);
    }
    assert!(before == w.views_of_all());
    assert_eq!(w.tiles.work.iter().filter(|&&k| k >= 0).count(), 0);
}

#[test]
fn no_blow_lands_through_a_wall_or_up_a_tower() {
    let (mut w, t) = meadow();
    let j = stranger(&w);
    let (x, y) = w.map.grid.centre(t);
    (w.agents.x[0], w.agents.x[j], w.agents.y[j]) = (x + 0.4, x + 1.6, y);
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!(w.neighbour(0), Some(j));
    let n = w.tile(j);
    w.pile_up(n, 4.0, 0.0, false, None);
    assert_eq!(w.neighbour(0), None, "two levels up is out of reach");
    w.pile_up(n, -4.0, 0.0, false, None);
    w.agents.x[j] = x + 1.8;
    (w.agents.x[0], w.agents.x[j]) = (x + 0.45, x + 1.9);
    w.agents.x[j] = x + 0.45 + 1.48;
    assert_eq!(w.tile(j), at(&w, t, 2, 0));
    w.pile_up(at(&w, t, 1, 0), 2.0, 0.0, false, None);
    w.step(&vec![REST; w.agents.len()]);
    assert_eq!(w.neighbour(0), None, "a wall is between them");
}

/// The first person does one job until it is done, and everyone else rests. Returns the ticks.
fn job(w: &mut World, i: usize, job: u8, n: usize) -> i32 {
    for tick in 0..900 {
        let act = if job == LAY {
            w.go_on_with(i, n, LAY)
        } else {
            (w.piece_at_hand(i) == w.work_on(n)).then_some(BREAK).filter(|_| w.work_on(n).is_some())
        };
        let Some(act) = act else { return tick };
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = act;
        (w.agents.energy[i], w.agents.water[i]) = (w.agents.cap[i], WATER_FULL);
        // A worker who is fresh and works in the cool, at any hour.
        (w.agents.tired[i], w.agents.asleep[i]) = (0.0, 0);
        w.map.warmth.fill(10.0);
        w.step(&acts);
    }
    900
}

#[test]
fn a_load_is_won_carried_and_put_down_where_one_chooses() {
    let (mut w, t) = meadow();
    let wood = w.map.wood[t];
    let Ok(wood) = usize::try_from(wood) else { return };
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(wood);
    assert!(w.possible(0)[HEW as usize]);
    let mut ticks = 0;
    while w.possible(0)[HEW as usize] {
        let mut acts = vec![REST; w.agents.len()];
        acts[0] = HEW;
        w.step(&acts);
        ticks += 1;
    }
    assert!((5..30).contains(&ticks) && w.agents.load[0] == 1.0, "{ticks} ticks");
    (w.agents.x[0], w.agents.y[0]) = w.map.grid.centre(t);
    let n = at(&w, t, 2, 1);
    let took = job(&mut w, 0, LAY, n);
    assert!((2..15).contains(&took), "{took} ticks");
    assert_eq!((w.rise(n), w.agents.load[0]), (LOAD_RISE, 0.0));
    assert!(!w.fits(0, n), "with empty hands there is nothing to put down");
    // Whoever tied it takes it apart and has the load again.
    job(&mut w, 0, BREAK, n);
    assert_eq!(w.rise(n), 0.0);
    assert!(w.agents.load[0] > 0.9);
}

#[test]
fn strangers_have_to_break_what_others_take_apart() {
    let ticks = |i: usize, stone: bool| {
        let (mut w, t) = meadow();
        let i = if i == 0 { 0 } else { stranger(&w) };
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
        (w.agents.tool[i], w.agents.iron[i]) = (0.0, 0.0);
        let n = at(&w, t, 1, 0);
        let (wood, stone) = if stone { (0.0, 2.0) } else { (2.0, 0.0) };
        w.pile_up(n, wood, stone, false, Some(0));
        let ticks = job(&mut w, i, BREAK, n);
        assert_eq!(w.rise(n), 0.0);
        ticks
    };
    let (own, wood, stone) = (ticks(0, false), ticks(1, false), ticks(1, true));
    assert!(own * 2 < wood && wood * 3 < stone, "{own}, {wood} and {stone} ticks");
}

#[test]
fn a_closed_yard_is_known_as_one_until_it_opens() {
    let (mut w, t) = meadow();
    ring(&mut w, t, 1.0, &CROSS);
    assert!(w.yard(t) > 0.9);
    assert_eq!(w.closed_sides(t), [true; 4]);
    let gate = at(&w, t, 1, 0);
    w.pile_up(gate, 0.0, 0.0, true, Some(0));
    assert!(w.yard(t) > 0.9, "a door that is shut closes it");
    w.harm_door(w.work_on(gate).unwrap(), 1.0);
    assert_eq!(w.yard(t), 0.0);
}

#[test]
fn wood_burns_and_stone_does_not() {
    let (mut w, t) = meadow();
    let (a, b) = (at(&w, t, 1, 0), at(&w, t, -1, 0));
    w.pile_up(a, 2.0, 0.0, false, None);
    w.pile_up(b, 0.0, 2.0, false, None);
    w.tiles.fire[t] = 300;
    w.fires.push(t as u32);
    for _ in 0..250 {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert_eq!(w.rise(a), 0.0);
    assert_eq!(w.rise(b), 1.0);
}

#[test]
fn a_wall_breaks_the_wind_for_the_tile_behind_it() {
    let (mut w, t) = meadow();
    let best = (0..4)
        .map(|k| {
            let n = at(&w, t, CROSS[k].0, CROSS[k].1);
            w.pile_up(n, 2.0, 0.0, false, None);
            let lee = w.lee(t);
            w.pile_up(n, -2.0, 0.0, false, None);
            lee
        })
        .fold((0.0f64, 0.0), |(m, s), v| (m.max(v), s + v));
    assert_eq!(best, (LEE, LEE + 3.0 * LEE_ASIDE));
    assert_eq!(w.lee(t), 0.0);
}

#[test]
fn whoever_builds_around_itself_has_a_door() {
    let (mut w, t) = meadow();
    (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
    job(&mut w, 0, LAY, t);
    let k = w.work_on(t).expect("a fence");
    assert!(w.works.gate[k] && w.knows_latch(Who::Person(0), k));
    let other = at(&w, t, 1, 0);
    if w.tiles.plant_at[other] >= 0 {
        w.uproot(w.tiles.plant_at[other] as usize);
    }
    if w.tiles.plant_at[at(&w, t, -1, 0)] >= 0 {
        w.uproot(w.tiles.plant_at[at(&w, t, -1, 0)] as usize);
    }
    w.agents.load[0] = 1.0;
    job(&mut w, 0, LAY, other);
    assert!(!w.works.gate[w.work_on(other).unwrap()], "on bare ground it is a plain piece");
    let green = at(&w, t, -1, 0);
    w.sprout(green, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 1.0, FIRST);
    w.agents.load[0] = 1.0;
    job(&mut w, 0, LAY, green);
    assert!(w.works.gate[w.work_on(green).unwrap()] && w.tiles.plant_at[green] >= 0);
}

#[test]
fn wood_that_is_carried_feeds_a_fire_and_a_home() {
    let (mut w, t) = meadow();
    assert!(!w.possible(0)[KINDLE as usize], "no wood grows here");
    (w.agents.load[0], w.agents.rock[0]) = (1.0, false);
    let mut acts = vec![REST; w.agents.len()];
    acts[0] = KINDLE;
    while w.possible(0)[KINDLE as usize] {
        w.step(&acts);
    }
    assert_eq!(w.agents.load[0], 0.0);
    assert!(w.tiles.fire[t] > 3 * FUEL - 40);
    while w.roof(t) < WINDBREAK {
        build!(w, 0, t);
    }
    let mut builds = |load: f64| {
        let before = w.roof(t);
        w.agents.load[0] = load;
        w.build(0, t);
        w.roof(t) - before
    };
    assert!(builds(0.0) < 0.5 * builds(1.0), "without it building a hut is slow");
}

/// A way is the cheapest when its first step and the way from there cost as much, and no other step
/// costs less. It has to hold for the family and for strangers while fences and walls come and go.
#[test]
fn every_way_is_the_cheapest_whoever_asks() {
    let (mut w, t) = meadow();
    let mut dice = isosim_engine::rng::Rng::from_seed(5);
    let other = stranger(&w);
    for turn in 0..60 {
        let mut some = || at(&w, t, dice.below(9) as i32 - 4, dice.below(9) as i32 - 4);
        let (built, from, to) = (some(), some(), some());
        let owner = Some([0, other][turn % 2]);
        match w.work_on(built) {
            Some(k) if turn % 3 == 0 => w.harm_door(k, 1.0),
            Some(_) => w.pile_up(built, -4.0, 0.0, false, None),
            None => w.pile_up(built, 1.0 + (turn % 3) as f64, 0.0, turn % 4 != 0, owner),
        }
        for i in [0, other] {
            let who = Who::Kin(w.agents.line[i], w.agents.home[i], w.agents.village[i]);
            for here in [from, to, t].into_iter().filter(|&here| here != built) {
                let (x, y) = w.map.grid.place(here);
                let on = |a: usize| {
                    let n = w.map.grid.tile(x + STEP_X[a], y + STEP_Y[a])?;
                    let step = Some(w.step_cost(here, a, who)).filter(|&cost| cost != NO_WAY)?;
                    let rest = if n == built { 0.0 } else { w.way(i, n, built)?.0 };
                    Some((step as f64 / 16.0 + rest, a as u8))
                };
                let best = (1..AROUND).filter_map(on).min_by(|a, b| a.partial_cmp(b).unwrap());
                assert_eq!(w.way(i, here, built), best, "turn {turn}");
            }
        }
    }
}
