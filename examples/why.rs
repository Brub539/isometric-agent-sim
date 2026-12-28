//! why STOCK...: what lies near a grown-up who starves, 60 ticks before its death, next to any grown-up at the same time of the year. 16 islands, 3 years.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
use std::collections::HashMap;
fn near(w: &World, i: usize) -> [f64; 9] {
    let a = &w.agents; let (x, y) = w.map.grid.place(w.tile(i)); let mut v = [0.0; 9];
    for dy in -8i32..=8 { for dx in -8i32..=8 { if let Some(t) = w.map.grid.tile(x + dx, y + dy) {
        if let Ok(q) = usize::try_from(w.tiles.plant_at[t]) { if w.plants.toxin[q] < 0.3 { let l = w.leaves(q).max(0.0); v[0] += l; if l > 0.05 { v[8] += 1.0; } } }
        v[1] += w.tiles.pit[t]; if w.tiles.pit_by[t] == a.uid[i] { v[2] += w.tiles.pit[t]; } v[3] += w.tiles.pile[t]; } } }
    v[4] = (0..w.animals.len()).filter(|&b| w.animals.kind[b] == GRAZER && w.animals.food[b] > 0.0 && (w.animals.x[b] - a.x[i]).hypot(w.animals.y[b] - a.y[i]) < 8.0).count() as f64;
    v[5] = (0..a.len()).filter(|&j| j != i && a.energy[j] > 0.0 && (a.x[j] - a.x[i]).hypot(a.y[j] - a.y[i]) < 8.0).count() as f64;
    v[6] = (a.energy[i] + a.broth[i]) / a.cap[i]; v[7] = a.pits[i].iter().filter(|&&t| t >= 0).map(|&t| w.tiles.pit[t as usize]).sum(); v
}
fn main() {
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Vec<(usize, bool, [f64; 9])>> = (0..16u64).into_par_iter().map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 519_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut out = vec![]; let mut kept: Vec<HashMap<i32, [f64; 9]>> = vec![];
            for _ in 0..3 * YEAR {
                p.tick(); let w = &p.world; let a = &w.agents; let s = (w.tick % YEAR) as usize / 200;
                if w.tick % 20 == 0 { kept.push((0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT).map(|i| (a.uid[i], near(w, i))).collect()); if w.tick % 100 == 0 { for v in kept.last().unwrap().values() { out.push((s, false, *v)); } } }
                for i in 0..a.len() { if a.died[i] == STARVED && a.age[i] >= ADULT && kept.len() > 3 { if let Some(v) = kept[kept.len() - 4].get(&a.uid[i]) { out.push((s, true, *v)); } } }
            } out }).collect();
        println!("{path}\nseason(200 ticks each) | who | n | leaves in 8 tiles, plants with leaves, roots there, own roots there, roots it knows of anywhere, food lying, grazers, people | own fullness");
        for s in 0..6 { for d in [true, false] { let r: Vec<&[f64; 9]> = all.iter().flatten().filter(|x| x.0 == s && x.1 == d).map(|x| &x.2).collect(); let n = r.len().max(1) as f64; let m = |k: usize| r.iter().map(|v| v[k]).sum::<f64>() / n; let none = r.iter().filter(|v| v[0] + v[7] < 0.3).count() as f64 / n;
            println!("{} | {} | {:5} | {:.2} {:.1} {:.2} {:.2} {:.2} {:.2} {:.1} {:.1} | {:.2} | less than .3 of leaves and known roots {:.0}%", s * 200, if d { "starves" } else { "anyone " }, r.len(), m(0), m(8), m(1), m(2), m(7), m(3), m(4), m(5), m(6), 100.0 * none); } }
    }
}
