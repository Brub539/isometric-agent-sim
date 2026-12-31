//! herds: on how many islands without people hunters and grazers still live after some years. N islands, SIZE, YEARS.
use isosim_engine::constants::*;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

fn main() {
    let get = |name: &str, or: usize| std::env::var(name).map_or(or, |v| v.parse().unwrap());
    let (n, size, years) = (get("N", 40), get("SIZE", 64), get("YEARS", 6));
    let all: Vec<[usize; 2]> = (0..n as u64).into_par_iter().map(|seed| {
        let mut w = World::new(Settings { w: size, h: size, founders: 0, parts: EVERY_PART & !NATURE }, seed);
        for _ in 0..years * YEAR as usize { w.step(&[]); }
        [HUNTER, GRAZER].map(|k| (0..w.animals.len()).filter(|&b| w.animals.food[b] > 0.0 && w.animals.kind[b] == k).count())
    }).collect();
    let both = all.iter().filter(|a| a[0] > 0 && a[1] > 0).count();
    let sum = |k: usize| all.iter().map(|a| a[k]).sum::<usize>() as f64 / n as f64;
    println!("both on {both} of {n}, hunters gone {}, grazers gone {}; {:.1} hunters, {:.1} grazers", all.iter().filter(|a| a[0] == 0).count(), all.iter().filter(|a| a[1] == 0).count(), sum(0), sum(1));
}
