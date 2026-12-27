//! kids STOCK...: how hungry children are, who is near them then, and what they die of. 16 islands, 3 years.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<[f64; 24]> = (0..16u64).into_par_iter().map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 515_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = [0.0; 24];
            for _ in 0..3 * YEAR { p.tick(); let w = &p.world; let a = &w.agents;
                for i in 0..a.len() {
                    if a.died[i] != LIVING && a.age[i] < ADULT { s[0] += 1.0; if a.died[i] == STARVED { s[1] += 1.0; if a.age[i] < NURSING { s[2] += 1.0 } else if a.age[i] < 7 * LIFE_YEAR { s[3] += 1.0 } }
                        let any = [(a.mother_row[i], a.mother[i]), (a.father_row[i], a.father[i])].iter().any(|&(r, u)| r >= 0 && a.uid[r as usize] == u && a.energy[r as usize] > 0.0); if a.died[i] == STARVED && any { s[4] += 1.0; } }
                    if a.energy[i] <= 0.0 { continue; }
                    if a.age[i] >= ADULT { s[20] += 1.0; continue; }
                    s[5] += 1.0; let full = (a.energy[i] + a.broth[i]) / a.cap[i]; if full >= 0.5 { continue; } s[6] += 1.0; if full < 0.25 { s[7] += 1.0; }
                    let ps: Vec<usize> = [(a.mother_row[i], a.mother[i]), (a.father_row[i], a.father[i])].iter().filter(|&&(r, u)| r >= 0 && a.uid[r as usize] == u && a.energy[r as usize] > 0.0).map(|x| x.0 as usize).collect();
                    if ps.is_empty() { continue; } s[8] += 1.0;
                    let far = |j: usize| (a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]);
                    if ps.iter().any(|&j| far(j) < 8.0) { s[9] += 1.0; } if ps.iter().any(|&j| far(j) < 1.5) { s[10] += 1.0; }
                    if ps.iter().any(|&j| far(j) < 8.0 && a.held[j] > 0.0) { s[11] += 1.0; }
                    if ps.iter().any(|&j| far(j) < 1.5 && a.held[j] > 0.0) { s[12] += 1.0; }
                    if ps.iter().any(|&j| (a.energy[j] + a.broth[j]) / a.cap[j] > 0.7) { s[13] += 1.0; }
                }
            }
            s }).collect();
        let s: Vec<f64> = (0..24).map(|k| all.iter().map(|a| a[k]).sum()).collect(); let p = |a: usize, b: usize| 100.0 * s[a] / s[b].max(1.0);
        println!("{path}: children are {:.0}% of all; die {:.0} (starved {:.0}%, of those as nurslings {:.0}%, 3 to 7 years {:.0}%, with a living parent {:.0}%)", 100.0 * s[5] / (s[5] + s[20]), s[0], p(1, 0), p(2, 1), p(3, 1), p(4, 1));
        println!("   under half fed {:.1}% of a childhood, under a quarter {:.1}%. Of the time under half fed: a parent lives {:.0}%, within sight {:.0}%, beside it {:.0}%, in sight with food in hand {:.1}%, beside with food {:.1}%, a parent anywhere over .7 fed {:.0}%", p(6, 5), p(7, 5), p(8, 6), p(9, 6), p(10, 6), p(11, 6), p(12, 6), p(13, 6));
    }
}
