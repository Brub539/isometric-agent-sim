//! steps: how high the ground of fresh islands steps, and what waters and lands lie beside each other. N islands, SIZE.
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

fn main() {
    let get = |name: &str, or: usize| std::env::var(name).map_or(or, |v| v.parse().unwrap());
    let (n, size) = (get("N", 12), get("SIZE", 128));
    let all: Vec<[f64; 20]> = (0..n as u64).into_par_iter().map(|seed| {
        let w = World::new(Settings { w: size, h: size, founders: 0, parts: EVERY_PART }, 7 + seed);
        let (m, mut o) = (&w.map, [0.0; 20]);
        let high = |t: usize| m.level[t] as i32;
        for t in 0..m.kind.len() {
            if m.kind[t] == SEA { continue }
            o[0] += 1.0;
            let mut low = false;
            m.grid.sides(t, |s| {
                if m.kind[t] == FRESH && m.kind[s] > FRESH && high(s) < high(t) { low = true; }
                if m.kind[t] == FRESH && m.kind[s] == FRESH && high(s) < high(t) { o[8] += 1.0; }
                if high(s) <= high(t) && m.kind[s] != SEA { o[1 + (high(t) - high(s)).min(5) as usize] += 1.0; }
                if m.kind[s] == SEA { o[9 + (high(t)).min(5) as usize] += 1.0; }
            });
            o[7] += low as u8 as f64;
            o[15] += (m.kind[t] == FRESH) as u8 as f64;
        }
        o[16] = m.land.len() as f64;
        o[17] = (0..m.kind.len()).filter(|&t| m.kind[t] > FRESH).count() as f64;
        for t in 0..m.kind.len() { o[18] += (m.kind[t] > FRESH && w.could_found(t)) as u8 as f64; }
        for t in 0..m.kind.len() { o[19] += (m.kind[t] > FRESH && w.best_plot(A_HOUSE, t, 0, None).is_some()) as u8 as f64; }
        o
    }).collect();
    let names = ["tiles of land", "sides level", "one step", "two", "three", "four", "five and more", "fresh water above dry land beside it", "falls between waters", "", "sea beside level 1", "2", "3", "4", "5 and more", "fresh tiles", "lived on", "dry tiles", "room for a hut", "room for a house"];
    for (k, name) in names.iter().enumerate() { println!("{name:40} {:9.1}", all.iter().map(|o| o[k]).sum::<f64>() / n as f64); }
}
