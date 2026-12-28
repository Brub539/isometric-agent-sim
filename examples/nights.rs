//! nights STOCK...: where grown-ups are in the dark and by day, and what they do there. 24 islands, 3 years.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    println!("of grown-ups, dark/day %: in the own home | under any hut | by a fire | asleep | walking or working outside without a fire, awake | cold half of the year, dark: own home, by a fire");
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<[f64; 20]> = (0..16u64).into_par_iter().map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 523_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = [0.0; 20];
            for _ in 0..2 * YEAR { p.tick(); let w = &p.world; if w.tick % 5 != 0 { continue; } let a = &w.agents; let l = w.light(); let d = if l < 0.05 { 0 } else if l > 0.4 { 1 } else { continue };
                for i in 0..a.len() { if a.energy[i] <= 0.0 || a.age[i] < ADULT { continue; } let t = w.tile(i); let q = 6 * d;
                    let own = a.home[i] == t as i32 && w.roof(t) >= HUT; let hut = w.roof(t) >= HUT; let fire = w.fire_near(a.x[i], a.y[i]); let z = a.asleep[i] > 0;
                    s[q] += 1.0; s[q + 1] += own as u8 as f64; s[q + 2] += hut as u8 as f64; s[q + 3] += fire as u8 as f64; s[q + 4] += z as u8 as f64; s[q + 5] += (!hut && !fire && !z) as u8 as f64;
                    if d == 0 && w.tick % YEAR > YEAR / 2 { s[12] += 1.0; s[13] += own as u8 as f64; s[14] += fire as u8 as f64; } } }
            s }).collect();
        let s: Vec<f64> = (0..20).map(|k| all.iter().map(|a| a[k]).sum()).collect(); let g = |k: usize| format!("{:.0}/{:.0}", 100.0 * s[k] / s[0], 100.0 * s[6 + k] / s[6]);
        println!("{} | {} | {} | {} | {} | {} | {:.0} {:.0}", path.rsplit('/').nth(1).unwrap(), g(1), g(2), g(3), g(4), g(5), 100.0 * s[13] / s[12], 100.0 * s[14] / s[12]);
    }
}
