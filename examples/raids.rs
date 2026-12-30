//! raids STOCK...: how often homes are raided and people robbed by night and by day, what the household does after a blow on its door, and
//! whether the robbed go after the robber and get the food back. N islands, YEARS years, frozen brains.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::world::Kind;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
type Sums = BTreeMap<String, (f64, f64)>;
fn add(s: &mut Sums, k: impl Into<String>, a: bool, b: f64) { let e = s.entry(k.into()).or_default(); e.0 += a as u8 as f64; e.1 += b; }
/// Someone in the household from the first blow on, and what it has done since.
struct Watch { uid: i32, home: i32, by: i32, from: i32, inside: bool, slept: bool, night: bool, far: f64, woke: bool, struck: bool, barred: bool, left: bool, near: f64, ran: bool }
struct Robbed { uid: i32, by: i32, from: i32, night: bool, slept: bool, far: f64, gap: [f64; 3], struck: bool, back: bool, kin: bool, other: f64, food: f64 }
fn main() {
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (n, size, years) = (get("N", 16), 64, get("YEARS", 3) as i32);
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Sums> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 545_000 + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let (mut s, mut watch, mut robbed) = (Sums::new(), Vec::<Watch>::new(), Vec::<Robbed>::new());
            let mut last: HashMap<u32, i32> = HashMap::new();
            for _ in 0..years * YEAR {
                p.think();
                let was: HashMap<i32, (bool, i32, bool, f64)> = { let w = &p.world; let a = &w.agents; (0..a.len()).filter(|&i| a.energy[i] > 0.0).map(|i| (a.uid[i], (a.asleep[i] > 0, w.tile(i) as i32, w.roof(w.tile(i)) > 0.0, a.held[i]))).collect() };
                p.act();
                let w = &p.world; let a = &w.agents;
                if w.alive() == 0 { break; }
                let night = (w.tick - 1) % DAY >= (DAYLIGHT * DAY as f64) as i32;
                let time = if night { "night" } else { "day" };
                let row: HashMap<i32, usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0).map(|i| (a.uid[i], i)).collect();
                let gap = |i: usize, j: usize| (a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]);
                add(&mut s, format!("~{time}: people-years"), false, w.alive() as f64 / YEAR as f64);
                let awake = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.asleep[i] <= 0).count() as f64 / YEAR as f64;
                add(&mut s, format!("~{time}: waking people-years"), false, awake);
                for e in &w.events {
                    if matches!(e.kind, Kind::Struck | Kind::Raided) { if let Some(&r) = row.get(&e.who) {
                        // who of those asleep within 10 tiles, struck by nobody and in no raided home, is awake right after
                        for i in 0..a.len() { if a.energy[i] > 0.0 && a.harmed[i] < 0 && gap(i, r) < 10.0 && was.get(&a.uid[i]).is_some_and(|x| x.0) && w.tile(i) as u32 != e.tile { add(&mut s, format!("{time}: sleepers within 10 tiles of a blow who wake in that tick, share"), a.asleep[i] <= 0, 1.0); } } } }
                    match e.kind {
                        Kind::Raided => {
                            let fresh = last.insert(e.tile, w.tick).is_none_or(|t| w.tick - t > 60);
                            if !fresh { continue; }
                            add(&mut s, format!("~{time}: raids on homes"), true, 0.0);
                            let Some(&r) = row.get(&e.who) else { continue };
                            let mut any = false;
                            for i in 0..a.len() { if a.energy[i] > 0.0 && a.age[i] >= ADULT && a.home[i] == e.tile as i32 && a.uid[i] != e.who {
                                let (slept, t, _, _) = was.get(&a.uid[i]).copied().unwrap_or((false, -1, false, 0.0)); let inside = t == e.tile as i32; any |= inside;
                                watch.push(Watch { uid: a.uid[i], home: e.tile as i32, by: a.uid[r], from: w.tick, inside, slept, night, far: gap(i, r), woke: false, struck: false, barred: false, left: false, near: gap(i, r), ran: false }); } }
                            add(&mut s, format!("{time}: somebody grown of the household is in, share of raids"), any, 1.0);
                        }
                        Kind::BrokenIn => add(&mut s, format!("~{time}: doors broken in"), true, 0.0),
                        Kind::Stole => add(&mut s, format!("~{time}: takes from a store"), true, 0.0),
                        Kind::Sneaked => add(&mut s, format!("~{time}: ticks at a latch"), true, 0.0),
                        Kind::Lifted => add(&mut s, format!("~{time}: handfuls taken from sleepers"), true, 0.0),
                        Kind::Barred => { for q in watch.iter_mut().filter(|q| q.uid == e.who) { q.barred = true; } }
                        Kind::Robbed => {
                            let (slept, _, roof, held) = was.get(&e.whom).copied().unwrap_or((false, -1, false, 0.0));
                            add(&mut s, format!("~{time}: robberies"), true, 0.0);
                            add(&mut s, format!("{time}: the robbed one was asleep, share"), slept, 1.0);
                            add(&mut s, format!("{time}: the robbed one was asleep in the open, share"), slept && !roof, 1.0);
                            for q in robbed.iter_mut().filter(|q| q.uid == e.who && q.by == e.whom) { q.back = true; }
                            if let (Some(&i), Some(&j)) = (row.get(&e.whom), row.get(&e.who)) {
                                if a.age[i] >= ADULT {
                                    // someone else who stands as near the robber and lost nothing
                                    let other = (0..a.len()).filter(|&q| a.energy[q] > 0.0 && a.age[q] >= ADULT && q != i && q != j && gap(q, j) < 4.0).map(|q| a.uid[q]).next().unwrap_or(-1);
                                    robbed.push(Robbed { uid: e.whom, by: e.who, from: w.tick, night, slept, far: gap(i, j), gap: [f64::NAN; 3], struck: false, back: false, kin: false, other: other as f64, food: held });
                                }
                            }
                        }
                        Kind::Struck => {
                            for q in watch.iter_mut().filter(|q| q.uid == e.who && q.by == e.whom) { q.struck = true; }
                            for q in robbed.iter_mut().filter(|q| q.by == e.whom && w.tick > q.from) { if q.uid == e.who { q.struck = true; } else if w.tick - q.from <= 12 { if let (Some(&i), Some(&j)) = (row.get(&q.uid), row.get(&e.who)) { q.kin |= w.akin(i, j) || w.parent_of(i, j) || w.parent_of(j, i); } } }
                        }
                        _ => {}
                    }
                }
                watch.retain_mut(|q| {
                    let Some(&i) = row.get(&q.uid) else { return false };
                    if a.asleep[i] <= 0 { q.woke = true; }
                    let here = w.tile(i) as i32 == q.home;
                    if q.inside && !here { q.left = true; if let Some(&r) = row.get(&q.by) { if gap(i, r) > 6.0 { q.ran = true; } } }
                    let (hx, hy) = w.map.grid.centre(q.home as usize);
                    if !q.inside { let d = (a.x[i] - hx).hypot(a.y[i] - hy); if w.tick == q.from { q.far = d; } q.near = d; }
                    if w.tick - q.from < 30 { return true; }
                    let t = if q.night { "night" } else { "day" };
                    if q.inside {
                        let st = if q.slept { "was asleep inside" } else { "was awake inside" };
                        add(&mut s, format!("{t}, {st}: is awake at some time within 30 ticks, share"), q.woke, 1.0);
                        add(&mut s, format!("{t}, {st}: strikes the raider, share"), q.struck, 1.0);
                        add(&mut s, format!("{t}, {st}: bars the door, share"), q.barred, 1.0);
                        add(&mut s, format!("{t}, {st}: leaves the home, share"), q.left, 1.0);
                        add(&mut s, format!("{t}, {st}: gets more than 6 tiles away, share"), q.ran, 1.0);
                    } else if q.far <= 20.0 && !q.slept && q.far > 3.0 {
                        add(&mut s, format!("{t}, awake outside, 3 to 20 tiles off: is at least 2 tiles nearer home after 30 ticks, share"), q.near < q.far - 2.0, 1.0);
                        add(&mut s, format!("{t}, awake outside, 3 to 20 tiles off: is at least 2 tiles further off, share"), q.near > q.far + 2.0, 1.0);
                        add(&mut s, format!("{t}, awake outside, 3 to 20 tiles off: strikes the raider, share"), q.struck, 1.0);
                    }
                    false
                });
                robbed.retain_mut(|q| {
                    let (Some(&i), Some(&j)) = (row.get(&q.uid), row.get(&q.by)) else { return false };
                    let since = w.tick - q.from;
                    if since == 15 {
                        q.gap[0] = gap(i, j);
                        if let Some(&o) = row.get(&(q.other as i32)) { q.gap[1] = gap(o, j); }
                    }
                    if since < 60 { return true; }
                    let _ = (q.night, q.slept, q.far, q.food);
                    add(&mut s, "after a robbery, the robbed: strikes the robber within 60 ticks, share", q.struck, 1.0);
                    add(&mut s, "after a robbery, the robbed: wins food back from the robber within 60 ticks, share", q.back, 1.0);
                    add(&mut s, "after a robbery, the robbed: is within 3 tiles of the robber after 15 ticks, share", q.gap[0] <= 3.0, 1.0);
                    if !q.gap[1].is_nan() { add(&mut s, "after a robbery, a bystander who lost nothing: is within 3 tiles of the robber after 15 ticks, share", q.gap[1] <= 3.0, 1.0); }
                    add(&mut s, "after a robbery: a relative of the robbed strikes the robber within 12 ticks, share", q.kin, 1.0);
                    false
                });
            }
            s
        }).collect();
        println!("## {path}");
        let mut t = Sums::new();
        for s in &all { for (k, v) in s { let e = t.entry(k.clone()).or_default(); e.0 += v.0; e.1 += v.1; } }
        for time in ["night", "day"] {
            let g = |k: &str| t.get(&format!("~{time}: {k}")).copied().unwrap_or_default();
            let (py, aw) = (g("people-years").1, g("waking people-years").1);
            for k in ["raids on homes", "doors broken in", "takes from a store", "robberies", "ticks at a latch", "handfuls taken from sleepers"] { println!("{time:<6}{k:<22}{:>7.0} in all, {:>6.2} for each 1 person-year, {:>6.2} for each waking one", g(k).0, g(k).0 / py, g(k).0 / aw); }
        }
        for (k, v) in t.iter().filter(|(k, _)| !k.starts_with('~')) { println!("{:>6.1}%  of {:>6.0}  {k}", 100.0 * v.0 / v.1, v.1); }
    }
}
