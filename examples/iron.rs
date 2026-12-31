//! iron: what becomes of those who are given an iron tool, next to the same people without. STOCK, N=64.
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::island::Stage;
use rayon::prelude::*;
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let all = stock::load(path.as_ref()).unwrap();
    let n = std::env::var("N").map_or(64u64, |v| v.parse().unwrap());
    const K: usize = 21;
    let runs: Vec<Vec<[f64; K]>> = (0..n).into_par_iter().map(|seed| (0..2).map(|how| {
        let set = Settings { w: 64, h: 64, founders: 80, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 700 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        Stage::Midst.set(&mut p.world);
        let who: Vec<(usize, i32)> = { let a = &p.world.agents; (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.ore[i] && a.load[i] >= 1.0).map(|i| (i, a.uid[i])).collect() };
        for &(i, _) in &who {
            let a = &mut p.world.agents;
            (a.load[i], a.ore[i], a.rock[i], a.cut[i]) = (0.0, false, false, 0.0);
            if how == 1 { (a.tool[i], a.iron[i]) = (1.0, 1.0); }
        }
        let mut s = [0.0; K];
        for _ in 0..2 * DAY {
            p.tick();
            let a = &p.world.agents;
            for &(i, uid) in &who {
                if a.uid[i] != uid { continue }
                if a.died[i] != LIVING && a.energy[i] <= 0.0 && s[20] >= 0.0 && p.rewards[i] != 0.0 { s[a.died[i] as usize] += 1.0; continue }
                if a.energy[i] <= 0.0 { continue }
                s[11] += (a.energy[i] / a.cap[i]).min(2.0); s[12] += a.hurt[i]; s[13] += a.water[i] / WATER_FULL; s[14] += a.tired[i]; s[15] += a.poison[i].min(1.0);
                s[16] += p.world.comfort(i); s[17] += 1.0; s[18] += (p.actions[i] == HIT) as u8 as f64; s[19] += (a.asleep[i] > 0) as u8 as f64;
            }
        }
        s.map(|v| v / who.len().max(1) as f64)
    }).collect()).collect();
    let names = ["-", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire", "-", "energy", "hurt", "water", "tired", "poisoned", "comfort", "ticks alive", "blows", "asleep"];
    for (k, name) in names.iter().enumerate().filter(|(_, n)| **n != "-") {
        let m = |h: usize| runs.iter().map(|r| r[h][k]).sum::<f64>() / n as f64;
        let d: Vec<f64> = runs.iter().map(|r| r[1][k] - r[0][k]).collect();
        let e = (d.iter().map(|x| (x - m(1) + m(0)).powi(2)).sum::<f64>() / (n * (n - 1)) as f64).sqrt();
        println!("{name:12} {:9.3}  with iron {:9.3}   {:+.3} ({e:.3})", m(0), m(1), m(1) - m(0));
    }
}
