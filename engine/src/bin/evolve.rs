//! evolve DAYS SEED RIVALS OUT [ISLANDS ODDS SIZE PAIRS MIND [START]]
//! From untrained brains, or those in START, for so many days. RIVALS 1 is a lottery. Saves stocks into OUT as it goes, and prints how the
//! living fare.
use std::path::Path;

use isosim_engine::brain::genome::Mutation;
use isosim_engine::evolution::{archipelago::*, population::Customs, stock};
use isosim_engine::settings::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |k: usize, d: f64| args.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (days, seed, rivals) = (num(0, 100.0) as usize, num(1, 1.0) as u64, num(2, 16.0) as usize);
    let out = Path::new(&args[3]);
    std::fs::create_dir_all(out).unwrap();
    let parts = ((1u32 << PARTS.len()) - 1) & !BIRTHS;
    let set = Settings { w: 32, h: 32, shape: 0, founders: 8, parts, lottery: true };
    let mutation = Mutation { odds: num(5, 0.05), size: num(6, 0.5) };
    let customs = Customs { mind: num(8, 29.0) as u32, mutation, frozen: false, least: 0, rivals, pairs: num(7, 1.0), head_start: false };
    let start = args.get(9).map_or(vec![], |p| stock::load(Path::new(p)).unwrap());
    let mut isles = Archipelago::new(set, seed, num(4, 128.0) as usize, &start, customs);
    let save = |isles: &Archipelago, day: usize| {
        let all = isles.creatures();
        let some: Vec<_> = all.into_iter().step_by(isles.islands.len() * set.founders / 64).collect();
        stock::save(&out.join(format!("day{day:05}.stock")), &some).unwrap();
    };
    save(&isles, 0);
    let (clock, mut steps, mut next) = (std::time::Instant::now(), 0, 3);
    // One year at a time, so that every line has seen all seasons.
    for day in (3..=days).step_by(3) {
        let r = isles.evolve(YEAR as usize);
        steps += r.lived;
        println!(
            "day {day:5} life {:5.0} gen {:6.1} deaths {:?} acts {:?} {:.0}M steps {:.0}s",
            r.life(), r.generation, &r.deaths[1..], &r.acts[9..], steps as f64 / 1e6, clock.elapsed().as_secs_f64()
        );
        if day >= next || day + 3 > days {
            save(&isles, day);
            next = (day * 4 / 3).max(day + 3);
        }
    }
}
