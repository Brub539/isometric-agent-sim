//! How brains fare on fresh islands, whole or with a part of the mind or of the world taken away.

use std::path::Path;

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::exam::{exam, Marks, LONG, SKILLS};
use isosim_engine::evolution::population::Creature;
use isosim_engine::evolution::stock;
use isosim_engine::settings::PARTS;

use super::{error, mean, Done, ALL};

/// Islands, and the first of their seeds. Nothing was ever tuned or chosen on these.
const ISLANDS: u64 = 48;
const FRESH: u64 = 90_000;

fn sit(stock: &[Creature], mind: u32, parts: u32) -> Vec<Marks> {
    let given =
        |name: &str, usual| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let islands = (given("ISLANDS", ISLANDS), given("SEED", FRESH));
    exam(stock, (mind, parts), islands, given("DAYS", LONG))
}

pub fn run(paths: &[String]) -> Done {
    println!("{:28} {:>12} {:>12} {:>7}  {}", "", "life", "people", "lasting", SKILLS.join("  "));
    // Brains trained with a part of the mind turned over are examined that way.
    let turned = FACULTIES.iter().position(|part| *part == paths[0]);
    let mind = WHOLE ^ turned.map_or(0, |k| 1 << k);
    for path in &paths[turned.is_some() as usize..] {
        let all = sit(&stock::load(Path::new(path))?, mind, ALL);
        let (lives, people) = columns(&all);
        let mut sum = Marks::default();
        all.iter().for_each(|m| sum.add(m));
        let lasting = all.iter().filter(|m| m.people > 1).count();
        let skills: Vec<String> = sum
            .skills()
            .iter()
            .zip(SKILLS)
            .map(|(v, name)| format!("{v:>w$.2}", w = name.len()))
            .collect();
        println!(
            "{:28} {:5.0} ({:4.0}) {:5.1} ({:4.1}) {lasting:3}/{}  {}",
            tail(path),
            mean(&lives),
            error(&lives),
            mean(&people),
            error(&people),
            all.len(),
            skills.join("  ")
        );
    }
    Ok(())
}

/// What is lost without each part, or without those named, on the same islands, in percent of what is
/// there without it.
pub fn parts(args: &[String]) -> Done {
    let [path, named @ ..] = args else { return Err("which brain?".into()) };
    let asked = |name: &str| named.is_empty() || named.iter().any(|n| n == name);
    let stock = stock::load(Path::new(path))?;
    let whole = columns(&sit(&stock, WHOLE, ALL));
    println!("{:14} {:>16} {:>16}   (standard error)", "worth, %", "life", "people");
    let minds = FACULTIES
        .iter()
        .enumerate()
        .map(|(k, name)| (*name, WHOLE | 1 << k, WHOLE & !(1 << k), ALL));
    let worlds = PARTS.iter().enumerate().map(|(k, name)| (*name, WHOLE, WHOLE, ALL & !(1 << k)));
    for (name, with, mind, parts) in minds.chain(worlds).filter(|part| asked(part.0)) {
        let less = columns(&sit(&stock, mind, parts));
        let more = if with == WHOLE { &whole } else { &columns(&sit(&stock, with, ALL)) };
        let worth = |a: &[f64], b: &[f64]| {
            let gaps: Vec<f64> = a.iter().zip(b).map(|(a, b)| a - b).collect();
            let base = mean(b).max(1e-9) / 100.0;
            format!("{:+7.0} ({:3.0})", mean(&gaps) / base, error(&gaps) / base)
        };
        println!("{name:14} {:>16} {:>16}", worth(&more.0, &less.0), worth(&more.1, &less.1));
    }
    Ok(())
}

fn columns(all: &[Marks]) -> (Vec<f64>, Vec<f64>) {
    (all.iter().map(Marks::life).collect(), all.iter().map(|m| m.crowd()).collect())
}

/// The last two parts of a path.
fn tail(path: &str) -> String {
    let parts: Vec<&str> = path.rsplitn(3, '/').take(2).collect();
    parts.into_iter().rev().collect::<Vec<_>>().join("/")
}
