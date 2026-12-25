//! How brains fare on fresh islands, whole or with a part of the mind or of the world taken away.

use std::path::Path;

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::exam::{exam, exam_of_rules, Marks, LONG, MEASURES};
use isosim_engine::evolution::population::Creature;
use isosim_engine::evolution::stock;
use isosim_engine::settings::PARTS;

use super::{all, error, mean, Done};

/// Islands, and the first of their seeds. Nothing was ever tuned or chosen on these.
const ISLANDS: u64 = 48;
const FRESH: u64 = 90_000;

/// Which islands, and for how many days. The environment may ask for others.
fn where_and_how_long() -> ((u64, u64), u64) {
    let given =
        |name: &str, usual| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let islands = (given("ISLANDS", ISLANDS), given("SEED", FRESH));
    (islands, given("DAYS", LONG))
}

fn sit(stock: &[Creature], mind: u32, parts: u32) -> Vec<Marks> {
    let (islands, days) = where_and_how_long();
    exam(stock, (mind, parts), islands, days)
}

pub fn run(paths: &[String]) -> Done {
    println!("{:28} {:>12} {:>12} {:>7}  {}", "", "life", "people", "lasting", MEASURES.join("  "));
    // Brains trained without a part of the mind are examined without it.
    let off = FACULTIES.iter().position(|part| *part == paths[0]);
    let mind = WHOLE & !off.map_or(0, |k| 1 << k);
    let world = PARTS.iter().position(|part| *part == paths[0]);
    let parts = all() & !world.map_or(0, |k| 1 << k);
    for path in &paths[(off.is_some() || world.is_some()) as usize..] {
        let all = if path == "rules" {
            let (islands, days) = where_and_how_long();
            exam_of_rules(parts, islands, days)
        } else {
            sit(&stock::load(Path::new(path))?, mind, parts)
        };
        let (lives, people) = columns(&all);
        let mut sum = Marks::default();
        all.iter().for_each(|m| sum.add(m));
        let lasting = all.iter().filter(|m| m.people > 1).count();
        let measures: Vec<String> = sum
            .measures()
            .iter()
            .zip(MEASURES)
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
            measures.join("  ")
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
    let whole = columns(&sit(&stock, WHOLE, all()));
    println!("{:14} {:>16} {:>16}   (standard error)", "worth, %", "life", "people");
    let minds = FACULTIES.iter().enumerate().map(|(k, name)| (*name, WHOLE & !(1 << k), all()));
    let worlds = PARTS.iter().enumerate().map(|(k, name)| (*name, WHOLE, all() & !(1 << k)));
    for (name, mind, parts) in minds.chain(worlds).filter(|part| asked(part.0)) {
        let less = columns(&sit(&stock, mind, parts));
        let worth = |a: &[f64], b: &[f64]| {
            let gaps: Vec<f64> = a.iter().zip(b).map(|(a, b)| a - b).collect();
            let base = mean(b).max(1e-9) / 100.0;
            format!("{:+7.0} ({:3.0})", mean(&gaps) / base, error(&gaps) / base)
        };
        println!("{name:14} {:>16} {:>16}", worth(&whole.0, &less.0), worth(&whole.1, &less.1));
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
