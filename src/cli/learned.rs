//! What a training changed in how people live: the brains that the page has, and people who never learned anything,
//! each on the same fresh islands for a year. Writes web/data/learned.json for the page.

use std::fmt::Write;

use rayon::prelude::*;

use isosim_engine::brain::genome::{of, random, Genome, GENES};
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::chronicle::{Chronicle, What};
use isosim_engine::evolution::judge::name_of;
use isosim_engine::evolution::moments::{ask, MOMENTS};
use isosim_engine::evolution::population::{Creature, Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;

use super::{error, mean, Done};

const SCHOOL: &str = "web/data/school.bin";
const OUT: &str = "web/data/learned.json";
const ISLANDS: usize = 48; // on 12, villages with a store came out at 2.5 and at 1.7 for the same people
const ASKED_ON: usize = 12;
const FRESH: u64 = 81_000;
const UNTRAINED: usize = 24; // brains that know nothing, all different

/// What is counted at the end of a year: as it stands on the page, and whether more of it is better.
const COUNTS: [(&str, bool); 6] = [
    ("People alive for every 100 who landed", true),
    ("Starved, of every 100 who lived there", false),
    ("Huts built by every 100", true),
    ("Children who grew up", true),
    ("Gifts of food by each person", true),
    ("Villages with a store", true),
];
/// Which of MOMENTS the page tells of.
const HABITS: [usize; 5] = [0, 1, 2, 4, 5];

fn live(stock: &[Creature], k: usize) -> [f64; COUNTS.len()] {
    let set = Settings { w: 96, h: 96, founders: 100, parts: EVERY_PART };
    let customs = Customs { mind: WHOLE, frozen: true, ..Customs::default() };
    let mut p = Population::new(set, FRESH + k as u64, stock.to_vec(), customs);
    let mut c = Chronicle::begin(&p.world, |_| 1.0);
    while p.world.tick < YEAR && p.world.alive() > 0 {
        p.tick();
        c.note(&p.world);
    }
    let [s, _] = c.both();
    let all = (s.landed + s.born) as f64;
    let stores = c.moments.iter().filter(|m| m.what == What::Store).map(|m| m.group).collect::<std::collections::BTreeSet<_>>();
    [
        100.0 * s.alive as f64 / s.landed as f64,
        100.0 * s.starved as f64 / all,
        100.0 * s.huts as f64 / all,
        s.grown_up as f64,
        s.gifts as f64 / all,
        stores.len() as f64,
    ]
}
pub fn run() -> Done {
    let file = std::fs::read(SCHOOL)?;
    let numbers: Vec<f32> = file.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    let n = numbers[0] as usize;
    if numbers.len() != 1 + n + n * GENES {
        return Err("the brains in web/data/school.bin are of another size than this engine's".into());
    }
    let brains: Vec<Genome> = numbers[1 + n..].chunks_exact(GENES).map(of).collect();
    let mut dice = Rng::from_seed(FRESH);
    let nothing: Vec<Genome> = (0..UNTRAINED).map(|_| random(&mut dice)).collect();
    let steps: Vec<f32> = [0.0].into_iter().chain(numbers[1..1 + n].iter().copied()).collect();

    let peoples: Vec<Vec<Creature>> =
        [nothing.iter().map(stock::one).collect()].into_iter().chain(brains.iter().map(|b| vec![stock::one(b)])).collect();
    let runs: Vec<(usize, usize)> = (0..peoples.len()).flat_map(|b| (0..ISLANDS).map(move |k| (b, k))).collect();
    let lived: Vec<_> = runs.into_par_iter().with_max_len(1).map(|(b, k)| live(&peoples[b], k)).collect();
    let of_brain = |b: usize, m: usize| -> Vec<f64> { lived[b * ISLANDS..][..ISLANDS].iter().map(|v| v[m]).collect() };

    // The last brain lives there, and all of them are asked, itself as a stranger too, so that nobody has a head start.
    let mut asked = vec![brains[n - 1].clone(), nothing[0].clone()];
    asked.extend(brains.iter().cloned());
    let told = ask(&asked, ASKED_ON, FRESH);

    let list = |v: Vec<f64>| v.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(", ");
    let mut out = String::from("{\n");
    writeln!(out, "  \"brain\": \"{}\",", name_of(&numbers[numbers.len() - GENES..]))?;
    writeln!(out, "  \"steps\": {steps:?},\n  \"islands\": {ISLANDS},\n  \"counts\": [")?;
    for (m, (name, better)) in COUNTS.iter().enumerate() {
        let means = list((0..=n).map(|b| mean(&of_brain(b, m))).collect());
        let errors = list((0..=n).map(|b| error(&of_brain(b, m))).collect());
        let end = if m + 1 < COUNTS.len() { "," } else { "" };
        writeln!(out, "    {{ \"name\": \"{name}\", \"better\": {better}, \"mean\": [{means}], \"error\": [{errors}] }}{end}")?;
    }
    writeln!(out, "  ],\n  \"habits\": [")?;
    for (k, &m) in HABITS.iter().enumerate() {
        let answers = |j: usize| list((0..=n).map(|b| mean(&told[b + 1][m].iter().map(|a| 100.0 * a[j]).collect::<Vec<_>>())).collect());
        let end = if k + 1 < HABITS.len() { "," } else { "" };
        writeln!(out, "    {{ \"moment\": {m}, \"name\": \"{}\", \"before\": [{}], \"after\": [{}] }}{end}", MOMENTS[m].name, answers(0), answers(1))?;
    }
    writeln!(out, "  ]\n}}")?;
    std::fs::write(OUT, &out)?;
    println!("{out}");
    Ok(())
}
