//! wild: islands without people: how many hunters and grazers live there year after year. N=8.
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
fn main() {
    let n = std::env::var("N").map_or(8u64, |v| v.parse().unwrap());
    let r: Vec<Vec<(usize, usize)>> = (0..n).into_par_iter().map(|seed| {
        let mut w = World::new(Settings { w: 64, h: 64, founders: 0, parts: (1u32 << PARTS.len()) - 1 }, seed);
        (0..=20).map(|_| {
            let c = |k: u8| (0..w.animals.len()).filter(|&b| w.animals.food[b] > 0.0 && w.animals.kind[b] == k).count();
            let r = (c(HUNTER), c(GRAZER));
            for _ in 0..YEAR / 2 { w.step(&[]); }
            r
        }).collect()
    }).collect();
    for r in &r { println!("{}", r.iter().map(|x| format!("{}/{}", x.0, x.1)).collect::<Vec<_>>().join(" ")); }
}
