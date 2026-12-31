//! feed: what a parent with a hungry child near is inclined to do, by where it stands in the chain. STOCK...
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
fn main() {
    for path in std::env::args().skip(1) {
        let all = stock::load(path.as_ref()).unwrap();
        let mut s = [(0.0f64, 0.0f64); 9];
        for seed in 0..8 {
            let set = Settings { w: 96, h: 96, founders: 102, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 300 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
            for t in 0..3 * DAY {
                p.tick();
                if t < DAY || t % 40 != 0 || p.world.light() < 0.3 { continue }
                let w = &p.world; let a = &w.agents;
                for i in 0..a.len() {
                    if a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.age[i] < ADULT { continue }
                    let kid = (0..a.len()).filter(|&j| w.parent_of(i, j) && a.energy[j] > 0.0 && a.age[j] >= NURSING && a.age[j] < 11 * LIFE_YEAR && a.energy[j] + a.broth[j] < 0.5 * a.cap[j]).map(|j| ((a.x[j] - a.x[i]).hypot(a.y[j] - a.y[i]), j)).filter(|k| k.0 < 8.0).min_by(|x, y| x.0.total_cmp(&y.0));
                    let odds = p.leaning(w, i, None);
                    let of = |act: u8| odds[act as usize + WAYS - 8] as f64;
                    let t = w.tile(i);
                    let food = w.takes_food(i, w.within_reach(i, t));
                    let holds = a.held[i] > 0.05;
                    let full = a.energy[i] > 0.7 * a.cap[i];
                    let mut add = |k: usize, v: f64| { s[k].0 += v; s[k].1 += 1.0 };
                    match kid {
                        Some((far, _)) => {
                            if holds && far < REACH { add(0, of(GIVE)); }
                            if holds && far >= REACH { add(1, odds[13] as f64); }
                            if !holds && food && full { add(2, of(TAKE)); add(3, of(EAT)); }
                            if !holds && !food && full { add(4, (odds[2] + odds[3] + odds[4]) as f64); add(5, odds[13] as f64); }
                        }
                        None => { if !holds && food && full { add(6, of(TAKE)); add(7, of(EAT)); } if holds { add(8, of(GIVE)); } }
                    }
                }
            }
        }
        let n = ["gives (food in hand, child in reach)", "goes to the child (food in hand)", "takes food (full, food here)", "eats it instead", "goes for food (full)", "goes to the child empty-handed", "takes food (no hungry child)", "eats it (no hungry child)", "gives (no hungry child)"];
        println!("{}", path.rsplit('/').next().unwrap());
        for (n, s) in n.iter().zip(&s) { println!("   {n:42} {:5.1}%  ({})", 100.0 * s.0 / s.1.max(1.0), s.1); }
    }
}
