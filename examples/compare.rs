//! compare: how people live by land and by the hour. STOCK [PARTS off by name, comma separated, or -] [MIND off], N islands, DAYS.
use isosim_engine::brain::{FACULTIES, WHOLE}; use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
const K: usize = 18;
const NAMES: [&str; K] = ["alive", "alive+-", "huts", "under roof", "blocks held", "how", "turned/100/day", "own hold", "posts", "posts/head/day", "torn/day", "on others' land", "struck/head/day", "struck there", "asleep in dark", "far at nightfall", "awake out in dark", "starved/100/day"];
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let all = stock::load(args[0].as_ref()).unwrap();
    let off = args.get(1).cloned().unwrap_or("-".into()); let has = |n: &str| off.split(',').any(|o| o == n);
    let parts = (0..PARTS.len()).filter(|&k| !has(PARTS[k])).fold(0u32, |a, k| a | 1 << k); let mind = WHOLE & !FACULTIES.iter().enumerate().fold(0, |a, (k, n)| a | (has(n) as u32) << k);
    let get = |k: &str, or: i32| std::env::var(k).map_or(or, |v| v.parse().unwrap()); let (n, days) = (get("N", 16) as u64, get("DAYS", 10));
    let runs: Vec<[f64; K]> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 100, parts };
        let mut p = Population::new(set, 73_000 + seed, all.clone(), Customs { frozen: true, mind, ..Customs::default() });
        let mut was: Vec<i32> = vec![-1; p.world.holds.0.len()]; let mut s = [0.0; K]; let (mut heads, mut looks, mut grown_t, mut dark, mut dusk, mut deaths) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0); let mut died: std::collections::HashSet<i32> = Default::default();
        for t in 0..days * DAY { p.tick(); let w = &p.world; let a = &w.agents;
            for i in 0..a.len() { if a.energy[i] <= 0.0 && a.died[i] == STARVED && died.insert(a.uid[i]) { deaths += 1.0 } }
            if t < 3 * DAY { continue }
            for e in &w.events { use isosim_engine::world::Kind::*; let there = || w.agents.uid.iter().position(|&u| u == e.who).is_some_and(|i| w.holds_at(w.tile(i)).iter().any(|h| h.how >= 0.3 && h.family != w.household_of(i))); match e.kind { Posted => s[9] += 1.0, Unposted => s[10] += 1.0, Struck => { s[12] += 1.0; s[13] += there() as u8 as f64; } _ => {} } }
            let alive = a.energy.iter().filter(|&&e| e > 0.0).count() as f64; heads += alive; let light = w.light(); let hour = w.tick % DAY; let was_light = hour == (DAYLIGHT * DAY as f64) as i32;
            if t % 20 == 0 || was_light { for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT) {
                if t % 20 == 0 { grown_t += 1.0; let here = w.tile(i); s[7] += w.own_hold(i, here) as f64; s[11] += w.holds_at(here).iter().any(|h| h.how >= 0.3 && h.family != w.household_of(i)) as u8 as f64; s[3] += usize::try_from(a.home[i]).is_ok_and(|t| w.roof(t) >= HUT) as u8 as f64;
                    if light < 0.05 { dark += 1.0; s[14] += (a.asleep[i] > 0) as u8 as f64; s[16] += (a.asleep[i] <= 0 && w.roof(here) <= 0.0) as u8 as f64; } }
                if was_light { dusk += 1.0; let far = usize::try_from(a.home[i]).map_or(f64::MAX, |h| { let (x, y) = w.map.grid.centre(h); (x - a.x[i]).hypot(y - a.y[i]) }); s[15] += (far > 6.0) as u8 as f64; } } }
            if t % 20 == 0 { looks += 1.0; s[2] += w.homes.strength.iter().filter(|&&s| s >= HUT).count() as f64; s[8] += w.posts.iter().filter(|p| p.family >= 0).count() as f64;
                for (b, h) in w.holds.0.iter().enumerate() { let top = h.iter().max_by(|a, b| a.how.total_cmp(&b.how)).unwrap(); let now = if top.how >= 0.3 { s[4] += 1.0; s[5] += top.how as f64; top.family } else { -1 }; if now != was[b] { if now >= 0 && was[b] >= 0 { s[6] += 1.0 } was[b] = now; } } } }
        let d = (days - 3) as f64; let per = heads / DAY as f64; s[5] /= s[4].max(1.0); s[4] /= looks; s[6] *= 100.0 / d / s[4].max(1.0); s[2] /= looks; s[8] /= looks; for k in [3, 7, 11] { s[k] /= grown_t; } s[9] /= per; s[13] /= s[12].max(1.0); s[12] /= per; s[10] /= d; s[14] /= f64::max(dark, 1.0); s[16] /= f64::max(dark, 1.0); s[15] /= f64::max(dusk, 1.0); s[17] = 100.0 * deaths / per; s[0] = p.world.alive() as f64; s }).collect();
    let mean = |k: usize| runs.iter().map(|r| r[k]).sum::<f64>() / n as f64; let sd = (runs.iter().map(|r| (r[0] - mean(0)).powi(2)).sum::<f64>()).sqrt() / n as f64;
    print!("{}", args[0].rsplit('/').nth(1).unwrap_or("")); for k in 0..K { print!(" | {} {:.*}", NAMES[k], if mean(k) > 20.0 { 0 } else if mean(k) > 2.0 { 1 } else { 2 }, if k == 1 { sd } else { mean(k) }); } println!();
}
