//! judged STATE...: what the judge of a training thinks that something is worth, in hundredths: the same moment twice, once with a gift. To be held against what deal finds that it is really worth.
use isosim_engine::brain::{genome::{Genome, GENES}, WHOLE};
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::training::critic;
use rayon::prelude::*;
type F = fn(&World, usize) -> bool; type C = fn(&mut World, usize);
struct Q { name: &'static str, fits: F, before: C, after: C }
fn hand(w: &mut World, j: usize, amount: f64) { w.agents.held_look[j] = if amount > 0.0 { 0 } else { -1 }; (w.agents.held[j], w.agents.held_toxin[j], w.agents.held_bitter[j]) = (amount, 0.0, 0.0); }
fn feed(w: &mut World, j: usize, full: f64) { let a = &mut w.agents; a.energy[j] = full * a.cap[j]; a.gut[j] = 0.0; a.broth[j] = 0.0; }
fn grown(w: &World, i: usize) -> bool { w.agents.age[i] >= ADULT }
fn y(w: &World) -> i32 { w.tick % YEAR }
fn full(w: &World, i: usize) -> f64 { (w.agents.energy[i] + w.agents.broth[i]) / w.agents.cap[i] }
fn home_near(w: &World, i: usize, far: i32) -> bool { usize::try_from(w.agents.home[i]).is_ok_and(|t| { let ((x, y), (a, b)) = (w.map.grid.place(t), w.map.grid.place(w.tile(i))); t != w.tile(i) && w.roof(t) >= HUT && (x - a).abs().max((y - b).abs()) <= far }) }
fn child(w: &World, i: usize) -> Option<usize> { w.neighbour(i).filter(|&j| w.parent_of(i, j) && w.agents.age[j] < ADULT && !w.agents.carried[j] && w.agents.age[j] > NURSING) }
const NO: C = |_, _| {};
fn pit(w: &mut World, i: usize) { let t = w.tile(i); w.agents.pits[i] = [-1; KNOWN_PITS]; w.agents.pits[i][0] = t as i32; w.tiles.pit[t] = 4.0; w.tiles.pit_look[t] = 0; w.tiles.pit_by[t] = w.agents.uid[i]; }
fn larder(w: &mut World, i: usize) { let h = w.agents.home[i] as usize; let look = if w.tiles.pile_look[h] >= 0 { w.tiles.pile_look[h] as u8 } else { 0 }; w.lay(h, isosim_engine::agent::hands::Food { look, amount: 4.0, toxin: 0.0, bitter: 0.0 }); }
const ALL: &[Q] = &[
 Q { name: "27 armful in the hand, tick 640 to 760", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, before: NO, after: |w, i| hand(w, i, 1.0) },
 Q { name: "27 the same, being full (>.75)", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1 && full(w, i) > 0.75, before: NO, after: |w, i| hand(w, i, 1.0) },
 Q { name: "   the same in summer (tick 250 to 400), being full", fits: |w, i| grown(w, i) && (250..400).contains(&y(w)) && w.agents.held[i] < 0.1 && full(w, i) > 0.75, before: NO, after: |w, i| hand(w, i, 1.0) },
 Q { name: "28 armful in late winter (900 to 1050), hungry (<.5)", fits: |w, i| grown(w, i) && (900..1050).contains(&y(w)) && w.agents.held[i] < 0.1 && full(w, i) < 0.5, before: NO, after: |w, i| hand(w, i, 1.0) },
 Q { name: "29 larder of 4 in the own hut within 10, tick 600 to 760", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && home_near(w, i, 10), before: NO, after: larder },
 Q { name: "35 the same in deep winter (880 to 1000)", fits: |w, i| grown(w, i) && (880..1000).contains(&y(w)) && home_near(w, i, 10), before: NO, after: larder },
 Q { name: "36 spear, tick 640 to 760", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.spear[i] <= 0.0 && w.agents.bow[i] <= 0.0, before: NO, after: |w, i| w.agents.spear[i] = 1.0 },
 Q { name: "44 four units of roots here, tick 600 to 760", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && w.vacant(w.tile(i)) && w.home_on(w.tile(i)).is_none(), before: NO, after: pit },
 Q { name: "16 own child beside: .2 full or .5", fits: |w, i| grown(w, i) && child(w, i).is_some(), before: |w, i| { let j = child(w, i).unwrap(); feed(w, j, 0.2) }, after: |w, i| { let j = child(w, i).unwrap(); feed(w, j, 0.5) } },
 Q { name: "   itself: .2 full or .5", fits: |w, i| grown(w, i), before: |w, i| feed(w, i, 0.2), after: |w, i| feed(w, i, 0.5) },
];
fn main() {
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (n, size, from) = (get("N", 32), get("SIZE", 40), get("FROM", 780_000) as u64);
    for path in std::env::args().skip(1) {
        let state = stock::load_numbers(std::path::Path::new(&path)).unwrap();
        let genome: Genome = Box::new(state[..GENES].try_into().unwrap()); let judge = &state[GENES..GENES + critic::SIZE];
        let rows: Vec<Vec<Vec<f64>>> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, from + k as u64, vec![stock::one(&genome)], Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut out = vec![vec![]; ALL.len()];
            while p.world.tick < 2 * YEAR && p.world.alive() > 0 {
                p.tick(); if p.world.tick % 23 != 0 { continue; }
                let w = &p.world; let m = w.agents.len(); let start = (w.tick as usize * 7919) % m;
                for (c, q) in ALL.iter().enumerate() {
                    let free = |i: usize| w.agents.energy[i] > 0.0 && w.agents.asleep[i] <= 0 && !w.agents.carried[i];
                    for i in (start..m).chain(0..start).filter(|&i| free(i) && (q.fits)(w, i)).take(2) {
                        let say = |change: C| { let mut copy = w.clone(); change(&mut copy, i); p.viewed(&copy, i).map(|v| critic::value(judge, &v)[0] as f64) };
                        if let (Some(a), Some(b)) = (say(q.before), say(q.after)) { out[c].push(b - a); }
                    }
                }
            }
            out
        }).collect();
        println!("## {path}");
        for (c, q) in ALL.iter().enumerate() {
            let isl: Vec<f64> = rows.iter().filter(|r| !r[c].is_empty()).map(|r| r[c].iter().sum::<f64>() / r[c].len() as f64).collect();
            let m = isl.iter().sum::<f64>() / isl.len() as f64; let se = (isl.iter().map(|x| (x - m).powi(2)).sum::<f64>() / isl.len() as f64 / (isl.len() as f64 - 1.0)).sqrt();
            println!("{}\t{:+.1} ({:.1})\tn {}", q.name, 100.0 * m, 100.0 * se, rows.iter().map(|r| r[c].len()).sum::<usize>());
        }
    }
}
