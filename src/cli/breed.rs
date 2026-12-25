//! Peoples live, breed and die on their own, without newcomers and without any cap. Prints how they
//! fare as time goes on, and saves some of them on the way. lottery: whose genes are passed on is chance.

use std::collections::BTreeMap;
use std::path::Path;

use isosim_engine::brain::genome::Mutation;
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use rayon::prelude::*;

use super::{mean, Done, ALL};

const ISLANDS: usize = 20;
const SIZE: usize = 96;
/// How brains change from parent to child.
const MUTATION: Mutation = Mutation { odds: 0.02, size: 0.3 };
/// Lines printed over the whole time, how many of them come with a save, and creatures in each.
const LINES: usize = 50;
const SAVES: usize = 10;
const SAVED: usize = 64;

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
}

fn live(p: &mut Population, ticks: usize) -> Span {
    let mut s = Span::default();
    for _ in 0..ticks {
        p.tick();
        s.lived += p.world.alive() as f64;
        s.dead += p.world.agents.died.iter().filter(|&&why| why != LIVING).count() as f64;
    }
    let a = &p.world.agents;
    let mut families = BTreeMap::new();
    for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
        s.alive += 1.0;
        s.generation += a.generation[i] as f64;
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
    let set = Settings { w: SIZE, h: SIZE, founders: SIZE * SIZE / 90, parts: ALL };
    let customs = Customs { mind: WHOLE, mutation: MUTATION, lottery, ..Customs::default() };
    let begin = |k: usize| Population::new(set, seed + k as u64, founders.clone(), customs);
    let mut islands: Vec<Population> = (0..ISLANDS).into_par_iter().map(begin).collect();

    println!("day lasting alive least most generation life leading new_leaders genes");
    let mut leaders = vec![-1; ISLANDS];
    let lines = LINES.min(days);
    for line in 1..=lines {
        let ticks = days * DAY as usize / lines;
        let spans: Vec<Span> =
            islands.par_iter_mut().with_max_len(1).map(|p| live(p, ticks)).collect();
        let there: Vec<&Span> = spans.iter().filter(|s| s.alive > 1.0).collect();
        let of = |f: &dyn Fn(&Span) -> f64| there.iter().map(|s| f(s)).collect::<Vec<f64>>();
        let alive = of(&|s| s.alive);
        let life =
            of(&|s| s.lived).iter().sum::<f64>() / of(&|s| s.dead).iter().sum::<f64>().max(1.0);
        let changed =
            spans.iter().zip(&leaders).filter(|(s, l)| s.alive > 1.0 && s.leader != **l).count();
        leaders = spans.iter().map(|s| s.leader).collect();
        let genes: Vec<String> =
            (0..BODY_GENES).map(|g| format!("{:.2}", mean(&of(&|s| s.genes[g])))).collect();
        println!(
            "{} {} {:.0} {:.0} {:.0} {:.1} {life:.0} {:.2} {changed} {}",
            line * days / lines,
            there.len(),
            mean(&alive),
            alive.iter().copied().fold(f64::MAX, f64::min),
            alive.iter().copied().fold(0.0, f64::max),
            mean(&of(&|s| s.generation)),
            mean(&of(&|s| s.leading)),
            genes.join(" ")
        );
        if line % (lines / SAVES).max(1) == 0 {
            let all: Vec<Creature> = islands.iter().flat_map(Population::creatures).collect();
            let every = (all.len() / SAVED).max(1);
            let some: Vec<Creature> = all.into_iter().step_by(every).collect();
            stock::save(&out.join(format!("day{:04}.stock", line * days / lines)), &some)?;
        }
    }
    Ok(())
}
