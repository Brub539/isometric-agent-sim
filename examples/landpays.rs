//! landpays: what it would be worth to have damp soil around the home, or a home on dry ground. Half of the
//! families, by lot, get it for nothing; nobody is told. STOCK, N islands, DAYS.
use isosim_engine::evolution::population::*; use isosim_engine::evolution::stock; use isosim_engine::settings::*; use rayon::prelude::*;
fn main() {
    let all = stock::load(std::env::args().nth(1).unwrap().as_ref()).unwrap();
    let get = |k: &str, or: i32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (n, days, reach) = (get("N", 48) as u64, get("DAYS", 4), get("REACH", 1));
    let rows: Vec<[f64; 12]> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 64, h: 64, founders: 46, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 500 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        p.world.begin_lived_in(YEAR / 8, YEAR / 4);
        let w = &p.world; let g = w.map.grid; let mut dice = isosim_engine::rng::Rng::from_seed(seed);
        // Who: everybody with a home, by the tile of the home.
        let mut homes: Vec<usize> = (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0).map(|h| w.homes.tile[h] as usize).collect(); homes.sort();
        let lot: Vec<bool> = homes.iter().map(|_| dice.unit() < 0.5).collect();
        let who: Vec<(i32, usize, bool)> = (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0).filter_map(|i| { let k = homes.iter().position(|&t| t as i32 == w.agents.home[i])?; Some((w.agents.uid[i], i, lot[k])) }).collect();
        let eaten0: Vec<f64> = who.iter().map(|&(_, i, _)| w.agents.eaten[i]).collect();
        let damp: Vec<usize> = homes.iter().zip(&lot).filter(|x| *x.1).flat_map(|(&t, _)| { let (x, y) = g.place(t); (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| (x + dx, y + dy))).filter_map(move |(x, y)| g.tile(x, y)) }).collect();
        let mut last: Vec<f64> = eaten0.clone();
        for _ in 0..days * DAY { p.tick(); for &t in &damp { if p.world.map.kind[t] > FRESH { p.world.tiles.moist[t] = p.world.tiles.moist[t].max(0.8); } }
            for (k, &(uid, i, _)) in who.iter().enumerate() { let a = &p.world.agents; if a.uid[i] == uid && a.energy[i] > 0.0 { last[k] = a.eaten[i]; } } }
        let a = &p.world.agents; let mut o = [0.0; 12];
        for (k, &(uid, i, yes)) in who.iter().enumerate() { let s = yes as usize * 6; o[s] += 1.0; let lives = a.uid[i] == uid && a.energy[i] > 0.0; o[s + 1] += lives as u8 as f64; o[s + 2] += last[k] - eaten0[k]; if lives { o[s + 3] += a.energy[i] / a.cap[i]; o[s + 4] += a.children[i] as f64; o[s + 5] += a.crops[i]; } }
        o }).collect();
    let mean = |f: &dyn Fn(&[f64; 12]) -> Option<f64>| { let v: Vec<f64> = rows.iter().filter_map(|r| f(r)).collect(); let m = v.iter().sum::<f64>() / v.len() as f64; (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 * (v.len() as f64 - 1.0))).sqrt()) };
    for (name, k, by) in [("alive, of 100", 1, 0), ("eaten each", 2, 0), ("full, of 100", 3, 1), ("children each", 4, 1), ("from tended plants", 5, 1)] {
        let of = |r: &[f64; 12], s: usize| (r[s + by] > 0.0).then(|| r[s + k] / r[s + by]);
        let (no, yes, d) = (mean(&|r| of(r, 0)), mean(&|r| of(r, 6)), mean(&|r| Some(of(r, 6)? - of(r, 0)?)));
        println!("{name:20} without {:8.2}  with {:8.2}  difference {:+7.2} ({:.2})", no.0, yes.0, d.0, d.1);
    }
}
