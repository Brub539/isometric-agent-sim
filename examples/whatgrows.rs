//! whatgrows: STOCK, how much of what can be eaten and cut grows on land that is plainly somebody's, and who eats where. N islands, DAYS.
use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
fn main() {
    let all = stock::load(std::env::args().nth(1).unwrap().as_ref()).unwrap(); let get = |k: &str, or: i32| std::env::var(k).map_or(or, |v| v.parse().unwrap()); let (n, days) = (get("N", 8), get("DAYS", 10));
    let runs: Vec<Vec<[f64; 9]>> = (0..n as u64).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 100, parts: EVERY_PART }; let mut p = Population::new(set, 73_000 + seed, all.clone(), Customs { frozen: true, mind: isosim_engine::brain::WHOLE, ..Customs::default() });
        let mut out = vec![]; let mut ate: std::collections::HashMap<i32, f64> = Default::default(); let mut eaten = [0.0; 4];
        for t in 1..=days * DAY { p.tick(); let w = &p.world; let a = &w.agents;
            for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) { let was = ate.insert(a.uid[i], a.picked[i]).unwrap_or(a.picked[i]); let more = (a.picked[i] - was).max(0.0); let g = w.ground(i); let own = w.own_hold(i, g); let all: f32 = w.holds_at(g).iter().filter(|h| h.family >= 0).map(|h| h.how).sum();
                eaten[if own >= 0.4 { 0 } else if all - 2.0 * own > 0.4 { 1 } else if all >= 0.4 { 2 } else { 3 }] += more; }
            if t % (2 * DAY) == 0 { let held = |t: usize| w.holds_at(t).iter().filter(|h| h.family >= 0).map(|h| h.how).sum::<f32>() >= 0.4; let (mut on, mut food, mut tr, mut trees, mut land, mut has) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                for f in 0..w.plants.len() { if w.plants.biomass[f] > 0.0 { let t = w.plants.tile[f] as usize; food += w.plants.biomass[f]; if held(t) { on += w.plants.biomass[f]; } } }
                for t in 0..w.map.kind.len() { if w.map.kind[t] > FRESH { land += 1.0; has += held(t) as u8 as f64; } trees += w.tiles.trees[t]; if held(t) { tr += w.tiles.trees[t]; } }
                let e: f64 = eaten.iter().sum(); out.push([p.world.alive() as f64, 100.0 * has / land, 100.0 * on / food.max(1e-9), food, 100.0 * tr / f64::max(trees, 1e-9), 100.0 * eaten[0] / e, 100.0 * eaten[1] / e, 100.0 * eaten[2] / e, 100.0 * eaten[3] / e]); eaten = [0.0; 4]; } }
        out }).collect();
    println!("day | alive | land held % | food on held land % | food | trees on held land % | eaten: own land, others', shared, nobody's");
    for d in 0..runs[0].len() { print!("{}", 2 * d + 2); for k in 0..9 { print!(" | {:.1}", runs.iter().map(|r| r[d][k]).sum::<f64>() / n as f64); } println!(); }
}
