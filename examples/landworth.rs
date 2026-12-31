//! landworth: the same people without land that is worth anything (0), with it (1), and when somebody on the family's own land is told now and
//! then to mark it (2). STOCK DAYS, N islands, SEEDS from.
use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let all = stock::load(args[0].as_ref()).unwrap(); let days: i32 = args[1].parse().unwrap();
    let n = std::env::var("N").map_or(12, |v| v.parse::<u64>().unwrap());
    for how in 0..3 {
        let runs: Vec<Vec<[f64; 9]>> = (0..n).into_par_iter().map(|seed| {
            let whole = (1u32 << PARTS.len()) - 1; let set = Settings { w: 96, h: 96, founders: 100, parts: if how == 0 { whole & !LAND } else { whole } };
            let mut p = Population::new(set, 72_000 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
            let mut was: Vec<i32> = vec![-1; p.world.holds.0.len()]; let mut out = vec![]; let mut dice = isosim_engine::rng::Rng::from_seed(seed);
            for _ in 0..days { let (mut turned, mut own, mut samples, mut told) = (0.0, 0.0, 0.0, 0.0);
                for t in 0..DAY { p.tick();
                    if how == 2 && t % 40 == 0 { let w = &mut p.world; for i in 0..w.agents.len() { let here = w.tile(i); if w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT && w.agents.asleep[i] <= 0 && w.own_hold(i, here) > 0.2 && w.may_post(i, here) && w.map.wood[here] >= 0 && dice.unit() < 0.3 { w.order(i, MARK_LAND, here, None); told += 1.0; } } }
                    if t % 20 == 0 { let w = &p.world; for i in 0..w.agents.len() { if w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT { own += w.own_hold(i, w.tile(i)) as f64; samples += 1.0; } }
                        for (b, h) in w.holds.0.iter().enumerate() { let top = h.iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap(); let now = if top.how >= 0.3 { top.family } else { -1 }; if now != was[b] { if now >= 0 && was[b] >= 0 { turned += 1.0 } was[b] = now; } } } }
                let w = &p.world; let a = &w.agents; let alive = a.energy.iter().filter(|&&e| e > 0.0).count() as f64; let held = was.iter().filter(|&&f| f >= 0).count() as f64;
                let huts = w.homes.strength.iter().filter(|&&s| s >= HUT).count() as f64; let posts = w.posts.iter().filter(|p| p.family >= 0).count() as f64; let struck = w.agents.energy.len() as f64;
                out.push([alive, huts, held, posts, turned / held.max(1.0) * 100.0, own / f64::max(samples, 1.0), told, struck, alive * alive]); } out }).collect();
        println!("how {how}: day alive +- huts held posts turned/100/day own-hold told");
        for d in (0..days as usize).filter(|d| d % 2 == 1) { let m: Vec<f64> = (0..9).map(|k| runs.iter().map(|r| r[d][k]).sum::<f64>() / n as f64).collect(); println!("{:3} {:6.0} {:4.0} {:5.0} {:6.1} {:6.1} {:6.1} {:6.2} {:5.0}", d + 1, m[0], ((m[8] - m[0] * m[0]).max(0.0) / n as f64).sqrt(), m[1], m[2], m[3], m[4], m[5], m[6]); }
    }
}
