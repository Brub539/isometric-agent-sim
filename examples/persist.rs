//! persist STOCK...: do people last? N islands of SIZE tiles for YEARS years without newcomers: how many are still lived on, and people for each who landed, year by year.
use isosim_engine::brain::WHOLE; use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
fn main() {
    let get = |n: &str, d: f64| std::env::var(n).map_or(d, |v| v.parse().unwrap()); let (n, from, years, size) = (get("N", 16.0) as u64, get("FROM", 950_000.0) as u64, get("YEARS", 12.0) as usize, get("SIZE", 64.0) as usize);
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap(); let founders = size * size / 90;
        let r: Vec<Vec<f64>> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, from + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            (0..years).map(|_| { let mut s = 0.0; for _ in 0..YEAR { p.tick(); s += p.world.alive() as f64; } s / YEAR as f64 / founders as f64 }).collect() }).collect();
        println!("{path}: lived on after {years} years {:.0}% by year {} | people for each who landed by year {}", 100.0 * r.iter().filter(|v| v[years - 1] > 0.02).count() as f64 / n as f64, (0..years).map(|y| format!("{:.0}", 100.0 * r.iter().filter(|v| v[y] > 0.02).count() as f64 / n as f64)).collect::<Vec<_>>().join(" "), (0..years).map(|y| format!("{:.2}", r.iter().map(|v| v[y]).sum::<f64>() / n as f64)).collect::<Vec<_>>().join(" "));
    }
}
