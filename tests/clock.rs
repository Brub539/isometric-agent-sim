//! One clock for all. The world knows nothing but its own ticks, everybody and everything lives
//! through the same ones, and every rate is given for one of them.

use std::fs::{read_dir, read_to_string};
use std::path::Path;

use isosim_engine::brain::genome::{random, GENES};
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::web;

/// People are all alike here, unless a test is about how they differ.
const EVERYTHING: u32 = EVERY_PART & !NATURE;

/// What an island without people adds up to in two years: leaves, wet and rich ground, grass, trees,
/// fresh water, grazers and hunters.
fn left_alone(seed: u64, often: i32) -> [f64; 8] {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 0, parts: EVERYTHING }, seed);
    w.often = often;
    let mut sums = [0.0; 8];
    for tick in 1..=2 * YEAR {
        w.step(&[]);
        if tick % 100 == 0 {
            let of = |kind| {
                let all = w.animals.food.iter().zip(&w.animals.kind);
                all.filter(|&(&food, &k)| food > 0.0 && k == kind).count() as f64
            };
            let t = &w.tiles;
            let all = [&w.plants.biomass, &t.moist, &t.rich, &t.grass, &t.trees, &w.waters];
            let all = all.iter().map(|v| v.iter().sum()).chain([of(GRAZER), of(HUNTER)]);
            all.zip(&mut sums).for_each(|(v, sum): (f64, _)| *sum += v);
        }
    }
    sums
}

/// Soil, plants, heaps and tracks are looked after once in several ticks, for all of those at once.
/// Twice as often has to come to the same, or the rates aren't rates.
#[test]
fn how_often_slow_things_are_looked_after_makes_no_difference() {
    let years = |often| {
        let all: Vec<[f64; 8]> = std::thread::scope(|s| {
            let runs: Vec<_> =
                (0..48).map(|seed| s.spawn(move || left_alone(seed, often))).collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        });
        all.into_iter().fold([0.0; 8], |sum, one| std::array::from_fn(|k| sum[k] + one[k]))
    };
    let (usual, twice) = (years(1), years(2));
    for k in 0..8 {
        // Hunters are few, and what hunts and is hunted swings widely: on 8 islands chance alone makes a tenth for cattle.
        let chance = if k == 7 { 0.3 } else { 0.1 };
        assert!((twice[k] / usual[k] - 1.0).abs() < chance, "number {k}: {usual:?} and {twice:?}");
    }
}

/// The page draws a few ticks at a time, or many when it is told to hurry.
#[test]
fn it_makes_no_difference_how_many_ticks_are_lived_at_once() {
    let brain = random(&mut Rng::from_seed(1));
    assert_eq!(brain.len(), GENES);
    let live = |some: &[usize]| {
        unsafe { web::begin(48, 60, 3.0, brain.as_ptr(), 0) };
        some.iter()
            .cycle()
            .scan(0, |lived, n| {
                *lived += n;
                (*lived <= YEAR as usize).then(|| web::tick(*n))
            })
            .for_each(drop);
        ["agents.x", "agents.energy", "animals.x", "plants.biomass", "tiles.pile"].map(|name| {
            assert!(unsafe { web::column(name.as_ptr(), name.len()) }, "{name}");
            let [at, n, size, _] = unsafe { *web::answer().cast::<[usize; 4]>() };
            unsafe { std::slice::from_raw_parts(at as *const u8, n * size) }.to_vec()
        })
    };
    let one = live(&[1]);
    assert!(one.iter().all(|c| !c.is_empty()));
    assert!(one == live(&[80]) && one == live(&[1, 7, 40, 2]), "a year in other steps is another");
}

/// Nothing in the world, in a body or in a mind may ask what time it really is.
#[test]
fn the_world_reads_no_other_clock() {
    fn look(at: &Path) {
        if at.is_dir() {
            return read_dir(at).unwrap().for_each(|e| look(&e.unwrap().path()));
        }
        let text = read_to_string(at).unwrap();
        for word in ["Instant", "SystemTime", "std::time"] {
            assert!(!text.contains(word), "{} reads {word}", at.display());
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for part in ["world", "agent", "brain", "evolution", "training", "simulation.rs"] {
        look(&src.join(part));
    }
}
