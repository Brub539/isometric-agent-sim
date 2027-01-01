//! What the world promises about buckets that stand about, water poured where one wants it, and answering a fire.

use isosim_engine::constants::*;
use isosim_engine::goals::Do;
use isosim_engine::settings::Settings;
use isosim_engine::simulation::World;
use isosim_engine::world::owners::Whose;
use isosim_engine::world::Kind;

/// A summer morning on an island where people live, the grown ones, and a hut with fresh water two to five tiles away.
fn morning(seed: u64) -> Option<(World, Vec<usize>, usize)> {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 60, parts: EVERY_PART }, seed);
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 60;
    w.weather = [0, 0];
    w.look_around();
    let grown: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT && w.agents.energy[i] > 0.0).collect();
    let far = |t: usize, n: usize| {
        let ((x, y), (u, v)) = (w.map.grid.place(t), w.map.grid.place(n));
        (x - u).abs().max((y - v).abs())
    };
    let wet: Vec<usize> = (0..w.map.kind.len()).filter(|&n| w.tiles.wet[n] && w.map.kind[n] == FRESH).collect();
    let hut = (0..w.homes.len()).filter(|&h| w.homes.strength[h] >= HUT).map(|h| w.homes.tile[h] as usize);
    let hut = hut.into_iter().find(|&t| (2..=5).contains(&wet.iter().map(|&n| far(t, n)).min().unwrap_or(99)));
    hut.map(|t| (w, grown, t))
}

fn some() -> (World, Vec<usize>, usize) {
    (900..).find_map(|seed| morning(seed).filter(|m| find_bare(&m.0).is_some())).unwrap()
}

/// Puts i on tile t with free hands, and gives it a bucket with so much water.
fn put(w: &mut World, i: usize, t: usize, bucket: f64, water: f64) {
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    let a = &mut w.agents;
    (a.held[i], a.held_look[i], a.load[i], a.asleep[i]) = (0.0, -1, 0.0, 0);
    (a.bucket[i], a.pail[i], a.water[i], a.energy[i]) = (bucket, water, 50.0, a.cap[i]);
}

/// Bare dry ground with bare ground around it.
fn bare(w: &World) -> usize {
    find_bare(w).unwrap()
}

fn find_bare(w: &World) -> Option<usize> {
    let free = |t: usize| w.map.kind[t] == GRASS && w.home_on(t).is_none() && w.tiles.work[t] < 0 && !w.tiles.wet[t] && w.tiles.fire[t] <= 0;
    (0..w.map.kind.len()).find(|&t| {
        let (x, y) = w.map.grid.place(t);
        (0..9).all(|k| w.map.grid.tile(x + k % 3 - 1, y + k / 3 - 1).is_some_and(|n| free(n) && w.map.level[n] == w.map.level[t] && w.drinks_from(0, n).is_none()))
    })
}

fn does(w: &mut World, i: usize, act: u8) {
    let mut acts = vec![REST; w.agents.len()];
    acts[i] = act;
    w.step(&acts);
}

#[test]
fn a_bucket_stands_where_it_was_set_down_with_its_water_and_others_can_take_it() {
    let (mut w, grown, _) = some();
    let t = bare(&w);
    let (i, j) = (grown[0], *grown.iter().find(|&&j| w.agents.house[j] != w.agents.house[grown[0]]).unwrap());
    put(&mut w, i, t, 1.0, 0.9);
    w.begin_goal(i, IDLE, t, None);
    does(&mut w, i, SET_BUCKET);
    assert_eq!((w.agents.bucket[i], w.agents.pail[i]), (0.0, 0.0));
    let k = w.buckets_on(t).next().unwrap();
    assert!(w.buckets.water[k] > 0.85 && w.buckets.whose[k] == Whose::House(w.agents.house[i]).code());
    // Thirst can be quenched from it, by its family.
    w.agents.water[i] = 40.0;
    assert!(w.can(i, DRINK_UP));
    does(&mut w, i, DRINK_UP);
    assert!(w.agents.water[i] > 40.0 && w.buckets.water[k] < 0.85);
    // Somebody else carries it off, and that is noted.
    put(&mut w, j, t, 0.0, 0.0);
    w.begin_goal(j, IDLE, t, None);
    w.look_around();
    does(&mut w, j, SET_BUCKET);
    assert!(w.agents.bucket[j] > 0.9 && w.agents.pail[j] > 0.1 && w.buckets_on(t).next().is_none());
    assert!(w.events.iter().any(|e| e.kind == Kind::Pilfered));
    assert_eq!(w.agents.bucket_whose[j], Whose::House(w.agents.house[i]).code());
}

#[test]
fn water_goes_where_one_wants_it() {
    let (mut w, grown, _) = some();
    let (t, i) = (bare(&w), grown[0]);
    let (x, y) = w.map.grid.place(t);
    let beside = w.map.grid.tile(x + 1, y).unwrap();
    put(&mut w, i, t, 1.0, 1.0);
    w.weather = [0, 0];
    let (here, there) = (w.tiles.moist[t], w.tiles.moist[beside]);
    w.agents.pail_to[i] = beside as i32;
    does(&mut w, i, POUR);
    assert!(w.tiles.moist[beside] > there + 0.1 && w.tiles.moist[t] < here + 0.05);
    // Into another bucket, and only what fits.
    put(&mut w, i, t, 1.0, 0.5);
    does(&mut w, i, SET_BUCKET);
    put(&mut w, i, t, 1.0, 1.0);
    w.agents.pail_to[i] = INTO_ANOTHER;
    does(&mut w, i, POUR);
    let k = w.buckets_on(t).next().unwrap();
    assert!((w.buckets.water[k] - 1.0).abs() < 0.01 && (w.agents.pail[i] - 0.5).abs() < 0.01);
}

#[test]
fn a_burning_hut_takes_several_buckets_and_each_lowers_the_fire() {
    let (mut w, grown, t) = some();
    let i = grown[0];
    let h = w.home_on(t).unwrap();
    w.homes.strength[h] = SOUND_HUT;
    let lit = |w: &mut World| {
        w.tiles.doused.fill(0.0);
        w.set_ablaze(t);
        (0..12).for_each(|_| w.burn_on());
        w.tiles.blaze[t]
    };
    let before = lit(&mut w);
    assert!(before > 0.6, "it burns: {before}");
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    let mut heat = before;
    for k in 0..4 {
        (w.agents.bucket[i], w.agents.pail[i], w.agents.pail_to[i], w.weather) = (1.0, 1.0, t as i32, [0, 0]);
        does(&mut w, i, POUR);
        assert!(w.tiles.blaze[t] < heat, "bucket {k}");
        assert!(k > 0 || w.tiles.blaze[t] > 0.3, "one is not enough");
        heat = w.tiles.blaze[t];
    }
    assert!(heat < 0.3, "{heat} after four");
    // The same all at once on bare ground is out with one.
    let g = bare(&w);
    (w.tiles.grass[g], w.tiles.moist[g]) = (1.0, 0.0);
    w.set_ablaze(g);
    (0..5).for_each(|_| w.burn_on());
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(g);
    (w.agents.bucket[i], w.agents.pail[i]) = (1.0, 1.0);
    w.pour(i, g);
    assert_eq!(w.tiles.blaze[g], 0.0);
}

/// What is left of a hut that burns when so many people near by are told to answer it, so many of them with a
/// bucket; how often a bucket went from hand to hand; and how many buckets are still borrowed at the end.
fn answered(seed: u64, people: usize, buckets: usize) -> Option<(f64, usize, usize)> {
    let (mut w, mut grown, t) = morning(seed)?;
    let h = w.home_on(t).unwrap();
    w.homes.strength[h] = SOUND_HUT;
    let (x, y) = w.map.grid.centre(t);
    let far = |w: &World, i: usize| (w.agents.x[i] - x).hypot(w.agents.y[i] - y);
    grown.sort_by(|&p, &q| far(&w, p).total_cmp(&far(&w, q)));
    grown.truncate(people);
    for (k, &i) in grown.iter().enumerate() {
        let at = w.ground(i);
        put(&mut w, i, at, (k < buckets) as u8 as f64, 0.0);
    }
    w.set_ablaze(t);
    if w.tiles.blaze[t] <= 0.0 {
        return None;
    }
    grown.iter().for_each(|&i| w.order(i, ANSWER_FIRE, t, None));
    let mut passed = 0;
    for _ in 0..200 {
        let mut acts = vec![REST; w.agents.len()];
        for &i in grown.iter().filter(|&&i| w.agents.goal[i] == ANSWER_FIRE).collect::<Vec<_>>() {
            match w.pursue(i) {
                Do::Act(act) => acts[i] = act,
                _ => w.begin_goal(i, IDLE, w.tile(i), None),
            }
        }
        w.step(&acts);
        passed += w.events.iter().filter(|e| e.kind == Kind::HandedOn).count();
    }
    let borrowed = grown.iter().filter(|&&i| w.agents.borrowed[i] && w.agents.goal[i] != ANSWER_FIRE).count();
    Some((w.homes.strength[h] / SOUND_HUT, passed, borrowed))
}

#[test]
fn many_save_a_hut_that_nobody_would_and_buckets_go_from_hand_to_hand() {
    let all = |people, buckets| {
        let runs: Vec<_> = (900..912).filter_map(|seed| answered(seed, people, buckets)).collect();
        let n = runs.len() as f64;
        assert_eq!(runs.iter().map(|r| r.2).sum::<usize>(), 0, "what was borrowed is given back");
        (runs.iter().map(|r| r.0).sum::<f64>() / n, runs.iter().map(|r| r.1).sum::<usize>())
    };
    let (none, one, ten) = (all(0, 0), all(1, 1), all(10, 5));
    assert!(none.0 < 0.15, "alone it burns down: {}", none.0);
    assert!(ten.0 > none.0 + 0.3 && ten.0 > one.0 + 0.1, "{} by ten, {} by one", ten.0, one.0);
    assert!(ten.1 > 10 && one.1 == 0, "handed on {} times", ten.1);
}

#[test]
fn whoever_brings_water_home_keeps_it_there_in_a_bucket() {
    let (mut w, grown, _) = some();
    let near = |i: &&usize| w.agents.home[**i] >= 0 && w.home_on(w.agents.home[**i] as usize).is_some();
    let mut done = 0;
    for &i in grown.iter().filter(near).take(8).collect::<Vec<_>>() {
        let mut w = w.clone();
        let (home, at) = (w.agents.home[i] as usize, w.ground(i));
        put(&mut w, i, at, 1.0, 0.0);
        w.order(i, BRING_WATER, home, None);
        for _ in 0..300 {
            let mut acts = vec![REST; w.agents.len()];
            match w.pursue(i) {
                Do::Act(act) => acts[i] = act,
                Do::Done => {
                    assert!(w.water_kept(home).0 > 0.5);
                    done += 1;
                    break;
                }
                Do::Stuck => break,
            }
            w.step(&acts);
        }
    }
    assert!(done >= 4, "{done} of 8");
    // Rain fills what stands in the open and the sun dries it.
    let t = bare(&w);
    put(&mut w, grown[0], t, 1.0, 0.2);
    does(&mut w, grown[0], SET_BUCKET);
    let k = w.buckets_on(t).next().unwrap();
    for (storm, more) in [(1000, true), (0, false)] {
        let was = w.buckets.water[k];
        for _ in 0..40 {
            w.weather = [storm, 0];
            does(&mut w, grown[0], REST);
        }
        assert_eq!(w.buckets.water[k] > was, more);
    }
}

#[test]
fn without_this_part_nobody_sets_a_bucket_down_or_answers_a_fire() {
    let (mut w, grown, t) = some();
    w.has_buckets = false;
    let i = grown[0];
    let g = bare(&w);
    put(&mut w, i, g, 1.0, 1.0);
    does(&mut w, i, SET_BUCKET);
    assert!(w.agents.bucket[i] == 1.0 && w.buckets.sound.is_empty());
    w.set_ablaze(t);
    let mut s = isosim_engine::agent::senses::Senses::default();
    w.sense(i, &mut s);
    s.goals[5] = t as i32;
    let can = w.on_offer(i, &s);
    assert!((0..CHOICES).all(|c| !can[c] || goal_of(c, IDLE) != ANSWER_FIRE));
}
