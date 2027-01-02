//! The story of the island is what happened there, and to look at it changes nothing.

use isosim_engine::agent::arrival::BAND;
use isosim_engine::brain::genome::{of, Genome, GENES};
use isosim_engine::brain::reasons::{Usual, FACTORS, MEMORIES};
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::chronicle::{Chronicle, What};
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;

/// The brain of the page.
fn trained() -> Genome {
    let file = std::fs::read("web/data/school.bin").unwrap();
    let numbers: Vec<f32> = file.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    of(&numbers[numbers.len() - GENES..])
}

fn island(seed: u64) -> Population {
    let set = Settings { w: 96, h: 96, founders: 100, parts: EVERY_PART };
    Population::new(set, seed, vec![stock::one(&trained())], Customs { mind: WHOLE, ..Customs::default() })
}

#[test]
fn the_story_counts_everybody() {
    let mut p = island(15);
    let mut c = Chronicle::begin(&p.world, |_| 1.0);
    for _ in 0..2 * DAY {
        p.tick();
        c.note(&p.world);
    }
    let [all, none] = c.both();
    assert_eq!(all.alive, p.world.alive(), "everybody alive is known");
    assert_eq!(all.landed + all.born - all.died, all.alive, "nobody comes or goes unseen");
    assert_eq!(none, Default::default());
    let of = |what: What| c.moments.iter().filter(|m| m.what == what).count();
    assert!(of(What::Landed) >= 2, "bands land");
    assert!(of(What::FirstHut) >= 1, "somebody builds");
    let mut firsts: Vec<_> = c.moments.iter().filter(|m| m.what == What::FirstHut).map(|m| m.group).collect();
    let n = firsts.len();
    firsts.dedup();
    assert_eq!(firsts.len(), n, "a group has one first hut");
    assert!(c.moments.windows(2).all(|m| m[0].tick <= m[1].tick), "in the order in which it happened");
}

#[test]
fn a_look_at_the_story_changes_nothing() {
    let (mut p, mut q) = (island(4), island(4));
    let mut c = Chronicle::begin(&p.world, |_| 1.0);
    for t in 0..400 {
        p.tick();
        q.tick();
        c.note(&p.world);
        if t % 50 == 0 {
            let usual = Usual::of(p.brains.iter().flatten().map(|b| &**b));
            p.brains.iter().flatten().for_each(|b| drop(b.weigh(&usual)));
        }
    }
    assert_eq!(p.world.agents.x, q.world.agents.x);
    assert_eq!(p.world.agents.energy, q.world.agents.energy);
}

#[test]
fn an_island_that_is_tidied_lives_on_as_it_would_have() {
    let (mut p, mut q) = (island(4), island(4));
    for t in 0..400 {
        p.tick();
        q.tick();
        if t % 90 == 30 {
            p.tidy();
        }
    }
    assert_eq!(p.world.agents.x, q.world.agents.x);
    assert_eq!(p.world.agents.energy, q.world.agents.energy);
}

#[test]
fn some_bands_can_come_without_a_training() {
    let mut p = island(7);
    let untrained = |w: &isosim_engine::simulation::World, i: usize| w.agents.house[i] as usize / BAND % 2 == 0;
    p.unlearn(untrained);
    let mut c = Chronicle::begin(&p.world, |i| if untrained(&p.world, i) { 0.0 } else { 1.0 });
    let [a, b] = c.both();
    assert!(a.landed > 20 && b.landed > 20);
    for _ in 0..DAY {
        p.tick();
        c.note(&p.world);
    }
    let [a, b] = c.both();
    assert_eq!(a.alive + b.alive, p.world.alive());
    let left = |s: isosim_engine::evolution::chronicle::Side| s.alive as f64 / s.landed as f64;
    assert!(left(a) > left(b), "trained people live better: {} against {}", left(a), left(b));
}

#[test]
fn every_input_belongs_to_one_reason() {
    let (mut me, mut place) = (vec![0; SELF], vec![0; PLACE]);
    for f in &FACTORS {
        f.me.iter().for_each(|&k| me[k] += 1);
        f.place.iter().for_each(|&k| place[k] += 1);
    }
    let odd = |all: &[i32], but: &[usize]| -> Vec<usize> { (0..all.len()).filter(|k| all[*k] != 1 && !but.contains(k)).collect() };
    assert_eq!(odd(&me, &[S_ONE]), [0; 0], "inputs about oneself that are in no factor, or in two");
    assert_eq!(odd(&place, &[]), [0; 0], "inputs about a place that are in no factor, or in two");
}

#[test]
fn reasons_are_what_the_brain_would_have_done() {
    let mut p = island(9);
    for _ in 0..300 {
        p.tick();
    }
    let mut asked = 0;
    for b in p.brains.iter().flatten().filter(|b| b.choice.chance > 0.0) {
        let w = b.weigh(&Usual::of([&**b].into_iter())).unwrap();
        assert_eq!(w.without.len(), MEMORIES + 1);
        assert!(w.chance + 1e-5 >= b.choice.chance, "a goal is as likely as its places together");
        // Whoever is as people usually are has no reason in how it feels.
        for (f, [chance, ..]) in FACTORS.iter().zip(&w.without).filter(|(f, _)| f.place.is_empty() && f.name != "nature") {
            assert!((chance - w.chance).abs() < 1e-5, "{} changed nothing and still weighs", f.name);
        }
        asked += 1;
    }
    assert!(asked > 20);
}

/// The page has a word for every kind of line and for every reason, in the same order.
#[test]
fn the_page_has_words_for_all_of_it() {
    let words = std::fs::read_to_string("web/src/why.js").unwrap();
    let named: Vec<&str> = words.lines().filter_map(|l| l.trim().strip_prefix("[\"")?.split('"').next()).collect();
    let factors: Vec<&str> = FACTORS.iter().map(|f| f.name).chain(["memory"]).collect();
    assert_eq!(named, factors);
    let story = std::fs::read_to_string("web/src/story.js").unwrap();
    let told: Vec<&str> = story.lines().filter_map(|l| l.strip_prefix("  ")?.split_once(": {").map(|p| p.0)).collect();
    let last = What::MovedOn as usize;
    assert_eq!(told.len(), last + 1, "{told:?}");
    assert_eq!(told[last], "MovedOn");
}

#[test]
fn a_first_boat_and_a_first_catch_are_told_once() {
    // Nine of ten islands see both within two days; on this one all four groups do.
    let mut p = island(12);
    let mut c = Chronicle::begin(&p.world, |_| 1.0);
    let mut caught = 0;
    for tick in 0..2 * DAY {
        // Those who never learned it hardly ever set out by themselves: now and then a few are told to.
        if tick % 100 == 50 {
            let goal = if tick < DAY { BUILD_BOAT } else { FISHING };
            for i in (0..p.world.agents.len()).step_by(4).filter(|&i| p.world.agents.energy[i] > 0.0 && p.world.agents.age[i] >= ADULT).collect::<Vec<_>>() {
                if let Some((t, who)) = p.world.place_for(i, goal) {
                    p.order(i, goal, t, who);
                }
            }
        }
        p.tick();
        c.note(&p.world);
        caught += (0..p.world.boats.len()).filter(|&b| p.world.boats.landed_at[b] >= p.world.tick - 1).count();
    }
    let of = |what: What| c.moments.iter().filter(|m| m.what == what).map(|m| m.group).collect::<Vec<_>>();
    let (boats, catches) = (of(What::FirstBoat), of(What::FirstCatch));
    println!("{boats:?} {catches:?} {caught}");
    for mut all in [boats, catches] {
        assert!(!all.is_empty());
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n, "once for each group");
    }
}
