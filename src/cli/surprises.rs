//! What people do in some circumstances and not in others, found without being asked for.

use std::path::Path;

use isosim_engine::evolution::stock;
use isosim_engine::evolution::surprises::{search, CIRCUMSTANCES};
use isosim_engine::settings::GOAL_KINDS;

use super::Done;

const ISLANDS: usize = 32;
const FRESH: u64 = 60_000;

pub fn run(path: &str) -> Done {
    let (proved, lost) = search(&stock::load(Path::new(path))?, ISLANDS, FRESH);
    println!(
        "odds in %, with and without, on {} islands that had no part in the search",
        ISLANDS / 2
    );
    for s in &proved {
        let (what, when) = (GOAL_KINDS[s.choice].0, CIRCUMSTANCES[s.when].0);
        let (with, without) = (100.0 * s.with, 100.0 * s.without);
        println!("{what:22} {when:24} {with:5.1} {without:5.1}   {:+5.1} standard errors", s.sure);
    }
    println!("{} held, {lost} did not", proved.len());
    Ok(())
}
