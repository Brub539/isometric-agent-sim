//! peoples ISLANDS DAYS SIZE STOCK...   how peoples with these brains fare on their own: births, no newcomers
use std::path::Path;
use isosim_engine::brain::genome::Mutation;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (islands, days, size): (u64, usize, usize) = (args[0].parse().unwrap(), args[1].parse().unwrap(), args[2].parse().unwrap());
    let set = Settings { w: size, h: size, shape: 0, founders: size * size / 40, parts: (1u32 << PARTS.len()) - 1, lottery: true };
    let customs = Customs { mind: 29, mutation: Mutation { odds: 0.0, size: 0.0 }, frozen: true, least: 0, rivals: 1, pairs: 0.0, head_start: false };
    for path in &args[3..] {
        let brains = stock::load(Path::new(path)).unwrap();
        let rows: Vec<(Vec<usize>, [f64; 5])> = (0..islands).into_par_iter().map(|k| {
            let mut p = Population::new(set, 6000 + k, brains.clone(), customs);
            let (mut alive, mut n) = (vec![p.world.alive()], [0.0; 5]);
            for t in 0..days * 400 {
                p.tick();
                let a = &p.world.agents;
                for i in 0..a.len() {
                    n[0] += (a.died[i] != LIVING && a.age[i] < ADULT) as u8 as f64;
                    n[1] += (a.died[i] != LIVING && a.age[i] >= ADULT) as u8 as f64;
                    n[2] += (a.born[i] > 0) as u8 as f64;
                    n[3] += (a.energy[i] > 0.0 && p.world.roof(p.world.tile(i)) > 0.0) as u8 as f64;
                    n[4] += (a.energy[i] > 0.0) as u8 as f64;
                }
                if t % 1200 == 1199 { alive.push(p.world.alive()); }
            }
            (alive, n)
        }).collect();
        let years = rows[0].0.len();
        let mean: Vec<String> = (0..years).map(|y| format!("{:.0}", rows.iter().map(|r| r.0[y]).sum::<usize>() as f64 / islands as f64)).collect();
        let n: Vec<f64> = (0..5).map(|k| rows.iter().map(|r| r.1[k]).sum()).collect();
        println!("{:34} alive each spring {}; lasting {} of {islands}; born {:.0}, died young {:.0}%, under a roof {:.0}%", path.rsplit('/').take(2).collect::<Vec<_>>().join(" "), mean.join(" "), rows.iter().filter(|r| r.0[years - 1] > 1).count(), n[2] / islands as f64, 100.0 * n[0] / n[2].max(1.0), 100.0 * n[3] / n[4]);
    }
}
