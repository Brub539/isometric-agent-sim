//! exam ISLANDS DAYS SEED MIND STOCK...   how each stock fares on the same fresh islands
use std::path::Path;

use isosim_engine::brain::genome::Mutation;
use isosim_engine::evolution::{exam::*, population::Customs, stock};
use isosim_engine::settings::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (islands, days, seed) = (args[0].parse().unwrap(), args[1].parse::<usize>().unwrap(), args[2].parse().unwrap());
    let parts = ((1u32 << PARTS.len()) - 1) & !BIRTHS;
    let set = Settings { w: 32, h: 32, shape: 0, founders: 8, parts, lottery: true };
    let customs = Customs { mind: args[3].parse().unwrap(), mutation: Mutation { odds: 0.05, size: 0.5 }, frozen: true, least: 0, rivals: 1, pairs: 0.0, head_start: false };
    println!("{:32} life (error)  {}", "", SKILLS.map(|s| format!("{s:>8}")).join(" "));
    for path in &args[4..] {
        let brains = stock::load(Path::new(path)).unwrap();
        let all = exam(set, &brains, customs, islands, days * 400, seed);
        let lives: Vec<f64> = all.iter().map(Marks::life).collect();
        let mean = lives.iter().sum::<f64>() / islands as f64;
        let error = lives.iter().map(|l| (l - mean).powi(2)).sum::<f64>().sqrt() / islands as f64;
        let mut sum = Marks::default();
        all.iter().for_each(|m| sum.add(m));
        println!("{:32} {:4.0} ({error:3.0})  {}", path.rsplit('/').take(2).collect::<Vec<_>>().join(" "), sum.life(), (0..7).map(|k| format!("{:8.2}", sum.uses(k))).collect::<Vec<_>>().join(" "));
    }
}
