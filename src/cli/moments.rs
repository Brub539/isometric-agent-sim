//! What people do in the same moment when one thing is changed, brain by brain.

use std::path::Path;

use isosim_engine::evolution::moments::{ask, Answers, MOMENTS};
use isosim_engine::evolution::stock;

use super::{error, mean, Done};

const ISLANDS: usize = 32;
const FRESH: u64 = 70_000;
/// Standard errors that make a difference clear.
const SURE: f64 = 3.0;

/// The first brain is the one that lives on the islands. The others are asked what they would do
/// there.
pub fn run(paths: &[String]) -> Done {
    let mut brains = vec![];
    for path in paths {
        brains.push(stock::load(Path::new(path))?[0].brain.clone());
    }
    let told: Vec<Vec<Answers>> = ask(&brains, ISLANDS, FRESH);
    println!(
        "odds in % before and after the change, those of drawing by lot, and what the change does"
    );
    println!("(standard error). LEARNED: clearly more after it, and clearly more than by lot");
    for (m, moment) in MOMENTS.iter().enumerate() {
        println!("{}: {}", moment.name, moment.does);
        for (path, answers) in paths.iter().zip(&told) {
            let of = |f: fn(&[f64; 3]) -> f64| -> Vec<f64> {
                answers[m].iter().map(|a| 100.0 * f(a)).collect()
            };
            let (gaps, over) = (of(|a| a[1] - a[0]), of(|a| a[1] - a[2]));
            let clear = |all: &[f64]| mean(all) > SURE * error(all);
            println!(
                "  {path:28} {:5.1} {:5.1} {:5.1}  {:+6.1} ({:4.1})  {} islands{}",
                mean(&of(|a| a[0])),
                mean(&of(|a| a[1])),
                mean(&of(|a| a[2])),
                mean(&gaps),
                error(&gaps),
                gaps.len(),
                if clear(&gaps) && clear(&over) { "  LEARNED" } else { "" }
            );
        }
    }
    Ok(())
}
