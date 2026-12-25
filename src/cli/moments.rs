//! What people do in the same moment when one thing is changed, brain by brain.

use std::path::Path;

use isosim_engine::evolution::moments::{ask, Answers, MOMENTS};
use isosim_engine::evolution::stock;

use super::{error, mean, Done};

const ISLANDS: usize = 32;
const FRESH: u64 = 70_000;

/// The first brain is the one that lives on the islands. The others are asked what they would do
/// there.
pub fn run(paths: &[String]) -> Done {
    let mut brains = vec![];
    for path in paths {
        brains.push(stock::load(Path::new(path))?[0].brain.clone());
    }
    let told: Vec<Vec<Answers>> = ask(&brains, ISLANDS, FRESH);
    println!("odds in % before and after the change, and by how much they differ (standard error)");
    for (m, moment) in MOMENTS.iter().enumerate() {
        println!("{}: {}", moment.name, moment.does);
        for (path, answers) in paths.iter().zip(&told) {
            let gaps: Vec<f64> = answers[m].iter().map(|a| 100.0 * (a[1] - a[0])).collect();
            let side =
                |k: usize| 100.0 * mean(&answers[m].iter().map(|a| a[k]).collect::<Vec<_>>());
            let (gap, sure, n) = (mean(&gaps), error(&gaps), gaps.len());
            println!(
                "  {path:28} {:5.1} {:5.1}  {gap:+6.1} ({sure:4.1})  {n} islands",
                side(0),
                side(1)
            );
        }
    }
    Ok(())
}
