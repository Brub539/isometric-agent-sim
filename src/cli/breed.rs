//! Peoples live, breed and die on their own, without newcomers and without any cap. Prints how they
//! fare as time goes on, and saves some of them on the way. lottery: whose genes are passed on is chance.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use isosim_engine::brain::genome::Mutation;
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::world::Kind;
use rayon::prelude::*;

use super::{mean, Done, all};

const ISLANDS: usize = 20;
const SIZE: usize = 128;
/// How brains change from parent to child.
const MUTATION: Mutation = Mutation { odds: 0.004, size: 0.3 };
/// Lines printed over the whole time, how many of them come with a save, and creatures in each.
const LINES: usize = 50;
const SAVES: usize = 10;
const SAVED: usize = 64;
const BLOCK: usize = 8;

/// One island over some time.
#[derive(Default)]
struct Span {
    alive: f64,
    lived: f64,
    dead: f64,
    generation: f64,
    genes: [f64; BODY_GENES],
    /// The largest family, and its share of everyone.
    leader: i32,
    leading: f64,
    /// Gifts, robberies, and deaths that people dealt.
    gifts: f64,
    robberies: f64,
    killed: f64,
    /// Which parts of the island people live in, each BLOCK tiles wide.
    places: BTreeSet<(usize, usize)>,
}

fn live(p: &mut Population, ticks: usize) -> Span {
    let mut s = Span::default();
    for _ in 0..ticks {
        p.tick();
        s.lived += p.world.alive() as f64;
        let died = &p.world.agents.died;
        s.dead += died.iter().filter(|&&why| why != LIVING).count() as f64;
        s.killed += died.iter().filter(|&&why| why == FOUGHT).count() as f64;
        s.gifts += p.world.events.iter().filter(|e| e.kind == Kind::Gave).count() as f64;
        s.robberies += p.world.events.iter().filter(|e| e.kind == Kind::Robbed).count() as f64;
    }
    let a = &p.world.agents;
    let mut families = BTreeMap::new();
    for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
        s.alive += 1.0;
        s.generation += a.generation[i] as f64;
        s.places.insert((a.x[i] as usize / BLOCK, a.y[i] as usize / BLOCK));
        (0..BODY_GENES).for_each(|g| s.genes[g] += a.genes[i][g]);
        *families.entry(a.line[i]).or_insert(0.0) += 1.0;
    }
    if let Some((&line, &n)) = families.iter().max_by(|a, b| f64::total_cmp(a.1, b.1)) {
        (s.leader, s.leading) = (line, n / s.alive);
        s.generation /= s.alive;
        s.genes = s.genes.map(|g| g / s.alive);
    }
    s
}

pub fn run(args: &[String]) -> Done {
    let (out, seed, days): (_, u64, usize) =
        (Path::new(&args[0]), args[2].parse()?, args[3].parse()?);
    std::fs::create_dir_all(out)?;
    let mut founders = stock::load(Path::new(&args[1]))?;
    if founders.len() == 1 {
        founders = stock::varied(&founders[0].brain[..], SAVED, MUTATION, seed);
    }
    let lottery = args.get(4).is_some_and(|v| v == "lottery");
    let set = Settings { w: SIZE, h: SIZE, founders: SIZE * SIZE / 90, parts: all() };
    let customs = Customs { mind: WHOLE, mutation: MUTATION, lottery, ..Customs::default() };
    let begin = |k: usize| Population::new(set, seed + k as u64, founders.clone(), customs);
    let mut islands: Vec<Population> = (0..ISLANDS).into_par_iter().map(begin).collect();

    println!(
        "day lasting alive least most generation life gifts robberies killed leading new_leaders \
         new_places genes people_on_each"
    );
    let mut before: Vec<Span> = (0..ISLANDS).map(|_| Span::default()).collect();
    let lines = LINES.min(days);
    for line in 1..=lines {
        let ticks = days * DAY as usize / lines;
        let spans: Vec<Span> =
            islands.par_iter_mut().with_max_len(1).map(|p| live(p, ticks)).collect();
        let there: Vec<&Span> = spans.iter().filter(|s| s.alive > 1.0).collect();
        if there.is_empty() {
            println!("Nobody is left after {} days.", line * days / lines);
            break;
        }
        let of = |f: &dyn Fn(&Span) -> f64| there.iter().map(|s| f(s)).collect::<Vec<f64>>();
        let alive = of(&|s| s.alive);
        let sum = |f: &dyn Fn(&Span) -> f64| of(f).iter().sum::<f64>();
        let dead = sum(&|s| s.dead).max(1.0);
        let pairs = || spans.iter().zip(&before).filter(|(s, _)| s.alive > 1.0);
        let changed = pairs().filter(|(s, was)| s.leader != was.leader).count();
        // The share of the places lived in where nobody lived the last time.
        let new: Vec<f64> = pairs()
            .map(|(s, was)| s.places.difference(&was.places).count() as f64 / s.places.len() as f64)
            .collect();
        let genes: Vec<String> =
            (0..BODY_GENES).map(|g| format!("{:.2}", mean(&of(&|s| s.genes[g])))).collect();
        println!(
            "{} {} {:.0} {:.0} {:.0} {:.1} {:.0} {:.2} {:.2} {:.2} {:.2} {changed} {:.2} {} {}",
            line * days / lines,
            there.len(),
            mean(&alive),
            alive.iter().copied().fold(f64::MAX, f64::min),
            alive.iter().copied().fold(0.0, f64::max),
            mean(&of(&|s| s.generation)),
            sum(&|s| s.lived) / dead,
            sum(&|s| s.gifts) / dead,
            sum(&|s| s.robberies) / dead,
            sum(&|s| s.killed) / dead,
            mean(&of(&|s| s.leading)),
            mean(&new),
            genes.join(","),
            spans.iter().map(|s| format!("{:.0}", s.alive)).collect::<Vec<_>>().join(",")
        );
        before = spans;
        if line % (lines / SAVES).max(1) == 0 {
            let all: Vec<Creature> = islands.iter().flat_map(Population::creatures).collect();
            let every = (all.len() / SAVED).max(1);
            let some: Vec<Creature> = all.into_iter().step_by(every).collect();
            stock::save(&out.join(format!("day{:04}.stock", line * days / lines)), &some)?;
        }
    }
    Ok(())
}
