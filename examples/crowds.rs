//! crowds: how many are in one building, or at one piece of work, at the same time. STOCK [DAYS], N islands of SIZE with PEOPLE.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
use std::collections::HashMap;

/// What somebody uses, by what it does and where: a kind of thing and its tile.
const KINDS: [&str; 17] = ["in a windbreak", "in a hut", "in a house", "in a store", "asleep outdoors", "on a field bed", "tending a wild plant", "picking a wild plant", "eating from the ground",
    "cutting trees", "cutting stone", "mining ore", "building a home", "raising a wall", "at the water", "on a fire's tile", "on one tile, awake"];
const TOP: usize = 16;

fn thing(w: &World, i: usize) -> Option<(usize, usize)> {
    let a = &w.agents;
    let t = w.tile(i);
    let bed = w.tiles.tilled[t] > 0.1;
    Some(match a.last_action[i] {
        FARM if bed => (5, t),
        FARM => (6, t),
        EAT | TAKE if w.home_on(t).is_some() => return None,
        EAT | TAKE if w.tiles.plant_at[t] >= 0 => (if bed { 5 } else { 7 }, t),
        EAT | TAKE => (8, t),
        HEW => match w.ware_of(i) {
            Some(isosim_engine::world::mines::Ware::Stone) => (10, t),
            Some(isosim_engine::world::mines::Ware::Ore) => (11, t),
            _ => (9, t),
        },
        BUILD => (12, t),
        LAY => (13, usize::try_from(a.goal_at[i]).unwrap_or(t)),
        DRINK_UP => (14, t),
        _ => return None,
    })
}

#[derive(Clone)]
struct Sums { n: Vec<[f64; TOP + 1]>, worst: Vec<(usize, u64, i32, usize)>, alive: Vec<f64>, close: f64, awake: f64, dead: [f64; 10], young: f64, small_starved: f64, days: f64, home: f64, huts: f64, grown: f64, kids: f64, did: HashMap<u8, f64>, heads: f64, why: HashMap<(u8, u8, bool, bool), f64>, still: f64, still_close: f64, wades: f64, heaps: f64, homes: f64 }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let days: i32 = args.get(1).map_or(6, |v| v.parse().unwrap());
    let get = |k: &str, or: usize| std::env::var(k).map_or(or, |v| v.parse().unwrap());
    let (n, size, people, from) = (get("N", 8) as u64, get("SIZE", 128), get("PEOPLE", 182), get("FROM", 1) as i32);
    let runs: Vec<Sums> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: size, h: size, founders: people, parts: EVERY_PART };
        let mut p = Population::new(set, 7 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut s = Sums { n: vec![[0.0; TOP + 1]; KINDS.len()], worst: vec![(0, 0, 0, 0); KINDS.len()], alive: vec![], close: 0.0, awake: 0.0, dead: [0.0; 10], young: 0.0, small_starved: 0.0, days: 0.0, home: 0.0, huts: 0.0, grown: 0.0, kids: 0.0, did: HashMap::new(), heads: 0.0, why: HashMap::new(), still: 0.0, still_close: 0.0, wades: 0.0, heaps: 0.0, homes: 0.0 };
        let mut gone = std::collections::HashSet::new();
        for tick in 0..days * DAY {
            p.tick();
            let w = &p.world;
            let a = &w.agents;
            if tick % DAY == 0 { s.alive.push(w.alive() as f64); }
            for i in 0..a.len() {
                if a.energy[i] <= 0.0 && a.died[i] != LIVING && gone.insert(a.uid[i]) {
                    s.dead[a.died[i] as usize] += 1.0;
                    if a.age[i] < ADULT { s.young += 1.0; if a.died[i] == STARVED { s.small_starved += 1.0; } }
                }
                if a.energy[i] > 0.0 && a.asleep[i] <= 0 { *s.did.entry(a.last_action[i]).or_default() += 1.0; }
            }
            s.heads += w.alive() as f64;
            if tick % 5 != 0 || tick < from * DAY { continue; }
            s.days += 1.0;
            let small = |i: usize| a.age[i] < 6 * LIFE_YEAR && std::env::var("SMALL").is_err();
            let mut there: HashMap<(usize, usize), usize> = HashMap::new();
            let live: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && !a.carried[i]).collect();
            for &i in &live {
                let t = w.tile(i);
                let mut add = |k: usize, t: usize| if !small(i) { *there.entry((k, t)).or_default() += 1 };
                if let Some(h) = w.home_on(t) {
                    add(if w.homes.village[h] >= 0 { 3 } else { isosim_engine::world::squares::home_kind(w.homes.strength[h]) }, t);
                } else if a.asleep[i] > 0 { add(4, t); }
                if a.asleep[i] <= 0 {
                    if let Some((k, t)) = thing(w, i) { add(k, t); }
                    if w.tiles.fire[t] > 0 && w.home_on(t).is_none() { add(15, t); }
                    if w.home_on(t).is_none() { add(16, t); }
                    s.awake += 1.0;
                    s.wades += (a.moved[i] <= 0.0 && w.swims(t)) as u8 as f64;
                }
                if a.age[i] >= ADULT { s.grown += 1.0; } else { s.kids += 1.0; }
                s.home += usize::try_from(a.home[i]).is_ok_and(|t| w.roof(t) > 0.0) as u8 as f64;
            }
            s.heaps += w.heaps.len() as f64;
            s.homes += w.homes.strength.iter().filter(|&&s| s > 0.0).count() as f64;
            s.huts += w.homes.strength.iter().filter(|&&s| s >= HUT).count() as f64;
            for &i in &live {
                if a.asleep[i] > 0 || w.home_on(w.tile(i)).is_some() { continue; }
                let mut near = false;
                w.crowd.each(a.x[i], a.y[i], 0.3, |j| near |= j != i && a.energy[j] > 0.0 && !a.carried[j] && w.home_on(w.tile(j)).is_none() && w.apart2(i, j) < (0.7 * (w.girth(i) + w.girth(j))).powi(2));
                s.close += near as u8 as f64;
                if a.moved[i] <= 0.0 { s.still += 1.0; s.still_close += near as u8 as f64; if near { *s.why.entry((a.goal[i], a.last_action[i], a.spot[i] >= 0, w.swims(w.tile(i)))).or_default() += 1.0; } }
            }
            for (&(k, t), &c) in &there {
                s.n[k][c.min(TOP)] += 1.0;
                if c > s.worst[k].0 { s.worst[k] = (c, 7 + seed, tick, t); }
            }
        }
        s.alive.push(p.world.alive() as f64);
        s
    }).collect();
    println!("without children below six{}", if std::env::var("SMALL").is_ok() { ", no: with them" } else { "" });
    println!("{:24}{:>9}{:>7}{:>7} | share of the people who are there with so many", "", "people", "mean", "most");
    println!("{:24}{:>9}{:>7}{:>7} | {:>5}{:>5}{:>5}{:>5}{:>5}{:>5}{:>5}{:>5}{:>5}  worst: seed tick tile", "", "at once", "", "", "1", "2", "3", "4", "5", "6", "7-9", "10-15", "16+");
    for (k, name) in KINDS.iter().enumerate() {
        let c: Vec<f64> = (0..=TOP).map(|j| runs.iter().map(|r| r.n[k][j]).sum::<f64>()).collect();
        let heads: f64 = (1..=TOP).map(|j| j as f64 * c[j]).sum();
        let (looks, places): (f64, f64) = (runs.iter().map(|r| r.days).sum(), c[1..].iter().sum());
        let worst = runs.iter().map(|r| r.worst[k]).max().unwrap();
        print!("{name:24}{:>9.2}{:>7.2}{:>7} |", heads / looks, heads / f64::max(places, 1.0), worst.0);
        for group in [1..=1, 2..=2, 3..=3, 4..=4, 5..=5, 6..=6, 7..=9, 10..=15, 16..=16] {
            print!("{:>5.0}", 100.0 * group.map(|j| j as f64 * c[j]).sum::<f64>() / heads.max(1.0));
        }
        println!("  {} {} {}", worst.1, worst.2, worst.3);
    }
    let sum = |f: &dyn Fn(&Sums) -> f64| runs.iter().map(f).sum::<f64>() / n as f64;
    println!("standing inside of somebody (a third of a body or more), awake outdoors, of all awake: {:.1}%; of those who stand still {:.1}%", 100.0 * sum(&|r| r.close) / sum(&|r| r.awake), 100.0 * sum(&|r| r.still_close) / sum(&|r| r.still));
    if std::env::var("WHY").is_ok() {
        let mut all: HashMap<(u8, u8, bool, bool), f64> = HashMap::new();
        for r in &runs { for (k, v) in &r.why { *all.entry(*k).or_default() += v; } }
        let total: f64 = all.values().sum();
        let mut all: Vec<_> = all.into_iter().collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        for ((goal, act, spot, swims), v) in all.into_iter().take(16) { println!("  {:.1}% {} act {act} place {spot} in water {swims}", 100.0 * v / total, GOAL_KINDS[goal as usize].0); }
    }
    print!("alive by day:");
    for d in 0..runs[0].alive.len() {
        let v: Vec<f64> = runs.iter().map(|r| r.alive[d]).collect();
        let m = v.iter().sum::<f64>() / n as f64;
        print!(" {m:.0}({:.0})", (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n * (n - 1).max(1)) as f64).sqrt());
    }
    let per = sum(&|r| r.heads) / DAY as f64 / 100.0;
    println!("\ndeaths per 100 people and day: starved {:.2}, old {:.2}, thirst {:.2}, cold {:.2}, animals {:.2}, ill {:.2}, poison {:.2}, fights {:.2}, burnt {:.2}; children {:.2}, of these starved {:.2}",
        sum(&|r| r.dead[1]) / per, sum(&|r| r.dead[2]) / per, sum(&|r| r.dead[3]) / per, sum(&|r| r.dead[4]) / per, sum(&|r| r.dead[5]) / per, sum(&|r| r.dead[6]) / per, sum(&|r| r.dead[7]) / per, sum(&|r| r.dead[8]) / per, sum(&|r| r.dead[9]) / per, sum(&|r| r.young) / per, sum(&|r| r.small_starved) / per);
    println!("standing still in the water, of all awake: {:.2}%; heaps of wood, stone and ore: {:.0}; homes of all kinds {:.1}", 100.0 * sum(&|r| r.wades) / sum(&|r| r.awake), sum(&|r| r.heaps) / sum(&|r| r.days), sum(&|r| r.homes) / sum(&|r| r.days));
    let live = sum(&|r| r.grown) + sum(&|r| r.kids);
    println!("with a home {:.1}%, huts and houses {:.1}, people for each {:.1}", 100.0 * sum(&|r| r.home) / live, sum(&|r| r.huts) / sum(&|r| r.days), live / sum(&|r| r.huts).max(1.0));
    let did = |a: u8| 100.0 * sum(&|r| *r.did.get(&a).unwrap_or(&0.0)) / sum(&|r| r.heads);
    println!("of 100 ticks of life: farm {:.2}, eat {:.2}, take {:.2}, build {:.2}, hew {:.2}, make {:.2}, lay {:.2}, drink {:.2}, fire {:.2}, walk {:.1}, rest {:.1}", did(FARM), did(EAT), did(TAKE), did(BUILD), did(HEW), did(MAKE), did(LAY), did(DRINK_UP), did(KINDLE), (1..=8).map(did).sum::<f64>(), did(REST));
}
