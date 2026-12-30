//! Judges trainings on islands that nobody trained on, and writes what web/results.py makes the
//! charts of the page from: isosim judge OUT TRAINING...
//!
//! A training is a folder with the brains that were saved on the way (m*.stock) and with
//! training.txt, which says how it went (see train.rs). Brains trained without a part of the mind are judged
//! without it. OUT is a folder too: islands.tsv in it gets a line for each island, as soon as it is
//! known, and trainings.json what each training told and which rules of the world it was judged by.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use isosim_engine::brain::{FACULTIES, WHOLE};
use isosim_engine::evolution::judge::*;
use isosim_engine::evolution::stock;

use super::{all, Done};

/// Tiles across the islands on which finished brains are judged, and on which those on the way are.
const SIZES: [usize; 4] = [64, 96, 128, 160];
const ON_THE_WAY: usize = 96;
/// Islands of each size, and the first of their seeds. Nothing is chosen or tuned on these.
const ISLANDS: u64 = 12;
const FIRST: u64 = 600_000;

pub fn run(args: &[String]) -> Done {
    let [out, trainings @ ..] = args else { return Err("where to, and which trainings?".into()) };
    let given = |name: &str, usual: u64| {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual)
    };
    let (first, n) = (given("SEED", FIRST), given("ISLANDS", ISLANDS));
    let out = Path::new(out);
    fs::create_dir_all(out)?;
    let mut told = vec![format!("\"world\": \"{}\"", world())];
    for path in trainings.iter().map(Path::new) {
        told.push(format!("\"{}\": {}", name(path), story(path)));
    }
    fs::write(out.join("trainings.json"), format!("{{{}}}\n", told.join(",\n")))?;
    let mut file = fs::File::create(out.join("islands.tsv"))?;
    let columns = DEEDS.iter().flat_map(|d| {
        ["helps", "else"]
            .map(|when| ["n", "odds", "lot"].map(|what| format!("{} {when} {what}", d.name)))
    });
    let columns: Vec<String> = columns.flatten().collect();
    writeln!(file, "who\tbrain\tmillions\tsize\tseed\tlanded\tpeople\t{}", columns.join("\t"))?;
    let mut sit = |who: &str, brain: &str, at: f64, people: &People, size: usize| -> Done {
        let islands = judge(people, size, first..first + n, all());
        for i in &islands {
            let told = i.chosen.iter().flatten().flatten().map(|v| format!("{v:.3}"));
            let told = told.collect::<Vec<_>>().join("\t");
            let (size, seed, landed) = (i.size, i.seed, i.landed);
            writeln!(
                file,
                "{who}\t{brain}\t{at}\t{size}\t{seed}\t{landed}\t{:.3}\t{told}",
                i.people
            )?;
        }
        file.flush()?;
        let share = islands.iter().map(|i| i.people / i.landed as f64).sum::<f64>() / n as f64;
        println!("{who:16} {at:5.1}M  {size:3} tiles  {:4.0} for 100 who landed", 100.0 * share);
        Ok(())
    };
    for size in SIZES {
        sit("lot", "-", 0.0, &People::Lot, size)?;
        sit("rules", "-", 0.0, &People::Rules, size)?;
    }
    for path in trainings.iter().map(Path::new) {
        let name = name(path);
        let without = told_of(path, "without");
        let off = |k: &usize| without.iter().any(|part| part == FACULTIES[*k]);
        let mind = WHOLE & !(0..FACULTIES.len()).filter(off).map(|k| 1 << k).sum::<u32>();
        let brains = saved(path)?;
        let Some(((end, last), before)) = brains.split_last() else { continue };
        let person = |file: &PathBuf| -> Result<(String, People), Box<dyn std::error::Error>> {
            let all = stock::load(file)?;
            let one = all
                .first()
                .cloned()
                .ok_or(format!("{}: a brain of another size", file.display()))?;
            Ok((name_of(&one.brain[..]), People::Brain(one, mind)))
        };
        let (hash, people) = person(last)?;
        for size in SIZES {
            sit(name, &hash, *end, &people, size)?;
        }
        if mind == WHOLE {
            for (at, file) in before {
                let (hash, people) = person(file)?;
                sit(name, &hash, *at, &people, ON_THE_WAY)?;
            }
        }
    }
    Ok(())
}

fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("?")
}

/// What stands in training.txt behind a word, or nothing if nobody wrote it down.
fn told_of(path: &Path, word: &str) -> Vec<String> {
    let text = fs::read_to_string(path.join("training.txt")).unwrap_or_default();
    let line = text.lines().find_map(|l| l.strip_prefix(word)).unwrap_or("");
    line.split_whitespace().map(str::to_string).collect()
}

/// training.txt in the form that the page's tools read.
fn story(path: &Path) -> String {
    let text = fs::read_to_string(path.join("training.txt")).unwrap_or_default();
    let without: Vec<String> =
        told_of(path, "without").iter().map(|w| format!("\"{w}\"")).collect();
    let saves = text.lines().filter_map(|l| l.strip_prefix("save "));
    let saves: Vec<String> = saves.map(|l| format!("[{}]", l.replace(' ', ", "))).collect();
    let began = told_of(path, "began").first().map_or("0".into(), String::clone);
    let cores = told_of(path, "cores").first().map_or("0".into(), String::clone);
    format!(
        "{{\"began\": {began}, \"without\": [{}], \"cores\": {cores}, \"sizes\": [{}], \"saves\": [{}]}}",
        without.join(", "),
        told_of(path, "sizes").join(", "),
        saves.join(", ")
    )
}

/// The number that git has for the rules of the world, or nothing where there is no git.
fn world() -> String {
    let told = Command::new("git").args(["rev-parse", "--short", "HEAD:src/world"]).output();
    told.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// The brains of a training, each with the millions of steps after which it was saved.
fn saved(path: &Path) -> std::io::Result<Vec<(f64, PathBuf)>> {
    let mut found: Vec<(f64, PathBuf)> = vec![];
    for entry in fs::read_dir(path)? {
        let file = entry?.path();
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let steps = name.strip_prefix('m').and_then(|n| n.strip_suffix(".stock"));
        if let Some(steps) = steps.and_then(|n| n.parse().ok()) {
            found.push((steps, file));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(found)
}
