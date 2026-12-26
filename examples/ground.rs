// Do groups keep to land of their own? Who meets, who strikes whom where, and who leaves afterwards.
// ground STOCK YEARS   env N, SIZE, OFF. Everything is measured by lines (families) and by who knows whom (groups).
use isosim_engine::brain::{genome::Mutation, WHOLE}; use isosim_engine::evolution::{groups::*, population::*, stock}; use isosim_engine::settings::*; use isosim_engine::world::Kind; use rayon::prelude::*;
const M: usize = 40;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let env = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (years, n, size) = (a[2].parse::<i32>().unwrap(), env("N", 12), env("SIZE", 96));
    let off: u32 = std::env::var("OFF").unwrap_or_default().split(',').filter(|n| !n.is_empty()).map(|n| 1 << PARTS.iter().position(|p| *p == n).unwrap()).sum();
    let m = Mutation { odds: 0.004, size: 0.3 };
    let founders = stock::varied(&stock::load(std::path::Path::new(&a[1])).unwrap()[0].brain[..], 64, m, 1);
    let rows: Vec<[f64; M]> = (0..n).into_par_iter().map(|k| {
        let set = Settings { w: size, h: size, founders: size * size / 90, parts: ((1 << PARTS.len()) - 1) & !off };
        let mut p = Population::new(set, 1 + k as u64, founders.clone(), Customs { mind: WHOLE, mutation: m, ..Customs::default() });
        let mut r = [0.0; M];
        // bouts: victim uid, striker uid, x, y, when, kin?, ground of the victim (1 own, -1 of others, 0 nobody's)
        let mut bouts: Vec<(i32, i32, f64, f64, i32, bool, i32)> = vec![];
        let mut calm: Vec<(i32, i32, f64, f64, i32, bool, i32)> = vec![];
        let mut held: Vec<i32> = vec![]; let mut of: Vec<i32> = vec![];
        for t in 0..years * YEAR {
            p.tick();
            if t < YEAR { continue }
            let w = &p.world; let g = &w.agents;
            if t % 40 == 0 || of.is_empty() { of = groups(w); held = land(w, &of);
                // land: held, shared, trodden
                r[0] += held.iter().filter(|&&h| h >= 0).count() as f64; r[1] += held.iter().filter(|&&h| h == -2).count() as f64;
                let mut size = std::collections::HashMap::new(); of.iter().filter(|&&g| g >= 0).for_each(|&g| *size.entry(g).or_insert(0.0) += 1.0);
                r[2] += size.values().filter(|&&s| s >= 5.0).count() as f64; r[3] += 1.0; r[4] += w.alive() as f64;
                r[5] += size.values().copied().fold(0.0, f64::max) / w.alive().max(1) as f64;
                let mut lines = std::collections::HashMap::new(); (0..g.len()).filter(|&i| g.energy[i] > 0.0).for_each(|i| *lines.entry(g.line[i]).or_insert(0.0) += 1.0);
                r[6] += lines.values().copied().fold(0.0, f64::max) / w.alive().max(1) as f64;
                // land held for each group of 5 and more
                for (&grp, &s) in &size { if s >= 5.0 { r[7] += held.iter().filter(|&&h| h == grp).count() as f64; r[8] += s; } }
            }
            if of.len() < g.len() { of = groups(w) }
            let ground = |i: usize, grp: i32| { let h = held[w.block_of(w.tile(i))]; if h == grp { 1 } else if h >= 0 { -1 } else { 0 } };
            let row = |u: i32| (0..g.len()).find(|&i| g.uid[i] == u && (g.energy[i] > 0.0 || g.died[i] != LIVING));
            if t % 8 == 0 {
                for i in (0..g.len()).filter(|&i| g.energy[i] > 0.0 && g.age[i] >= ADULT) {
                    r[9] += 1.0;
                    let mine = ground(i, of[i]);
                    r[(10 + mine) as usize + 1] += 1.0; // 10 others' 11 nobody's 12 own
                    let (mut stranger, mut close, mut near_kin) = (false, false, false);
                    w.each_near(i, 8.0, |j| if g.age[j] >= ADULT { let d2 = w.apart2(i, j); let known = w.knows(i, j) >= KNOWN;
                        if !known { stranger = true; if d2 < 9.0 { close = true; if t % 40 == 0 && g.uid[i] < g.uid[j] { calm.push((g.uid[i], g.uid[j], g.x[i], g.y[i], t, known, mine)); } } } else if d2 < 9.0 { near_kin = true } });
                    r[13] += stranger as u8 as f64; r[14] += close as u8 as f64; r[15] += near_kin as u8 as f64;
                    if close { r[(17 + mine) as usize] += 1.0; } // 16 17 18: a stranger within 3 tiles, by ground of i
                }
            }
            for e in w.events.iter().filter(|e| e.kind == Kind::Struck || e.kind == Kind::Pierced && e.whom >= 0) {
                let (Some(i), Some(j)) = (row(e.who), row(e.whom)) else { continue };
                if i >= of.len() || j >= of.len() { continue }
                let known = w.knows(i, j) >= KNOWN * AFTER_BLOWS; // the blow itself has just halved it
                r[19] += known as u8 as f64; r[20] += !known as u8 as f64;
                if g.line[i] == g.line[j] { r[21] += 1.0 }
                if !known { r[(23 + ground(i, of[i])) as usize] += 1.0; } // 22 23 24 blows at strangers by ground of the striker
                if g.died[j] == FOUGHT { r[25] += known as u8 as f64; r[26] += !known as u8 as f64; }
                if !bouts.iter().any(|b| (b.0 == e.who && b.1 == e.whom || b.0 == e.whom && b.1 == e.who) && t - b.4 < 100) { bouts.push((e.whom, e.who, g.x[j], g.y[j], t, known, ground(j, of[j]))); }
            }
            for i in 0..g.len() { if g.died[i] != LIVING { r[27] += 1.0; r[28] += (g.died[i] == FOUGHT) as u8 as f64; } }
            // 80 ticks later: how far are the two from where it was?
            for (list, at) in [(&mut bouts, 29), (&mut calm, 34)] { list.retain(|b| { if t - b.4 < 80 { return true }
                let far = |u: i32| row(u).filter(|&i| g.energy[i] > 0.0).map(|i| (g.x[i] - b.2).hypot(g.y[i] - b.3));
                if !b.5 { if let (Some(v), Some(s)) = (far(b.0), far(b.1)) { r[at] += 1.0; r[at + 1] += v; r[at + 2] += s; r[at + 3] += (v > 8.0 && s <= 8.0) as u8 as f64; r[at + 4] += (s > 8.0 && v <= 8.0) as u8 as f64; } }
                false }); }
        }
        r
    }).collect();
    let s: Vec<f64> = (0..M).map(|k| rows.iter().map(|r| r[k]).sum()).collect();
    let q = |a: f64, b: f64| a / b.max(1e-9);
    let grown = s[9] * 8.0 / DAY as f64;
    println!("people {:.0}, groups of 5+ {:.1}, largest group {:.0}%, leading family {:.0}%", q(s[4], s[3]), q(s[2], s[3]), 100.0 * q(s[5], s[3]), 100.0 * q(s[6], s[3]));
    println!("blocks held {:.0}, shared {:.0}; {:.2} held for each member of a group", q(s[0], s[3]), q(s[1], s[3]), q(s[7], s[8]));
    println!("time of grown-ups on own ground {:.0}%, nobody's {:.0}%, others' {:.1}%", 100.0 * q(s[12], s[9]), 100.0 * q(s[11], s[9]), 100.0 * q(s[10], s[9]));
    println!("a stranger in 8 tiles {:.1}% of the time, in 3 tiles {:.1}%; somebody known in 3 tiles {:.0}%", 100.0 * q(s[13], s[9]), 100.0 * q(s[14], s[9]), 100.0 * q(s[15], s[9]));
    println!("blows per grown person-day: at known {:.3}, at strangers {:.3} (of the same family line {:.0}%); per 100 ticks beside one: known {:.2}, strangers {:.2}", q(s[19], grown), q(s[20], grown), 100.0 * q(s[21], s[19] + s[20]), 100.0 * q(s[19], s[15] * 8.0), 100.0 * q(s[20], s[14] * 8.0));
    println!("blows at strangers per 100 ticks beside one, on others' ground {:.2}, nobody's {:.2}, own {:.2}", 100.0 * q(s[22], s[16] * 8.0), 100.0 * q(s[23], s[17] * 8.0), 100.0 * q(s[24], s[18] * 8.0));
    println!("deaths {:.0}, by people {:.0}% (known {:.0}, strangers {:.0})", s[27], 100.0 * q(s[28], s[27]), s[25], s[26]);
    println!("80 ticks after a first blow between strangers ({:.0}): struck {:.1} tiles off, striker {:.1}; only the struck left {:.0}%, only the striker {:.0}%", s[29], q(s[30], s[29]), q(s[31], s[29]), 100.0 * q(s[32], s[29]), 100.0 * q(s[33], s[29]));
    println!("80 ticks after strangers just met ({:.0}): one {:.1} tiles off, other {:.1}; only one left {:.0}%, only the other {:.0}%", s[34], q(s[35], s[34]), q(s[36], s[34]), 100.0 * q(s[37], s[34]), 100.0 * q(s[38], s[34]));
}
