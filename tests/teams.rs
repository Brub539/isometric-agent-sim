//! What the world promises about animals that work: what a team costs, what it does, and whose it is.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::goods::Spot;
use isosim_engine::world::passage::Who;
use isosim_engine::world::pens::Pen;
use isosim_engine::world::plants::{Seed, SOWN};
use isosim_engine::world::squares::Plot;
use isosim_engine::world::teams::{COMES_HOME, DELIVERS, IDLES, LED};

const WIDE: i32 = 26;
const DEEP: i32 = 16;

/// Level grass, and nobody around but i, who has a home at one end of it and feels well.
pub fn meadow() -> (World, usize, impl Fn(i32, i32) -> usize) {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 8, parts: EVERY_PART & !NATURE }, 5);
    w.set_chain(true);
    let (x0, y0) = (18, 24);
    let grid = w.map.grid;
    let at = move |x: i32, y: i32| grid.tile(x0 + x, y0 + y).unwrap();
    for a in 0..w.animals.len() {
        w.animals.food[a] = 0.0;
    }
    for i in 1..w.agents.len() {
        w.agents.energy[i] = 0.0;
    }
    for t in (-2..DEEP + 2).flat_map(|y| (-2..WIDE + 2).map(move |x| (x, y))).map(|(x, y)| at(x, y))
    {
        if let Ok(f) = usize::try_from(w.tiles.plant_at[t]) {
            w.uproot(f);
        }
        w.map.kind[t] = GRASS;
        w.map.level[t] = 3;
        (w.map.flowx[t], w.map.flowy[t]) = (0.0, 0.0);
        (w.tiles.trees[t], w.tiles.wet[t], w.tiles.grass[t], w.tiles.rich[t], w.tiles.moist[t]) =
            (0.0, false, 0.8, 0.6, 0.6);
    }
    // Nothing grows anywhere else that is worth a walk.
    for f in 0..w.plants.len() {
        if w.plants.biomass[f] > 0.0 {
            w.uproot(f);
        }
    }
    // No river comes back to its old bed.
    let dry: Vec<u32> =
        (0..w.map.kind.len()).filter(|&t| w.map.kind[t] == GRASS).map(|t| t as u32).collect();
    let spare = (0..w.map.kind.len())
        .find(|&t| w.map.kind[t] == FRESH && w.map.pool[t] >= 0)
        .unwrap() as u32;
    for pool in &mut w.map.pools {
        pool.tiles.retain(|t| dry.binary_search(t).is_err());
        if pool.tiles.is_empty() {
            pool.tiles.push(spare);
        }
    }
    w.look_again();
    w.harvests = true;
    // Fields of any shape, wherever a test wants them.
    w.on_plan = false;
    w.wonders = 0;
    w.tick = YEAR / 8 / DAY * DAY + 100;
    let i = 0;
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(3, 3));
    w.agents.age[i] = 2 * ADULT;
    let plot = w.plot_for(A_HUT, at(3, 2), 0);
    w.put_up(A_HUT, plot).unwrap();
    let h = w.home_on(at(3, 2)).unwrap();
    (w.homes.owner[h], w.homes.house[h], w.agents.home[i]) =
        (w.agents.uid[i], w.agents.house[i], at(3, 2) as i32);
    w.look_around();
    (w, i, at)
}

fn animal(w: &mut World, t: usize) -> usize {
    let a = (0..w.animals.len()).find(|&a| w.animals.food[a] <= 0.0).unwrap();
    w.animals.clear(a);
    let b = &mut w.animals;
    (b.kind[a], b.age[a], b.food[a], b.uid[a]) = (GRAZER, 3000, 90.0, 900_000 + a as i32);
    (b.x[a], b.y[a]) = w.map.grid.centre(t);
    (b.range_x[a], b.range_y[a]) = (b.x[a], b.y[a]);
    a
}

/// One of the cattle that has learnt to work, beside the home of i, with a plow and a sledge.
pub fn team(w: &mut World, i: usize) -> (usize, usize) {
    let yard = w.beside_home(w.agents.home[i] as usize);
    let a = animal(w, yard);
    (w.animals.owner[a], w.animals.taught[a], w.animals.calm[a]) = (w.agents.house[i], 1.0, 1.0);
    let p = w.begin_team(w.agents.house[i]);
    (w.teams.plow[p], w.teams.sledge[p]) = (1.0, 1.0);
    w.look_around();
    (p, a)
}

/// A pen that is closed all around, of i's family, with its corner at (x, y).
fn pen(w: &mut World, i: usize, x: i32, y: i32, at: &dyn Fn(i32, i32) -> usize) -> usize {
    let (x, y) = w.map.grid.place(at(x, y));
    let plot = Plot { x, y, wide: PEN[0], deep: PEN[1], way: 0 };
    let gate = w.map.grid.tile(x + 2, y + PEN[1] - 1).unwrap();
    w.pens.push(Pen { plot, gate, house: w.agents.house[i] });
    let p = w.pens.len() - 1;
    while let Some(t) = w.next_rail(p, (w.agents.x[i], w.agents.y[i])) {
        w.pile_up(t, w.rail_wood(), 0.0, t == gate, Some(i));
        let k = w.work_on(t).unwrap();
        w.works.rails[k] = true;
    }
    assert_eq!(w.pen_stands(p), 1.0);
    p
}

fn sow(w: &mut World, t: usize) -> usize {
    w.sprout(t, Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 0.8, SOWN);
    w.tiles.plant_at[t] as usize
}

/// i goes for this, in good health, until it is done. The ticks it took.
fn told(
    w: &mut World,
    i: usize,
    goal: u8,
    at: usize,
    most: i32,
    see: impl FnMut(&World),
) -> Option<i32> {
    w.order(i, goal, at, None);
    on(w, i, most, see)
}

/// The same, whatever it is at.
fn on(w: &mut World, i: usize, most: i32, mut see: impl FnMut(&World)) -> Option<i32> {
    for t in 0..most {
        let a = &mut w.agents;
        (a.energy[i], a.water[i], a.tired[i]) = (0.8 * a.cap[i], 80.0, 0.0);
        let mut acts = vec![REST; w.agents.len()];
        match w.pursue(i) {
            Do::Act(act) => acts[i] = act,
            Do::Done => return Some(t),
            Do::Stuck => return None,
        }
        w.step(&acts);
        see(w);
    }
    None
}

/// Two fields end to end, twelve beds long and two deep, in the same morning by hand and with one animal. A few of the plants
/// die meanwhile, in the shade of others or by what passes by.
#[test]
fn a_team_does_in_a_morning_what_takes_days_by_hand() {
    const MORNING: i32 = 260;
    let field = |w: &mut World, at: &dyn Fn(i32, i32) -> usize| -> Vec<usize> {
        (0..24).map(|k| at(8 + k % 12, 8 + k / 12)).map(|t| sow(w, t)).collect()
    };
    let kept = |w: &World, beds: &[usize], care: f32| {
        beds.iter().filter(|&&f| w.plants.care[f] as f32 >= care).count()
    };
    // And what is left of it when nobody has come for two days.
    let after = |w: &mut World, beds: &[usize]| {
        for _ in 0..2 * DAY {
            let acts = vec![REST; w.agents.len()];
            w.step(&acts);
        }
        beds.iter().map(|&f| w.plants.care[f]).sum::<f64>()
    };
    let (mut w, i, at) = meadow();
    let beds = field(&mut w, &at);
    let (p, a) = team(&mut w, i);
    let mut tired = 0.0;
    let took = told(&mut w, i, TEND, at(8, 8), MORNING, |w| tired = w.animals.spent[a].max(tired));
    let plowed = kept(&w, &beds, 0.7);
    assert!(tired > 0.2 && w.teams.plowed[p] >= 20.0, "the animal is as fresh as before");
    assert!(
        took.is_some_and(|t| t < MORNING) && w.agents.leads[i] < 0,
        "it goes home when nothing is left"
    );
    let left = after(&mut w, &beds);
    let (mut w, i, at) = meadow();
    let beds = field(&mut w, &at);
    let dawn = w.tick;
    while w.tick - dawn < MORNING {
        let next =
            beds.iter().find(|&&f| w.plants.care[f] < 0.5).map(|&f| w.plants.tile[f] as usize);
        let (next, left) = (next.unwrap(), MORNING - (w.tick - dawn));
        if told(&mut w, i, TEND, next, left, |_| ()).is_none_or(|took| took < 1) {
            w.step(&vec![REST; w.agents.len()]);
        }
    }
    let (hoed, hoed_half) = (kept(&w, &beds, 0.7), kept(&w, &beds, 0.45));
    let hoed_left = after(&mut w, &beds);
    println!("{plowed} beds with an animal, {hoed} by hand, {hoed_half} by half; after two days {left:.1} and {hoed_left:.1}");
    assert!(plowed >= 20 && 2 * hoed <= plowed, "{plowed} with a plow, {hoed} by hand");
}

/// A wild one is brought home on a rope, learns to pull, and a plow is made for it. None of that is given.
#[test]
fn a_team_costs_work() {
    let (mut w, i, at) = meadow();
    w.agents.tool[i] = 1.0;
    w.harvests = false;
    for k in 0..6 {
        w.tiles.trees[at(3 + k, 12)] = 1.0;
    }
    let a = animal(&mut w, at(6, 4));
    w.animals.calm[a] = TAME;
    w.look_around();
    assert_eq!(w.lacks(i), None, "whoever has no cattle has nothing to teach");
    w.order(i, BRING_ANIMAL, at(6, 4), Some(a));
    let (mut took, mut had) = (0, vec![]);
    let mut goal = BRING_ANIMAL;
    while took < 4 * DAY && (goal == BRING_ANIMAL || w.lacks(i).is_some()) {
        let before = w.lacks(i);
        w.agents.tool[i] = 1.0;
        let since = w.tick;
        if goal == BREAK_IN {
            w.order(i, goal, w.agents.home[i] as usize, None);
        }
        if on(&mut w, i, 300, |_| ()).is_none_or(|took| took < 1) {
            w.step(&vec![REST; w.agents.len()]);
        }
        goal = BREAK_IN;
        took += (w.tick - since).max(1);
        had.push((took, before, w.lacks(i)));
    }
    println!("{had:?}, all in {took} ticks");
    assert_eq!(w.animals.owner[a], w.agents.house[i]);
    let p = w.team_of(w.agents.house[i]).unwrap();
    assert!(w.animals.taught[a] >= BROKEN_IN && w.teams.plow[p] > 0.3);
    assert!((100..3 * DAY).contains(&took), "{took}");
}

/// One family's team works for those it lives with, and not for others. Who takes the animal of strangers is a thief.
#[test]
fn a_team_is_lent_among_friends_only() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    (0..6).for_each(|k| {
        sow(&mut w, at(8 + k, 8));
    });
    let j = 1;
    (w.agents.energy[j], w.agents.age[j], w.agents.house[j]) = (80.0, 2 * ADULT, 777);
    (w.agents.x[j], w.agents.y[j]) = w.map.grid.centre(at(5, 4));
    assert_ne!(w.agents.house[i], w.agents.house[j]);
    w.look_around();
    assert_eq!(w.team_at_hand(i, at(8, 8), true), Some(p));
    assert_eq!(w.team_at_hand(j, at(8, 8), true), None);
    assert!(w.is_our_animal(i, a) && !w.is_our_animal(j, a));
}

/// An animal that is hungry, hurt, tired, untaught or dead pulls nothing, and what somebody lost is lost.
#[test]
fn a_hungry_or_tired_animal_pulls_nothing() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    (0..6).for_each(|k| {
        sow(&mut w, at(8 + k, 8));
    });
    let mut ask = |change: &dyn Fn(&mut World)| {
        let before = (w.animals.food[a], w.animals.spent[a], w.animals.taught[a]);
        change(&mut w);
        let got = w.team_at_hand(i, at(8, 8), true);
        (w.animals.food[a], w.animals.spent[a], w.animals.taught[a]) = before;
        got
    };
    assert_eq!(ask(&|_| ()), Some(p));
    assert_eq!(ask(&|w| w.animals.food[a] = TOO_LEAN), None);
    assert_eq!(ask(&|w| w.animals.spent[a] = 0.9), None);
    assert_eq!(ask(&|w| w.animals.taught[a] = 0.5), None);
    assert_eq!(ask(&|w| w.animals.food[a] = 0.0), None);
    w.drafts = false;
    assert_eq!(w.team_at_hand(i, at(8, 8), true), None);
}

/// Grain that was put on a sledge comes home with nobody beside it, is unloaded there, and the animal goes back to the field.
#[test]
fn a_loaded_sledge_finds_its_way_home() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    // Somebody of the family is at home.
    let j = 1;
    (w.agents.energy[j], w.agents.age[j], w.agents.house[j], w.agents.home[j]) =
        (80.0, 2 * ADULT, w.agents.house[i], w.agents.home[i]);
    (w.agents.x[j], w.agents.y[j]) = w.map.grid.centre(at(3, 3));
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(at(16, 9));
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(17, 9));
    (w.teams.load[p], w.teams.load_look[p], w.teams.load_dry[p], w.teams.load_for[p]) =
        (20.0, 0, 1.0, w.agents.house[i]);
    (w.agents.leads[i], w.teams.used_by[p], w.teams.field[p], w.animals.errand[a]) =
        (p as i32, w.agents.uid[i], at(16, 9) as i32, LED);
    w.look_around();
    w.unhitch(i);
    assert_eq!(w.animals.errand[a], DELIVERS);
    let mut took = 0;
    while w.teams.load[p] > 0.0 && took < 300 {
        let acts = vec![REST; w.agents.len()];
        for k in [i, j] {
            (w.agents.energy[k], w.agents.water[k], w.agents.tired[k]) = (80.0, 80.0, 0.0);
        }
        w.step(&acts);
        took += 1;
    }
    println!("home after {took} ticks, {:.1} seed", w.teams.seed[p]);
    assert!(took < 200 && w.teams.hauled[p] >= 19.9);
    assert!(w.teams.seed[p] > 1.0);
}

/// How the beds lie decides what a plow is good for: in one block of the village's plan a bed takes 3 to 4 ticks, and for
/// the same beds strewn about nobody fetches it.
#[test]
fn fields_in_long_lines_save_time() {
    // Ticks with the plow out for each bed that was plowed.
    let a_bed = |beds: &[(i32, i32)]| {
        let (mut w, i, at) = meadow();
        w.set_stages(false); // one family with as many beds as it likes
        let all: Vec<usize> = beds.iter().map(|&(x, y)| sow(&mut w, at(x, y))).collect();
        team(&mut w, i);
        let (mut began, mut last, mut done) = (0, 0, 0);
        told(&mut w, i, TEND, at(beds[0].0, beds[0].1), 500, |w| {
            let now = all.iter().filter(|&&f| w.plants.care[f] > 0.5).count();
            if now > done {
                began = if done == 0 { w.tick } else { began };
                (last, done) = (w.tick, now);
            }
        });
        ((last - began) as f64 / (done.max(2) - 1) as f64, done)
    };
    let block = |x0: i32, y0: i32, wide: i32, deep: i32| {
        (0..wide * deep).map(move |k| (x0 + k % wide, y0 + k / wide))
    };
    let quarter: Vec<_> = block(8, 6, 6, 4).collect();
    let two: Vec<_> = block(8, 6, 6, 4).chain(block(15, 6, 6, 4)).collect();
    let strip: Vec<_> = block(8, 6, 16, 2).collect();
    let small: Vec<_> =
        [(8, 4), (12, 7), (16, 4), (20, 7)].iter().flat_map(|&(x, y)| block(x, y, 3, 2)).collect();
    let strewn: Vec<_> = (0..24).map(|k| (7 + k * 7 % 16, 3 + k * 5 % 9)).collect();
    let took: Vec<(f64, usize)> =
        [&quarter, &two, &strip, &small, &strewn].iter().map(|b| a_bed(b)).collect();
    println!("ticks a bed: a quarter {:.1?}, two end to end {:.1?}, a long strip {:.1?}, four small fields {:.1?}, strewn {:.1?}", took[0], took[1], took[2], took[3], took[4]);
    assert!(took[0].0 < 5.0 && took[0].0 < took[3].0 && took[0].1 >= 22);
    assert!(
        took[4].0 > 2.0 * took[0].0 && took[4].1 < 20,
        "a plow is little use on beds that lie strewn"
    );
}

/// Let go of in the field, an animal that has learnt its work finds the way home and through the gate of its pen. One that
/// has not learnt it stays outside.
#[test]
fn a_taught_animal_comes_home_by_itself() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    let q = pen(&mut w, i, 8, 2, &at);
    (w.animals.range_x[a], w.animals.range_y[a]) = w.map.grid.centre(w.in_pen(q));
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(at(22, 12));
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(23, 12));
    w.look_around();
    assert!(w.hitch(i, p, at(22, 12)));
    assert_eq!((w.animals.errand[a], w.animals.led[a]), (LED, w.agents.uid[i]));
    w.unhitch(i);
    assert_eq!((w.animals.errand[a], w.animals.led[a]), (COMES_HOME, -1));
    let mut took = 0;
    while w.pen_around(w.animal_tile(a)) != Some(q) && took < 300 {
        w.step(&vec![REST; w.agents.len()]);
        took += 1;
    }
    println!("in its pen after {took} ticks");
    assert!(took < 250);
    for _ in 0..30 {
        w.step(&vec![REST; w.agents.len()]);
    }
    assert_eq!(w.animals.errand[a], IDLES);
    let gate = w.pens[q].gate;
    let inside = w.map.grid.tile(w.map.grid.place(gate).0, w.map.grid.place(gate).1 - 1).unwrap();
    assert!(!w.passes(inside, gate, Who::Animal(a)), "it stays in until somebody has work for it");
}

/// A day of harvest by one person: with a sledge more of it gets home.
#[test]
fn a_sledge_brings_more_of_the_harvest_home() {
    let brought = |sledge: bool| {
        let (mut w, i, at) = meadow();
        w.tick = ((RIPE_FROM + 0.03) * YEAR as f64) as i32 / DAY * DAY + 80;
        if sledge {
            team(&mut w, i);
        }
        for (x, y) in (0..40).map(|k| (14 + k % 10, 8 + k / 10)) {
            let f = sow(&mut w, at(x, y));
            (w.plants.care[f], w.plants.biomass[f], w.plants.grain[f]) = (1.0, 1.0, 1.5);
        }
        let home = at(3, 2);
        let (from, field) = (w.tick, |w: &World| {
            (0..w.plants.len())
                .filter(|&f| w.plants.biomass[f] > 0.0)
                .map(|f| w.plants.grain[f])
                .sum::<f64>()
        });
        assert!(w.is_ripe());
        while w.tick - from < 380 {
            let next = (0..w.plants.len())
                .filter(|&f| w.plants.biomass[f] > 0.0 && w.plants.grain[f] > 0.3)
                .map(|f| w.plants.tile[f] as usize)
                .min_by_key(|&t| (w.map.grid.place(t).0 - w.map.grid.place(home).0).abs());
            let (goal, t) = match next {
                _ if w.agents.held[i] > 0.7 * w.arms_full(i) => (PUT_BY, home),
                Some(t) => (GATHER, t),
                None => (PUT_BY, home),
            };
            if told(&mut w, i, goal, t, 120, |_| ()).is_none_or(|took| took < 1) {
                w.step(&vec![REST; w.agents.len()]);
            }
        }
        // What waits on the sledge comes home when the day is over, and somebody is there.
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(3, 3));
        w.agents.goal_at[i] = -1;
        rests(&mut w, 300);
        let hauled: f64 = w.teams.hauled.iter().sum();
        println!("sledge {sledge}: at home {:.1}, on the field {:.1}, on the sledge {:.1}, in the arms {:.1}, hauled {hauled:.1}", w.tiles.pile[home], field(&w), w.teams.load.iter().sum::<f64>(), w.agents.held[i]);
        w.tiles.pile[home]
    };
    let (by_hand, with) = (brought(false), brought(true));
    assert!(with > 1.3 * by_hand, "{by_hand:.1} by hand, {with:.1} with a sledge");
}

#[test]
fn no_plow_goes_over_a_lane() {
    let (mut w, i, at) = meadow();
    let (p, _) = team(&mut w, i);
    w.teams.seed[p] = SEED_MOST;
    for x in 6..20 {
        sow(&mut w, at(x, 8));
    }
    let wants = |w: &World| {
        (6..20)
            .flat_map(|x| (7..10).map(move |y| (x, y)))
            .filter(|&(x, y)| w.wants_plow(i, p, at(x, y)))
            .count()
    };
    let all = wants(&w);
    w.on_plan = true;
    assert!(all > 10 && wants(&w) < all, "{} of {all}", wants(&w));
    for (x, y) in (6..20).flat_map(|x| (7..10).map(move |y| (x, y))) {
        assert!(w.may_till(at(x, y)) || !w.wants_plow(i, p, at(x, y)), "over the lane at {x}, {y}");
    }
}

/// A family with cattle and no ox to work has that as a piece of work for whoever has a hand free, also beside a field of its own.
#[test]
fn an_ox_is_taught_by_whoever_of_the_family_has_a_hand_free() {
    let (mut w, i, at) = meadow();
    (w.has_chores, w.has_heirs, w.farms) = (true, true, true);
    let yard = w.beside_home(w.agents.home[i] as usize);
    let a = animal(&mut w, yard);
    (w.animals.owner[a], w.animals.calm[a]) = (w.agents.house[i], 1.0);
    w.look_around();
    (w.agents.energy[i], w.agents.water[i], w.agents.ready[i]) = (0.9 * w.agents.cap[i], WATER_FULL, false);
    (w.agents.chore[i], w.agents.chore_at[i], w.agents.chore_last[i]) = (TEND as i32, at(9, 6) as i32, w.tick);
    w.tick += 200 - w.tick % 200;
    w.run_chores();
    assert!(w.sees_it_through(i, DONE));
    assert_eq!((w.agents.goal[i], w.agents.chore[i], w.agents.field_at[i]), (BREAK_IN, BREAK_IN as i32, at(9, 6) as i32));
    // One of them is enough.
    w.tick += 200;
    w.run_chores();
    assert!(w.left_work.iter().all(|l| l.goal != BREAK_IN));
}

/// A field of ripe grain of ten by four with its corner at (x, y).
fn ripe_field(w: &mut World, x: i32, y: i32, at: &dyn Fn(i32, i32) -> usize) {
    w.tick = ((RIPE_FROM + 0.03) * YEAR as f64) as i32 / DAY * DAY + 80;
    for (x, y) in (0..40).map(|k| (x + k % 10, y + k / 10)) {
        let f = sow(w, at(x, y));
        (w.plants.care[f], w.plants.biomass[f], w.plants.grain[f]) = (1.0, 1.0, 1.5);
    }
}

/// i has loaded so much on the sledge of team p at tile t, and lets go of it.
fn leaves_sledge(w: &mut World, i: usize, (p, a): (usize, usize), t: usize, load: f64) {
    let (x, y) = w.map.grid.centre(t);
    (w.animals.x[a], w.animals.y[a], w.agents.x[i], w.agents.y[i]) = (x, y, x + 1.0, y);
    (w.teams.load[p], w.teams.load_look[p], w.teams.load_dry[p], w.teams.load_for[p]) =
        (load, 0, 1.0, w.agents.house[i]);
    (w.agents.leads[i], w.teams.used_by[p], w.teams.field[p], w.animals.errand[a]) =
        (p as i32, w.agents.uid[i], t as i32, LED);
    w.look_around();
    w.unhitch(i);
}

fn rests(w: &mut World, ticks: i32) {
    for _ in 0..ticks {
        for k in 0..2 {
            if w.agents.energy[k] > 0.0 {
                (w.agents.energy[k], w.agents.water[k], w.agents.tired[k]) = (80.0, 80.0, 0.0);
            }
        }
        w.step(&vec![REST; w.agents.len()]);
    }
}

#[test]
fn a_sledge_with_room_left_waits_on_the_field() {
    let (mut w, i, at) = meadow();
    let t = at(16, 9);
    ripe_field(&mut w, 14, 8, &at);
    let (p, a) = team(&mut w, i);
    leaves_sledge(&mut w, i, (p, a), t, 9.0);
    let stood = (w.animals.x[a], w.animals.y[a]);
    rests(&mut w, 60);
    let moved = (w.animals.x[a] - stood.0).hypot(w.animals.y[a] - stood.1);
    assert!(w.waits_for_more(p) && moved < 2.0, "it went {moved} tiles");
    assert_eq!(w.team_at_hand(i, t, false), Some(p), "whoever cuts there goes on loading it");
    assert_eq!(w.team_at_hand(i, t, true), None, "nobody plows with a load behind");
    // Nobody came back for it, so it goes home with what it has.
    rests(&mut w, STANDS_LOADED);
    assert!(!w.waits_for_more(p));
    // A full one leaves at once.
    let (mut w, i, at) = meadow();
    ripe_field(&mut w, 14, 8, &at);
    let (p, a) = team(&mut w, i);
    leaves_sledge(&mut w, i, (p, a), t, SLEDGE);
    assert!(!w.waits_for_more(p));
}

#[test]
fn a_load_ends_under_a_roof_also_when_nobody_is_there() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    leaves_sledge(&mut w, i, (p, a), at(14, 9), SLEDGE);
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(24, 14));
    rests(&mut w, 320);
    assert!(w.teams.load[p] <= 0.0, "it still stands there with its load");
    assert!(
        w.animals.food[a] > 40.0 && w.animals.spent[a] < 0.9,
        "it wore itself out before the door"
    );
    let home = at(3, 2);
    let outside: f64 = (0..w.tiles.pile.len())
        .filter(|&t| t != home && w.tiles.pile_look[t] == 0)
        .map(|t| w.tiles.pile[t])
        .sum();
    assert!(
        w.tiles.pile[home] > 3.0 && outside < 0.1,
        "{} at home, {outside} outside",
        w.tiles.pile[home]
    );
}

#[test]
fn whoever_brings_grain_to_the_store_takes_a_sledge() {
    let brought = |sledge: bool| {
        let (mut w, i, at) = meadow();
        ripe_field(&mut w, 14, 8, &at);
        if sledge {
            team(&mut w, i);
        }
        // Somebody of the same village is at the store.
        let (j, store) = (1, at(3, 8));
        let plot = w.plot_for(A_HUT, store, 0);
        w.put_up(A_HUT, plot).unwrap();
        let h = w.home_on(store).unwrap();
        (w.agents.energy[j], w.agents.age[j]) = (80.0, 2 * ADULT);
        (w.homes.owner[h], w.homes.house[h], w.agents.home[j]) =
            (w.agents.uid[j], w.agents.house[j], store as i32);
        (w.agents.x[j], w.agents.y[j]) = w.map.grid.centre(store);
        w.known.set(i, j, 0.9);
        w.known.set(j, i, 0.9);
        w.look_around();
        let v = w.dedicate(j).unwrap();
        (w.agents.village[i], w.agents.village[j]) = (v as i32, v as i32);
        let from = w.tick;
        while w.tick - from < 380 {
            let next = (0..w.plants.len())
                .filter(|&f| w.plants.biomass[f] > 0.0 && w.plants.grain[f] > 0.3)
                .map(|f| w.plants.tile[f] as usize)
                .next();
            let Some(t) = next else { break };
            w.order(i, CARRY, store, None);
            (w.agents.errand[i], w.agents.errand_from[i]) =
                (Good::Food as u8, Spot::Ground(t).code());
            if on(&mut w, i, 150, |_| ()).is_none_or(|took| took < 1) {
                w.step(&vec![REST; w.agents.len()]);
            }
        }
        rests(&mut w, 100);
        (w.villages.brought[v], w.teams.hauled.iter().sum::<f64>())
    };
    let ((by_hand, none), (with, hauled)) = (brought(false), brought(true));
    assert!(none == 0.0 && hauled > 10.0, "{hauled} by sledge");
    assert!(with > 1.5 * by_hand, "{with} with a sledge, {by_hand} by hand");
}

#[test]
fn a_taught_ox_stays_calm_and_goes_to_its_hay() {
    let (mut w, i, at) = meadow();
    let (_, a) = team(&mut w, i);
    // Another one beside it is struck, and then somebody it doesn't know comes by.
    w.alarm(
        (0..w.animals.len())
            .find(|&b| b != a && w.animals.owner[b] == w.animals.owner[a])
            .unwrap_or(a),
    );
    w.animals.calm[a] = 0.1;
    (w.agents.x[1], w.agents.y[1]) = (w.animals.x[a] + 1.0, w.animals.y[a]);
    w.agents.energy[1] = 80.0;
    w.look_around();
    rests(&mut w, 30);
    assert_ne!(w.animals.mode[a], isosim_engine::world::animals::FLEEING);
    // All around is bare, and there is a stack by the home.
    w.tiles.grass.fill(0.0);
    let stack = at(5, 3);
    w.tiles.hay[stack] = 60.0;
    let (x, y) = w.map.grid.centre(at(15, 8));
    (w.animals.x[a], w.animals.y[a], w.animals.calm[a], w.animals.food[a]) = (x, y, 1.0, 40.0);
    rests(&mut w, 400);
    assert!(w.tiles.hay[stack] < 50.0, "{} left", w.tiles.hay[stack]);
}

#[test]
fn the_load_of_an_ox_that_died_lies_in_the_field() {
    let (mut w, i, at) = meadow();
    let (t, (p, a)) = (at(16, 9), team(&mut w, i));
    leaves_sledge(&mut w, i, (p, a), t, 20.0);
    w.animals.food[a] = 0.0;
    w.animals.errand[a] = IDLES;
    rests(&mut w, 5);
    assert!(w.teams.load[p] <= 0.0 && w.tiles.pile[t] > 15.0, "{} in the field", w.tiles.pile[t]);
}

/// A field of beds, an ox that stands on one of them, and somebody else who is at that bed.
#[test]
fn an_ox_on_a_bed_that_is_taken_can_still_be_fetched() {
    let (mut w, i, at) = meadow();
    let (p, a) = team(&mut w, i);
    let bed = at(14, 8);
    (w.animals.x[a], w.animals.y[a]) = w.map.grid.centre(bed);
    for (x, y) in (0..24).map(|k| (14 + k % 6, 8 + k / 6)) {
        let f = sow(&mut w, at(x, y));
        w.plants.care[f] = 0.2;
    }
    w.has_limits = true;
    (w.agents.energy[1], w.agents.age[1]) = (80.0, 2 * ADULT);
    (w.agents.x[1], w.agents.y[1]) = w.map.grid.centre(bed);
    w.order(1, TEND, bed, None);
    let what = w.use_of(1, FARM, bed).unwrap();
    let fill = |w: &mut World| {
        for j in 1..w.agents.len() {
            (w.agents.energy[j], w.agents.water[j], w.agents.age[j]) = (80.0, 80.0, 2 * ADULT);
            (w.agents.x[j], w.agents.y[j]) = w.map.grid.centre(bed);
            w.take_place(j, what, bed);
        }
    };
    fill(&mut w);
    assert!(!w.has_room(i, what, bed), "others are at that bed");
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(at(9, 8));
    w.look_around();
    w.order(i, TEND, at(16, 10), None);
    for _ in 0..40 {
        if w.agents.leads[i] >= 0 {
            break;
        }
        let Do::Act(act) = w.pursue(i) else {
            panic!("it gave up at {:?}", w.map.grid.place(w.tile(i)))
        };
        let mut acts = vec![REST; w.agents.len()];
        acts[i] = act;
        w.step(&acts);
        fill(&mut w);
    }
    assert_eq!(w.agents.leads[i], p as i32);
}
