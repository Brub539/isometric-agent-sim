//! dusk: whether people mind the hour: how far from home they are through the day, when they set off for home by
//! how far they are, how far they go by when they leave, and who is caught out after dark. STOCK [FROM] [DAYS], N islands.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
use std::collections::HashMap;

const NEAR: f64 = 4.0;
const FAR: [f64; 5] = [4.0, 8.0, 14.0, 22.0, 1e9];
const LEFT: [f64; 7] = [6.0, 8.0, 10.0, 12.0, 15.0, 18.0, 30.0];
fn hour(t: i32) -> f64 { 6.0 + 24.0 * t as f64 / DAY as f64 }
#[derive(Default, Clone, Copy)]
struct Mean { s: f64, q: f64, n: f64 }
impl Mean {
    fn add(&mut self, v: f64) { self.s += v; self.q += v * v; self.n += 1.0 }
    fn and(self, o: Mean) -> Mean { Mean { s: self.s + o.s, q: self.q + o.q, n: self.n + o.n } }
    fn get(self) -> f64 { self.s / self.n.max(1.0) }
    fn err(self) -> f64 { ((self.q / self.n.max(1.0) - self.get().powi(2)).max(0.0) / self.n.max(1.0)).sqrt() }
}
#[derive(Default, Clone)]
struct All { away: [Mean; 24], dark: Mean, late: Mean, sets: [Mean; 4], goes: [Mean; 6], cold: f64, n: f64 }
#[derive(Clone, Copy)]
struct Trip { began: i32, most: f64, at: i32 }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let get = |k: usize, or: i32| args.get(k).map_or(or, |v| v.parse().unwrap());
    let (from, days, n) = (get(1, 2 * DAY), get(2, 4), std::env::var("N").map_or(12, |v| v.parse::<u64>().unwrap()));
    let runs: Vec<All> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 96 * 96 / 90, parts: EVERY_PART & !if std::env::var("NOLAND").is_ok() { LAND } else { 0 } };
        let mut p = Population::new(set, 100 + seed, all.clone(), Customs { mind: if std::env::var("NOHOUR").is_ok() { isosim_engine::brain::WHOLE & !isosim_engine::brain::HOURS } else { isosim_engine::brain::WHOLE }, frozen: true, ..Customs::default() });
        let mut o = All::default();
        let mut trips: HashMap<i32, Trip> = HashMap::new();
        for tick in 0..from + days * DAY {
            p.tick();
            let w = &p.world;
            if w.alive() == 0 { break; }
            if tick < from { continue; }
            let a = &w.agents;
            let t = w.tick % DAY;
            for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT) {
                o.n += 1.0;
                let Ok(home) = usize::try_from(a.home[i]) else { trips.remove(&a.uid[i]); continue };
                let (x, y) = w.map.grid.centre(home);
                let far = (x - a.x[i]).hypot(y - a.y[i]);
                o.away[(t * 24 / DAY) as usize].add(far);
                let dusk = (DAYLIGHT * DAY as f64) as i32;
                if t == dusk { o.dark.add((far > NEAR) as u8 as f64); }
                if t > dusk && t <= dusk + DAY / 6 { o.late.add((far > NEAR && a.asleep[i] <= 0) as u8 as f64); }
                if far > NEAR {
                    let s = trips.entry(a.uid[i]).or_insert(Trip { began: w.tick, most: 0.0, at: w.tick });
                    s.most = s.most.max(far);
                    if far >= 0.85 * s.most { s.at = w.tick; }
                } else if let Some(s) = trips.remove(&a.uid[i]) {
                    let b = LEFT.iter().rposition(|&h| hour(s.began % DAY) >= h).unwrap().min(5);
                    o.goes[b].add(s.most);
                    // The way back that ends an afternoon.
                    if s.at / DAY == w.tick / DAY && hour(t) >= 15.0 && hour(s.at % DAY) >= 12.0 {
                        o.sets[FAR.iter().rposition(|&d| s.most >= d).unwrap().min(3)].add(hour(s.at % DAY));
                    }
                }
            }
        }
        o
    }).collect();
    let sum = |f: &dyn Fn(&All) -> Mean| runs.iter().map(f).fold(Mean::default(), Mean::and);
    let show = |m: Mean| format!("{:.1} ±{:.1} ({})", m.get(), m.err(), m.n);
    println!("tiles from home by the hour from 6: {}", (0..24).map(|h| format!("{:.0}", sum(&|r| r.away[h]).get())).collect::<Vec<_>>().join(" "));
    let each: Vec<String> = runs.iter().map(|r| format!("{:.0}", 100.0 * r.dark.get())).collect();
    println!("away from home as it gets dark: {:.1}% (by island {}), awake and away in the first hours of dark: {:.1}%", 100.0 * sum(&|r| r.dark).get(), each.join(" "), 100.0 * sum(&|r| r.late).get());
    println!("sets off for home at, when 4 to 8 tiles away, 8 to 14, 14 to 22, farther: {}", (0..4).map(|k| show(sum(&|r| r.sets[k]))).collect::<Vec<_>>().join(", "));
    println!("goes so far when leaving from 6, 8, 10, 12, 15, 18: {}", (0..6).map(|k| show(sum(&|r| r.goes[k]))).collect::<Vec<_>>().join(", "));
}
