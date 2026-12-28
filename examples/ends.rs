//! ends STOCK...: what people die of, awake or asleep, under a roof or not. N islands, 3 years.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    let n = std::env::var("N").map_or(16, |v| v.parse().unwrap());
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<[f64; 40]> = (0..n as u64).into_par_iter().map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 517_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = [0.0; 40];
            let mut was: Vec<(bool, bool)> = vec![];
            for _ in 0..3 * YEAR {
                was.clear();
                for i in 0..p.world.agents.len() { was.push((p.world.agents.asleep[i] > 0, p.world.roof(p.world.tile(i)) >= HUT)); }
                p.tick(); let w = &p.world; let a = &w.agents;
                for i in 0..a.len() {
                    if a.died[i] != LIVING && i < was.len() { let q = (a.died[i] as usize - 1).min(8); s[q] += 1.0; if was[i].0 { s[10 + q] += 1.0; } if was[i].0 && was[i].1 { s[20 + q] += 1.0; } }
                    if a.energy[i] > 0.0 { s[30] += 1.0; if a.asleep[i] > 0 { s[31] += 1.0; if w.roof(w.tile(i)) >= HUT { s[32] += 1.0; } if w.light() < 0.5 { s[34] += 1.0; } } if w.light() < 0.5 { s[33] += 1.0; } }
                }
                s[35] += (0..w.animals.len()).filter(|&b| w.animals.kind[b] == HUNTER && w.animals.food[b] > 0.0).count() as f64;
                s[36] += (0..w.animals.len()).filter(|&b| w.animals.kind[b] == GRAZER && w.animals.food[b] > 0.0).count() as f64;
            }
            s }).collect();
        let s: Vec<f64> = (0..40).map(|k| all.iter().map(|a| a[k]).sum()).collect(); let y = s[30] / YEAR as f64;
        println!("{path}: person-years {y:.0} | deaths in 100 person-years, starved old thirst cold killed poison ill drowned other: {} | of them asleep: {} | asleep in a hut: {} | asleep {:.0}% of time, {:.0}% of the dark, in a hut {:.0}% of sleep | hunters {:.1} grazers {:.1} an island",
            (0..9).map(|q| format!("{:.1}", 100.0 * s[q] / y)).collect::<Vec<_>>().join(" "), (0..9).map(|q| format!("{:.1}", 100.0 * s[10 + q] / y)).collect::<Vec<_>>().join(" "), (0..9).map(|q| format!("{:.1}", 100.0 * s[20 + q] / y)).collect::<Vec<_>>().join(" "),
            100.0 * s[31] / s[30], 100.0 * s[34] / s[33], 100.0 * s[32] / s[31], s[35] / (n as f64 * 3.0 * YEAR as f64), s[36] / (n as f64 * 3.0 * YEAR as f64));
    }
}
