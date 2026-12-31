//! wildlife: without people, on how many of 24 islands hunters and grazers still live after 4 and 10 years, and how many.
use isosim_engine::settings::*; use isosim_engine::simulation::World; use rayon::prelude::*;
fn main() {
    let r: Vec<Vec<[usize; 2]>> = (0..24u64).into_par_iter().map(|seed| {
        let mut w = World::new(Settings { w: 64, h: 64, founders: 0, parts: (1u32 << PARTS.len()) - 1 }, seed);
        (0..5).map(|_| { for _ in 0..2 * YEAR { w.step(&[]); }
            let n = |k: u8| (0..w.animals.len()).filter(|&b| w.animals.food[b] > 0.0 && w.animals.kind[b] == k).count(); [n(HUNTER), n(GRAZER)] }).collect() }).collect();
    for y in 0..5 { println!("after {} years: hunters on {}, grazers on {}, both on {} of 24; mean hunters {:.1}, grazers {:.1}", 2 * y + 2, r.iter().filter(|r| r[y][0] > 0).count(), r.iter().filter(|r| r[y][1] > 0).count(), r.iter().filter(|r| r[y][0] > 0 && r[y][1] > 0).count(), r.iter().map(|r| r[y][0]).sum::<usize>() as f64 / 24.0, r.iter().map(|r| r[y][1]).sum::<usize>() as f64 / 24.0); }
}
