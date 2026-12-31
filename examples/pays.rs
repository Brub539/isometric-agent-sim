//! pays: does a step pay in the coin that training counts in? Some of those who begin with ore beside a fire
//! get what comes of it for nothing, and we add up what they get from then on, each tick later worth 0.998. STOCK, N=48.
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::island::Stage;
use rayon::prelude::*;

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let all = stock::load(path.as_ref()).unwrap();
    let n = std::env::var("N").map_or(48u64, |v| v.parse().unwrap());
    let runs: Vec<Vec<[f64; 3]>> = (0..n).into_par_iter().map(|seed| (0..4).map(|how| {
        let set = Settings { w: 64, h: 64, founders: 80, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 700 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        Stage::Midst.set(&mut p.world);
        let who: Vec<(usize, i32)> = { let a = &p.world.agents; (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.ore[i] && a.load[i] >= 1.0).map(|i| (i, a.uid[i])).collect() };
        for &(i, _) in &who {
            let a = &mut p.world.agents;
            if how >= 1 { (a.load[i], a.ore[i], a.rock[i], a.cut[i]) = (0.0, false, false, 0.0); }
            if how == 2 { (a.tool[i], a.iron[i]) = (1.0, 1.0); }
            if how == 3 { (a.tool[i], a.iron[i]) = (1.0, 0.0); }
        }
        let (mut sums, mut g) = ([0.0; 3], 1.0);
        for t in 0..2 * DAY {
            p.tick();
            for &(i, uid) in &who {
                if p.world.agents.uid[i] != uid { continue }
                let r = p.rewards[i] as f64;
                if p.world.agents.energy[i] > 0.0 || p.world.agents.died[i] != LIVING {
                    sums[0] += g * r; if t < DAY / 2 { sums[1] += r; } sums[2] += r;
                }
            }
            g *= 0.998;
        }
        sums.map(|s| s / who.len().max(1) as f64)
    }).collect()).collect();
    for (how, name) in ["keeps the ore", "ore gone, nothing else", "iron tool for it", "sharp stone tool for it"].iter().enumerate() {
        let show = |k: usize| {
            let d: Vec<f64> = runs.iter().map(|r| r[how][k] - r[1][k]).collect();
            let m = d.iter().sum::<f64>() / n as f64;
            format!("{m:+7.2} ({:.2})", (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n * (n - 1)) as f64).sqrt())
        };
        let mean = runs.iter().map(|r| r[how][0]).sum::<f64>() / n as f64;
        println!("{name:26} discounted {mean:7.2}: {}   half a day {}   two days {}", show(0), show(1), show(2));
    }
}
