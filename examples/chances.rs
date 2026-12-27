//! chances STOCK: how often in a grown person's year the moments come in which something would pay. A moment begins when it was not there for 50 ticks. 12 islands, 3 years.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
use std::collections::HashMap;
fn full(w: &World, i: usize) -> f64 { (w.agents.energy[i] + w.agents.broth[i]) / w.agents.cap[i] }
fn grazer(w: &World, i: usize) -> bool { w.wild_neighbour(i).is_some_and(|a| w.animals.kind[a] == GRAZER) }
fn y(w: &World) -> i32 { w.tick % YEAR }
type F = fn(&World, usize) -> bool;
const ALL: &[(&str, F)] = &[
    ("carries a spear (share of time)", |w, i| w.agents.spear[i] > 0.0),
    ("hungry in winter (tick 850 to 1150)", |w, i| (850..1150).contains(&y(w)) && full(w, i) < 0.5),
    ("the same, a grazer in reach", |w, i| (850..1150).contains(&y(w)) && full(w, i) < 0.5 && grazer(w, i)),
    ("the same, and carries a spear", |w, i| (850..1150).contains(&y(w)) && full(w, i) < 0.5 && grazer(w, i) && w.agents.spear[i] > 0.0),
    ("hungry at any time, a grazer in reach, carries a spear", |w, i| full(w, i) < 0.5 && grazer(w, i) && w.agents.spear[i] > 0.0),
    ("own child under half fed beside, food in hand", |w, i| w.agents.held[i] > 0.0 && w.neighbour(i).is_some_and(|j| w.parent_of(i, j) && w.agents.age[j] < ADULT && !w.agents.carried[j] && full(w, j) < 0.5)),
    ("full on a good plant as winter begins (560 to 760)", |w, i| (560..760).contains(&y(w)) && full(w, i) > 0.75 && { let q = w.tiles.plant_at[w.tile(i)]; q >= 0 && w.leaves(q as usize) > 0.4 }),
];
fn main() {
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Vec<[f64; 3]>> = (0..12u64).into_par_iter().map(|k| {
            let set = Settings { w: 56, h: 56, founders: 35, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 517_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut last: HashMap<(i32, usize), i32> = HashMap::new(); let mut s = vec![[0.0; 3]; ALL.len()];
            for _ in 0..3 * YEAR { p.tick(); let w = &p.world;
                for i in 0..w.agents.len() { if w.agents.energy[i] <= 0.0 || w.agents.age[i] < ADULT { continue; }
                    let asleep = w.agents.asleep[i] > 0;
                    for (q, (_, fits)) in ALL.iter().enumerate() { s[q][2] += 1.0; if asleep || !fits(w, i) { continue; } s[q][1] += 1.0;
                        let e = last.entry((w.agents.uid[i], q)).or_insert(-1000); if w.tick - *e > 50 { s[q][0] += 1.0; } *e = w.tick; } } }
            s }).collect();
        println!("## {path}");
        for (q, (name, _)) in ALL.iter().enumerate() { let v: Vec<f64> = (0..3).map(|k| all.iter().map(|a| a[q][k]).sum()).collect(); println!("{:62} {:6.2} times a person and year, {:5.2}% of the time", name, v[0] / v[2] * YEAR as f64, 100.0 * v[1] / v[2]); }
    }
}
