//! credit STATE: how much of what an act really does can be told from chance in training? Lives on training islands without learning, and looks at the praise that acts get there, for several ways to hand it back.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::training::{island::{weigh, Credit, Horizon, Moment}, ppo::*, school::*};
use rayon::prelude::*;
const fn act(a: u8) -> usize { a as usize - 8 + WAYS }
fn main() {
    let get = |n: &str, d: f64| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let millions = get("MILLIONS", 8.0);
    for path in std::env::args().skip(1) {
        let state = stock::load_numbers(std::path::Path::new(&path)).unwrap();
        let recipe = Recipe { epochs: 0, ..RECIPE };
        let lambdas = [0.0f32, 0.5, 0.8, 0.9, 0.95, 0.98, 1.0];
        type Fit = fn(&dyn Fn(usize) -> f32) -> bool;
        let moments: [(&str, Fit, usize); 7] = [
            ("own child beside under .5 fed, food in hand: gives", |s| s(S_FEEDS_CHILD) > 0.0 && s(S_FEEDS) > 0.5 && s(S_HOLDS) > 0.0, act(GIVE)),
            ("own child beside over .7 fed, food in hand: gives", |s| s(S_FEEDS_CHILD) > 0.0 && s(S_FEEDS) < 0.3 && s(S_HOLDS) > 0.0, act(GIVE)),
            ("somebody else beside, food in hand: gives", |s| s(S_FEEDS_CHILD) == 0.0 && s(S_HOLDS) > 0.0, act(GIVE)),
            ("cooling, cold days, full (>.75): takes", |s| s(S_TURNS) < 0.0 && s(S_SEASON) < 0.0 && s(S_ENERGY) > 0.75, act(TAKE)),
            ("warm days, full (>.75): takes", |s| s(S_SEASON) > 0.3 && s(S_ENERGY) > 0.75, act(TAKE)),
            ("hungry (<.4), prey in reach: hunts", |s| s(S_ENERGY) < 0.4 && s(S_PREY) > 0.0, act(HUNT)),
            ("any: farms", |_| true, act(FARM)),
        ];
        let all: Vec<_> = (0..4u64).into_par_iter().map(|k| {
            let mut t = Trainer::untrained(9000 + k, recipe, (1u32 << PARTS.len()) - 1, WHOLE); t.resume(&state);
            let mut teacher = Teacher::new(t, 6, 0.0);
            // for each lambda: n, sum, square of all; explained: sum (aim-value)^2, aim, aim^2 ; for each moment n of moment, n acted, sum, square acted, sum square others
            let mut whole = vec![[0.0f64; 3]; 7]; let mut fit = [0.0f64; 4]; let mut each = vec![vec![[0.0f64; 6]; 7]; 7];
            let mut lived = 0.0;
            while lived < millions * 1e6 / 4.0 {
                while teacher.live(400) < 60_000 {}
                let r = teacher.weigh(); lived += r.lived;
                for row in teacher.rows() {
                    let mut row: Vec<Moment> = row.clone(); if row.is_empty() { continue; }
                    for (l, &lambda) in lambdas.iter().enumerate() {
                        let c = Credit { views: [Horizon { gamma: 0.998, lambda, aim: 1.0 }, Horizon { gamma: 0.9995, lambda: 0.99, aim: 0.99 }], far: 0.0 };
                        let after = row.last().unwrap().value; weigh(&mut row, after, &c);
                        for m in &row {
                            let a = m.advantage as f64; whole[l][0] += 1.0; whole[l][1] += a; whole[l][2] += a * a;
                            if l == 0 { let aim = m.aim[0] as f64; fit[0] += 1.0; fit[1] += (aim - m.value[0] as f64).powi(2); fit[2] += aim; fit[3] += aim * aim; }
                            let me = m.scene.told.me(); let s = |k: usize| me.iter().find(|f| f.0 as usize == k).map_or(0.0, |f| f.1);
                            for (q, (_, fits, what)) in moments.iter().enumerate() {
                                if !m.scene.choice.can[*what] || !fits(&s) { continue; }
                                let e = &mut each[l][q]; let k = if m.scene.choice.act as usize == *what { 0 } else { 3 };
                                e[k] += 1.0; e[k + 1] += a; e[k + 2] += a * a;
                            }
                        }
                    }
                }
                let kept = teacher.kept; teacher.go_on(&r, kept);
            }
            (whole, fit, each, lived)
        }).collect();
        let lived: f64 = all.iter().map(|a| a.3).sum(); let f: Vec<f64> = (0..4).map(|k| all.iter().map(|a| a.1[k]).sum()).collect();
        println!("## {path}: {:.1}M ticks, {:.1}M decisions; the judge explains {:.0}% of what comes (spread {:.0}, left {:.0})", lived / 1e6, f[0] / 1e6, 100.0 * (1.0 - f[1] / f[0] / (f[3] / f[0] - (f[2] / f[0]).powi(2))), 100.0 * (f[3] / f[0] - (f[2] / f[0]).powi(2)).sqrt(), 100.0 * (f[1] / f[0]).sqrt());
        for (l, lambda) in lambdas.iter().enumerate() {
            let w: Vec<f64> = (0..3).map(|k| all.iter().map(|a| a.0[l][k]).sum()).collect(); let mean = w[1] / w[0];
            println!("lambda {lambda}: spread of all praise {:.1}", 100.0 * (w[2] / w[0] - mean * mean).sqrt());
            for (q, m) in moments.iter().enumerate() {
                let e: Vec<f64> = (0..6).map(|k| all.iter().map(|a| a.2[l][q][k]).sum()).collect();
                let (a, b) = (e[1] / e[0], e[4] / e[3]); let (va, vb) = (e[2] / e[0] - a * a, e[5] / e[3] - b * b);
                let gap = a - b; let se = (va / e[0] + vb / e[3]).sqrt();
                println!("   {:55} {:6.0} of {:8.0} ({:.1}%)  more praise than for the rest {:+.1} ({:.1}), one try says {:.3} of a spread; clear (3 errors) after {:.1}M ticks", m.0, e[0], e[0] + e[3], 100.0 * e[0] / (e[0] + e[3]), 100.0 * gap, 100.0 * se, gap / va.sqrt(), lived / 1e6 * (3.0 * se / gap).powi(2));
            }
        }
    }
}
