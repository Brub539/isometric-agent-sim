//! ties STOCK...: how grown people treat own children, relatives, friends (last dealing was a gift), foes (last dealing was a blow)
//! and strangers, for each 1000 waking ticks with that one in reach; and what they do in each part of the day.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::world::Kind;
use rayon::prelude::*;
use std::collections::HashMap;
const WHO: [&str; 5] = ["own child", "relative", "friend", "foe", "stranger"];
const DEEDS: [&str; 7] = ["gives food", "gives, it is hungry and food in hand", "gives, it is full and food in hand", "strikes", "strikes, itself hungry and it holds food", "strikes, neither", "woos"];
const PARTS_OF_DAY: [&str; 6] = ["morning", "forenoon", "noon", "afternoon", "evening", "night"];
const JOBS: [&str; 11] = ["asleep", "rests", "walks", "eats", "drinks", "gathers", "hunts", "builds", "farms", "deals", "other"];
#[derive(Clone)]
struct Sum { by: [[[f64; 2]; 7]; 5], near: [f64; 5], day: [[f64; 11]; 6], body: [[f64; 6]; 6], years: f64, warm: [[f64; 7]; 6], kinds: Vec<[f64; 12]>, lives: Vec<f64> }
const KINDS: [&str; 12] = ["gives food", "courts", "strikes", "robs", "steals from a store", "strikes a door", "drives out", "lets in", "moves in with", "sides with the robbed", "sleeps by another under a roof", "feeds by milk or carries"];
fn part(tick: i32) -> usize { let d = tick % DAY; match d { 0..=59 => 0, 60..=89 => 1, 90..=149 => 2, 150..=209 => 3, 210..=239 => 4, _ => 5 } }
fn job(act: u8) -> usize { match act { SLEEP => 0, REST => 1, 1..=8 => 2, EAT | EAT_HELD => 3, DRINK_UP => 4, TAKE | HEW | BREAK | MAKE => 5, HUNT => 6, BUILD | LAY | KINDLE => 7, FARM => 8, GIVE | HIT | WOO => 9, _ => 10 } }
fn main() {
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (n, size, years) = (get("N", 24), 64, get("YEARS", 3) as i32);
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Sum> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 540_000 + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = Sum { by: [[[0.0; 2]; 7]; 5], near: [0.0; 5], day: [[0.0; 11]; 6], body: [[0.0; 6]; 6], years: 0.0, warm: [[0.0; 7]; 6], kinds: vec![[0.0; 12]; years as usize], lives: vec![0.0; years as usize] };
            let mut up: HashMap<i32, [i32; 2]> = HashMap::new();
            let mut robbed: HashMap<i32, (i32, i32)> = HashMap::new();
            let mut last: HashMap<(i32, i32), bool> = HashMap::new(); // (who was treated, by whom) -> kindly
            for _ in 0..years * YEAR {
                p.think();
                let mut met: Vec<(usize, usize, usize, bool, bool)> = vec![];
                let mut was: Vec<(usize, f64, f64)> = vec![];
                {
                    let w = &p.world; let a = &w.agents;
                    if w.tick % 20 == 0 { for i in 0..a.len() { if a.energy[i] > 0.0 { up.entry(a.uid[i]).or_insert([a.mother[i], a.father[i]]); } } }
                    let above = |u: i32| -> Vec<i32> { let mut v = vec![u]; let mut from = 0; for _ in 0..3 { let to = v.len(); for q in from..to { if let Some(m) = up.get(&v[q]) { v.extend(m.iter().copied().filter(|&x| x >= 0)); } } from = to; } v };
                    let d = part(w.tick);
                    for i in 0..a.len() {
                        if a.energy[i] <= 0.0 || a.age[i] < ADULT { continue; }
                        s.years += 1.0 / YEAR as f64;
                        let act = if a.asleep[i] > 0 { SLEEP } else { p.actions[i] };
                        s.day[d][job(act)] += 1.0;
                        if w.tick % YEAR < 600 {
                            let t = w.tile(i); let act = if a.asleep[i] > 0 { SLEEP } else { act }; let shade = w.map.kind[t] == FOREST || w.roof(t) > 0.0; let idle = matches!(act, REST | SLEEP); let q = &mut s.warm[d];
                            q[0] += 1.0; q[1] += (!shade && !idle) as u8 as f64; q[2] += (!shade && idle) as u8 as f64; q[3] += (shade && !idle) as u8 as f64; q[4] += (shade && idle) as u8 as f64; q[5] += w.drinks_from(i, t).is_some() as u8 as f64;
                        }
                        let yr = ((w.tick / YEAR) as usize).min(years as usize - 1); let kk = &mut s.kinds[yr];
                        kk[1] += (act == WOO && w.can(i, WOO)) as u8 as f64;
                        was.push((i, a.eaten[i], a.water[i]));
                        if a.asleep[i] > 0 { continue; }
                        let Some(j) = w.neighbour(i) else { continue };
                        let rel = if w.parent_of(i, j) { 0 } else {
                            let (x, y) = (above(a.uid[i]), above(a.uid[j]));
                            if x.iter().any(|u| y.contains(u)) { 1 } else { match last.get(&(a.uid[i], a.uid[j])) { Some(true) => 2, Some(false) => 3, None => 4 } }
                        };
                        s.near[rel] += 1.0;
                        let has = a.held[i] > 0.05 && a.held_look[i] >= 0 && a.held_look[i] != -1;
                        let full = |q: usize| a.energy[q] / a.cap[q];
                        let need = a.held[j] > 0.05 && full(i) < 0.5;
                        met.push((i, j, rel, has, need));
                        let (g, h) = (p.actions[i] == GIVE && w.can(i, GIVE), p.actions[i] == HIT && w.can(i, HIT));
                        let b = &mut s.by[rel];
                        b[0][0] += g as u8 as f64; b[0][1] += 1.0;
                        if has && full(j) < 0.5 { b[1][0] += g as u8 as f64; b[1][1] += 1.0; }
                        if has && full(j) > 0.8 { b[2][0] += g as u8 as f64; b[2][1] += 1.0; }
                        b[3][0] += h as u8 as f64; b[3][1] += 1.0;
                        if need { b[4][0] += h as u8 as f64; b[4][1] += 1.0; }
                        if a.held[j] <= 0.05 && full(i) > 0.8 { b[5][0] += h as u8 as f64; b[5][1] += 1.0; }
                        b[6][0] += (p.actions[i] == WOO && w.can(i, WOO)) as u8 as f64; b[6][1] += 1.0;
                    }
                }
                p.act();
                let w = &p.world; let a = &w.agents;
                let d = part(w.tick - 1);
                let lit = w.light();
                for (i, eaten, water) in was { if a.energy[i] > 0.0 { let b = &mut s.body[d]; b[0] += 1.0; b[1] += (a.eaten[i] - eaten).max(0.0); b[2] += (water - a.water[i]).max(0.0); b[3] += w.air(w.tile(i), lit); b[4] += (w.feels(i, w.tile(i), lit) - w.critical(i) - COMFORT > 0.0) as u8 as f64; } }
                let yr = (((w.tick - 1) / YEAR) as usize).min(years as usize - 1); let warm = (w.tick - 1) % YEAR < 600; s.lives[yr] += w.alive() as f64 / YEAR as f64;
                if w.tick % 10 == 0 { let mut under: HashMap<i32, f64> = HashMap::new(); for i in 0..a.len() { if a.energy[i] > 0.0 && a.asleep[i] > 0 && a.age[i] >= ADULT && w.roof(w.tile(i)) > 0.0 { *under.entry(w.tile(i) as i32).or_default() += 1.0; } if a.energy[i] > 0.0 && a.carried[i] { s.kinds[yr][11] += 10.0; } } s.kinds[yr][10] += 10.0 * under.values().filter(|v| **v > 1.0).sum::<f64>(); }
                for e in &w.events {
                    let k = match e.kind { Kind::Gave => 0, Kind::Struck => 2, Kind::Robbed => 3, Kind::Stole => 4, Kind::Raided => 5, Kind::DrivenOut => 6, Kind::LetIn => 7, Kind::MovedIn => 8, _ => 99 };
                    if k < 12 { s.kinds[yr][k] += 1.0; }
                    if e.kind == Kind::Robbed { robbed.insert(e.who, (w.tick, e.whom)); }
                    if e.kind == Kind::Struck { if let Some(&(t, v)) = robbed.get(&e.whom) { if w.tick - t <= 12 && w.tick > t && e.who != v { s.kinds[yr][9] += 1.0; robbed.remove(&e.whom); } } }
                    if e.kind == Kind::Hunted && warm { s.warm[d][6] += 1.0; }
                }
                for e in &w.events { match e.kind { Kind::Gave => { last.insert((e.whom, e.who), true); } Kind::Struck => { last.insert((e.whom, e.who), false); } Kind::Hunted => s.body[d][5] += 1.0, _ => {} } }
                if w.alive() == 0 { break; }
            }
            s
        }).collect();
        println!("## {path}");
        let sum = |g: &dyn Fn(&Sum) -> f64| all.iter().map(g).sum::<f64>();
        println!("{:<44}{}", "for 1000 waking ticks beside one", WHO.map(|w| format!("{w:>12}")).concat());
        println!("{:<44}{}", "time beside one, share", (0..5).map(|r| format!("{:>12.3}", sum(&|s| s.near[r]) / sum(&|s| s.near.iter().sum()))).collect::<String>());
        for d in 0..7 { println!("{:<44}{}", DEEDS[d], (0..5).map(|r| { let n = sum(&|s| s.by[r][d][1]); if n < 300.0 { format!("{:>12}", "-") } else { format!("{:>12.2}", 1000.0 * sum(&|s| s.by[r][d][0]) / n) } }).collect::<String>()); }
        let all_of = |d: usize| 1000.0 * (0..5).map(|r| sum(&|s| s.by[r][d][0])).sum::<f64>() / (0..5).map(|r| sum(&|s| s.by[r][d][1])).sum::<f64>();
        println!("whoever it is: hungry {:.1}, full {:.1}", all_of(1), all_of(2));
        println!("{:<14}{} | {:>7}{:>7}{:>7}{:>7}{:>8}", "awake: ", JOBS[1..].iter().map(|j| format!("{j:>8}")).collect::<String>(), "asleep", "eats", "water", "air", "too hot");
        for d in 0..6 {
            let awake = sum(&|s| s.day[d][1..].iter().sum()); let b = |q: usize| sum(&|s| s.body[d][q]) / sum(&|s| s.body[d][0]);
            println!("{:<14}{} | {:>7.1}{:>7.3}{:>7.3}{:>7.1}{:>8.1}  kills {:.2}", PARTS_OF_DAY[d], (1..11).map(|j| format!("{:>8.1}", 100.0 * sum(&|s| s.day[d][j]) / awake)).collect::<String>(), 100.0 * sum(&|s| s.day[d][0]) / (awake + sum(&|s| s.day[d][0])), b(1), b(2), b(3), 100.0 * b(4), 1000.0 * b(5));
        }
        println!("warm half, all the time      busy in the sun  idle in the sun  busy in shade  idle in shade   at water   kills/1000");
        for d in 0..6 { let m = |q: usize| sum(&|s| s.warm[d][q]) / sum(&|s| s.warm[d][0]); println!("{:<26}{:>16.1}{:>17.1}{:>15.1}{:>15.1}{:>11.1}{:>13.2}", PARTS_OF_DAY[d], 100.0 * m(1), 100.0 * m(2), 100.0 * m(3), 100.0 * m(4), 100.0 * m(5), 1000.0 * m(6)); }
        println!("dealings a person and year, and the share of island-years in which it happens at least five times");
        for k in 0..12 { let on = all.iter().flat_map(|s| s.kinds.iter()).filter(|y| y[k] >= 5.0).count() as f64 / all.iter().map(|s| s.kinds.len()).sum::<usize>() as f64; println!("  {:<34}{:>9.2}{:>8.0}%", KINDS[k], sum(&|s| s.kinds.iter().map(|y| y[k]).sum()) / sum(&|s| s.lives.iter().sum()), 100.0 * on); }
    }
}
