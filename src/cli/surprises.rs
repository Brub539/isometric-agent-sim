//! What people do in some circumstances and not in others, found without being asked for.

use std::path::Path;

use isosim_engine::evolution::stock;
use isosim_engine::evolution::surprises::{search, CIRCUMSTANCES};
use isosim_engine::settings::{N_ACTIONS, WAYS};

use super::Done;

const ISLANDS: usize = 32;
const FRESH: u64 = 60_000;

/// The choices in their order: to rest, to go to a place, or an act.
const CHOICES: [&str; N_ACTIONS - 8 + WAYS] = [
    "rests",
    "goes to water",
    "goes to food",
    "goes to other food",
    "goes to a third food",
    "goes home",
    "goes to its family",
    "goes to somebody",
    "goes after an animal",
    "goes to a fire",
    "goes to wood",
    "goes on, or away",
    "goes to stones",
    "goes to its child",
    "goes to iron",
    "eats what is here",
    "drinks",
    "takes",
    "gives",
    "strikes",
    "makes things",
    "feeds a fire",
    "farms",
    "builds",
    "courts",
    "puts by",
    "hunts",
    "breaks in",
    "sleeps",
    "cuts wood",
    "pours",
    "eats out of its hand",
    "digs",
];

pub fn run(path: &str) -> Done {
    let (proved, lost) = search(&stock::load(Path::new(path))?, ISLANDS, FRESH);
    println!(
        "odds in %, with and without, on {} islands that had no part in the search",
        ISLANDS / 2
    );
    for s in &proved {
        let (what, when) = (CHOICES[s.choice], CIRCUMSTANCES[s.when].0);
        let (with, without) = (100.0 * s.with, 100.0 * s.without);
        println!("{what:22} {when:24} {with:5.1} {without:5.1}   {:+5.1} standard errors", s.sure);
    }
    println!("{} held, {lost} did not", proved.len());
    Ok(())
}
