//! held: how much land families hold, day by day. STOCK [DAYS], N islands.
use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let all = stock::load(args[0].as_ref()).unwrap();
    let (days, n) = (args.get(1).map_or(8, |v| v.parse().unwrap()), std::env::var("N").map_or(8, |v| v.parse::<u64>().unwrap()));
    let runs: Vec<Vec<[f64; 8]>> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 100, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 71_000 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut was: Vec<i32> = vec![-1; p.world.holds.0.len()]; let mut out = vec![];
        for _ in 0..days { let mut turned = 0.0;
            for t in 0..DAY { p.tick(); if t % 20 == 0 { for (b, h) in p.world.holds.0.iter().enumerate() { let top = h.iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap(); let now = if top.how >= 0.3 { top.family } else { -1 }; if now != was[b] { if now >= 0 && was[b] >= 0 { turned += 1.0 } was[b] = now; } } } }
            let w = &p.world; let a = &w.agents; let alive = a.energy.iter().filter(|&&e| e > 0.0).count() as f64;
            let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT); let housed = grown.clone().filter(|&i| usize::try_from(a.home[i]).is_ok_and(|t| w.roof(t) >= HUT)).count() as f64 / grown.clone().count().max(1) as f64;
            let on_own = grown.clone().map(|i| { let f = w.household_of(i); w.holds_at(w.tile(i)).iter().filter(|h| h.family == f).map(|h| h.how as f64).sum::<f64>() }).sum::<f64>() / grown.count().max(1) as f64;
            let held = was.iter().filter(|&&f| f >= 0).count() as f64; let mean = w.holds.0.iter().map(|h| h.iter().map(|x| x.how).fold(0.0, f32::max) as f64).filter(|&v| v >= 0.3).sum::<f64>() / held.max(1.0);
            let huts = w.homes.strength.iter().filter(|&&s| s >= HUT).count() as f64; let families = was.iter().filter(|&&f| f >= 0).collect::<std::collections::HashSet<_>>().len() as f64;
            out.push([alive, huts, housed, held, mean, families, turned / held.max(1.0) * 100.0, on_own]); } out }).collect();
    println!("day  alive  huts  under roof  blocks held  how  families  turned/100/day  own hold underfoot");
    for d in 0..days as usize { let m: Vec<f64> = (0..8).map(|k| runs.iter().map(|r| r[d][k]).sum::<f64>() / n as f64).collect(); println!("{:3} {:6.0} {:5.0} {:10.2} {:12.1} {:5.2} {:8.1} {:14.1} {:10.2}", d + 1, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7]); }
}
