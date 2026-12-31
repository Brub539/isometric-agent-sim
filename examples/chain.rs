//! chain: how far does the brain know the way from ore to iron? Every tenth grown-up is put at one link of it
//! at eight in the morning of the third day, and a day later we look who has iron. STOCK.
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

type Put = fn(&mut World, usize);
fn at_fire(w: &mut World, i: usize) {
    let t = w.tile(i);
    w.tiles.fire[t] = w.tiles.fire[t].max(400);
}
fn ore(w: &mut World, i: usize) {
    let a = &mut w.agents;
    (a.load[i], a.rock[i], a.ore[i], a.cut[i], a.tool[i], a.iron[i]) = (1.0, true, true, 0.0, 1.0, 0.0);
}
const LINKS: [(&str, Put); 6] = [
    ("nothing given", |_, _| {}),
    ("ore in hand, half smelted, beside a fire", |w, i| { ore(w, i); at_fire(w, i); w.agents.cut[i] = 0.5; }),
    ("ore in hand beside a fire", |w, i| { ore(w, i); at_fire(w, i); }),
    ("ore in hand", |w, i| ore(w, i)),
    ("at a vein with a sharp tool and empty hands", |w, i| {
        let t = w.tile(i);
        (w.agents.load[i], w.agents.tool[i], w.agents.iron[i]) = (0.0, 1.0, 0.0);
        if let Ok(v) = usize::try_from(w.map.vein[t]) { (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(v); }
    }),
    ("at a boulder with empty hands", |w, i| {
        let t = w.tile(i);
        (w.agents.load[i], w.agents.tool[i], w.agents.iron[i]) = (0.0, 1.0, 0.0);
        if let Ok(v) = usize::try_from(w.map.quarry[t]) { (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(v); }
    }),
];
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let n = std::env::var("N").map_or(8, |v| v.parse::<u64>().unwrap());
    for (name, put) in LINKS {
        let sums: Vec<[f64; 6]> = (0..n).into_par_iter().map(|seed| {
            let set = Settings { w: 96, h: 96, founders: 102, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 300 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
            for _ in 0..2 * DAY + DAY / 10 { p.tick(); }
            let who: Vec<(usize, i32)> = (0..p.world.agents.len()).filter(|&i| p.world.agents.energy[i] > 0.0 && p.world.agents.age[i] >= ADULT).step_by(10).map(|i| (i, p.world.agents.uid[i])).collect();
            for &(i, _) in &who { put(&mut p.world, i); }
            let mut got = vec![[false; 4]; who.len()];
            for _ in 0..DAY {
                p.tick();
                let a = &p.world.agents;
                for (k, &(i, uid)) in who.iter().enumerate() {
                    if a.uid[i] != uid || a.energy[i] <= 0.0 { continue }
                    got[k][0] |= a.load[i] >= 1.0 && a.ore[i];
                    got[k][1] |= a.load[i] >= 1.0 && a.rock[i] && !a.ore[i];
                    got[k][2] |= a.ore[i] && a.cut[i] > 0.0;
                    got[k][3] |= a.iron[i] > 0.0;
                }
            }
            let c = |j: usize| got.iter().filter(|g| g[j]).count() as f64;
            [who.len() as f64, c(0), c(1), c(2), c(3), 0.0]
        }).collect();
        let s = |k: usize| sums.iter().map(|x| x[k]).sum::<f64>();
        println!("{name:45} of {:3}: had ore {:3.0}%  rough stone {:3.0}%  began to smelt {:3.0}%  has iron {:3.0}%", s(0), 100.0 * s(1) / s(0), 100.0 * s(2) / s(0), 100.0 * s(3) / s(0), 100.0 * s(4) / s(0));
    }
}
