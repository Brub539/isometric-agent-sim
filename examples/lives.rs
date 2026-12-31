//! lives: what grown people set out to do. Share of waking time and number a day of each goal, how it ends, how much people
//! differ from one another and from themselves the day before, and how often they are asked. STOCK [FROM] [DAYS], N islands.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
use std::collections::HashMap;

const WHY: usize = 8;
#[derive(Clone)]
struct One { ticks: [f64; GOALS], thought: f64, n: f64 }
impl Default for One { fn default() -> Self { One { ticks: [0.0; GOALS], thought: 0.0, n: 0.0 } } }
struct All { began: [f64; GOALS], ended: [[f64; WHY]; GOALS], days: Vec<HashMap<i32, One>>, orders: f64 }

fn apart(a: &One, b: &One) -> f64 {
    let (p, q) = (a.ticks.iter().sum::<f64>().max(1.0), b.ticks.iter().sum::<f64>().max(1.0));
    0.5 * (0..GOALS).map(|g| (a.ticks[g] / p - b.ticks[g] / q).abs()).sum::<f64>()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let get = |k: usize, or: i32| args.get(k).map_or(or, |v| v.parse().unwrap());
    let (from, days, n) = (get(1, 4 * DAY), get(2, 3), std::env::var("N").map_or(8, |v| v.parse::<u64>().unwrap()));
    let runs: Vec<All> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 100, parts: EVERY_PART };
        let mut p = Population::new(set, 97_000 + seed, all.clone(), Customs { frozen: true, mind: isosim_engine::brain::WHOLE, ..Customs::default() });
        let mut o = All { began: [0.0; GOALS], ended: [[0.0; WHY]; GOALS], days: vec![HashMap::new(); days as usize], orders: 0.0 };
        while p.world.tick < from { p.tick(); }
        while p.world.tick < from + days * DAY {
            let before: Vec<(u8, i32)> = p.world.agents.goal.iter().copied().zip(p.world.agents.goal_since.iter().copied()).collect();
            let day = ((p.world.tick - from) / DAY) as usize;
            p.tick();
            let a = &p.world.agents;
            for i in 0..a.len() {
                if a.energy[i] <= 0.0 || a.age[i] < ADULT || i >= before.len() { continue }
                let one = o.days[day].entry(a.uid[i]).or_default();
                one.n += 1.0;
                one.thought += p.thought[i] as u8 as f64;
                if a.asleep[i] <= 0 { one.ticks[a.goal[i] as usize] += 1.0; }
                if (a.goal[i], a.goal_since[i]) != before[i] {
                    o.began[a.goal[i] as usize] += 1.0;
                    o.ended[before[i].0 as usize][a.goal_why[i] as usize % WHY] += 1.0;
                }
            }
        }
        o
    }).collect();
    let mut lives: Vec<(&One, usize, usize, i32)> = vec![];
    for (k, r) in runs.iter().enumerate() { for (d, m) in r.days.iter().enumerate() { for (u, one) in m { if one.n > 0.9 * DAY as f64 { lives.push((one, k, d, *u)); } } } }
    let person_days = lives.iter().map(|l| l.0.n).sum::<f64>() / DAY as f64;
    let awake: f64 = lives.iter().map(|l| l.0.ticks.iter().sum::<f64>()).sum();
    println!("{person_days:.0} days of grown people, asked {:.0} times a day", lives.iter().map(|l| l.0.thought).sum::<f64>() / person_days);
    let (mut same, mut self_, mut n1, mut n2) = (0.0, 0.0, 0.0, 0.0);
    for (x, a) in lives.iter().enumerate() { for b in lives[x + 1..].iter().filter(|b| b.1 == a.1) {
        if b.2 == a.2 { same += apart(a.0, b.0); n1 += 1.0; } else if b.3 == a.3 && a.2.abs_diff(b.2) == 1 { self_ += apart(a.0, b.0); n2 += 1.0; }
    } }
    println!("two people on the same day spend {:.0}% of their time otherwise, one person from day to day {:.0}%", 100.0 * same / n1, 100.0 * self_ / n2);
    println!("{:20} {:>8} {:>8} {:>8}  how it ends, %: done stuck startled need hour called restless", "", "% awake", "a day", "do it");
    for g in 0..GOALS {
        let (began, ends): (f64, [f64; WHY]) = (runs.iter().map(|r| r.began[g]).sum(), std::array::from_fn(|w| runs.iter().map(|r| r.ended[g][w]).sum()));
        let all: f64 = ends.iter().sum::<f64>().max(1.0);
        let doers = lives.iter().filter(|l| l.0.ticks[g] > 0.0).count() as f64 / lives.len() as f64;
        println!("{:20} {:8.1} {:8.2} {:7.0}%  {}", GOAL_KINDS[g].0, 100.0 * lives.iter().map(|l| l.0.ticks[g]).sum::<f64>() / awake, began / person_days, 100.0 * doers, ends[..7].iter().map(|v| format!("{:4.0}", 100.0 * v / all)).collect::<String>());
    }
    let _ = runs.iter().map(|r| r.orders).sum::<f64>();
}
