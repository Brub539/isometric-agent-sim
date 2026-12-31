//! family: the last day and a half of some children who starve, hour by hour, beside what their parents do. STOCK SEED FROM DAYS HOWMANY
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use std::collections::BTreeMap;
const ACTS: [&str; 24] = ["rest", "walk", "eat", "drink", "take", "give", "hit", "make", "fire", "farm", "build", "child", "store", "hunt", "break", "sleep", "hew", "pour", "layby", "?", "?", "?", "?", "?"];
fn name(a: u8) -> &'static str { match a { 0 => "rest", 1..=8 => "walk", x if x == EAT => "eat", 10 => "drink", x if x == TAKE => "take", x if x == GIVE => "GIVE", x if x == HIT => "hit", x if x == MAKE => "make", x if x == KINDLE => "fire", x if x == FARM => "farm", x if x == BUILD => "build", x if x == WOO => "court", 19 => "store", x if x == HUNT => "hunt", x if x == BREAK => "break", x if x == SLEEP => "sleep", x if x == HEW => "hew", _ => "other" } }
fn main() {
    let _ = ACTS;
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (seed, from, days, many): (u64, i32, i32, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let begin = || {
        let set = Settings { w: 128, h: 128, founders: 182, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, seed, stock::load(a[0].as_ref()).unwrap(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        for _ in 0..from { p.tick(); }
        p
    };
    let mut p = begin();
    let mut dead: Vec<(i32, i32, i32, i32, i32)> = vec![]; // uid, tick, mother, father, age
    for _ in 0..days * DAY { p.tick(); let g = &p.world.agents; for i in 0..g.len() { if g.died[i] == STARVED && g.age[i] > NURSING + 100 && g.age[i] < 9 * LIFE_YEAR && p.world.tick > from + DAY { dead.push((g.uid[i], p.world.tick, g.mother[i], g.father[i], g.age[i])); } } }
    println!("{} children between 4 and 9 starved", dead.len());
    let step = (dead.len() / many).max(1);
    let pick: Vec<_> = dead.into_iter().step_by(step).take(many).collect();
    let mut p = begin();
    let mut out: Vec<Vec<String>> = vec![vec![]; many];
    let mut mix: Vec<[BTreeMap<&str, u32>; 3]> = vec![Default::default(); many];
    let mut sums = vec![[0.0f64; 8]; many];
    for _ in 0..days * DAY {
        p.tick();
        let w = &p.world; let g = &w.agents;
        for (k, &(uid, end, mo, fa, _)) in pick.iter().enumerate() {
            if w.tick < end - DAY * 5 / 4 || w.tick > end { continue }
            let row = |u: i32| (0..g.len()).find(|&i| g.uid[i] == u && g.energy[i] > 0.0);
            let Some(i) = row(uid) else { continue };
            *mix[k][0].entry(name(g.last_action[i])).or_default() += 1;
            sums[k][0] += 1.0;
            for (n, who) in [(1, mo), (2, fa)] { if let Some(j) = row(who) { *mix[k][n].entry(name(g.last_action[j])).or_default() += 1; let far = (g.x[j] - g.x[i]).hypot(g.y[j] - g.y[i]); sums[k][n] += far; sums[k][n + 2] += g.energy[j] / g.cap[j]; sums[k][n + 4] += (g.held[j] > 0.0) as u8 as f64; } }
            if w.tick % 34 == 0 {
                let t = w.tile(i); let (x, y) = w.map.grid.place(t);
                let mut best = (0.0, 0); for dy in -6i32..=6 { for dx in -6i32..=6 { if let Some(n) = w.map.grid.tile(x + dx, y + dy) { let f = w.tiles.plant_at[n]; if f >= 0 && w.leaves(f as usize) > best.0 { best = (w.leaves(f as usize), dx.abs().max(dy.abs())); } } } }
                let show = |m: &BTreeMap<&str, u32>| { let mut v: Vec<_> = m.iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(*x.1)); v.iter().take(3).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(" ") };
                let s = sums[k]; let h = 6.0 + 24.0 * (w.tick % DAY) as f64 / DAY as f64;
                let here = w.tiles.plant_at[t]; let here = if here >= 0 { w.leaves(here as usize) } else { 0.0 };
                out[k].push(format!("{:02.0}:{:02.0} child {:3.0}% full ({}) plant here {here:.2} best within 6: {:.2} at {} | mother {} | father {}", (h % 24.0).floor(), (h * 60.0) % 60.0, 100.0 * (g.energy[i] + g.broth[i]) / g.cap[i], show(&mix[k][0]), best.0, best.1,
                    if row(mo).is_some() { format!("{:.0} tiles off, {:.0}% full, holds food {:.0}% ({})", s[1] / s[0], 100.0 * s[3] / s[0], 100.0 * s[5] / s[0], show(&mix[k][1])) } else { "dead".into() },
                    if row(fa).is_some() { format!("{:.0} tiles off, {:.0}% full, holds {:.0}% ({})", s[2] / s[0], 100.0 * s[4] / s[0], 100.0 * s[6] / s[0], show(&mix[k][2])) } else { "dead".into() }));
                mix[k] = Default::default(); sums[k] = [0.0; 8];
            }
        }
    }
    for (k, c) in pick.iter().enumerate() { println!("\n== child {} starved aged {:.1} at tick {} (row now unknown)", c.0, c.4 as f64 / LIFE_YEAR as f64, c.1); out[k].iter().for_each(|l| println!("{l}")); }
}
