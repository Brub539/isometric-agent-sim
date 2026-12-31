//! houses: how far people get with a full house, and what one takes. STOCK, N islands of 96, days 1 to DAYS. First by their own choice:
//! huts, those with room for a house, loads set in a day, and loads worn away. Then the same with some of those who
//! have a hut told, whenever they are well and it is light, to set in one load more.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;

fn main() {
    let all = stock::load(std::env::args().nth(1).unwrap().as_ref()).unwrap();
    let get = |name: &str, usual: i32| std::env::var(name).map_or(usual, |v| v.parse().unwrap());
    let (n, days) = (get("N", 8) as u64, get("DAYS", 4));
    for told in [false, true] {
        let runs: Vec<[f64; 16]> = (0..n).into_par_iter().map(|seed| {
            let set = Settings { w: 96, h: 96, founders: 102, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 300 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
            while p.world.tick < DAY { p.tick(); }
            let mut out = [0.0; 16];
            let mut before: Vec<(u32, f64)> = vec![];
            let mut began: std::collections::HashMap<u32, i32> = Default::default();
            while p.world.tick < days * DAY {
                if told {
                    let w = &mut p.world;
                    for h in (0..w.homes.len()).step_by(3) {
                        if w.homes.strength[h] < HUT || w.could_be(h) < HOUSE || w.homes.strength[h] >= HOUSE - 0.02 { continue }
                        let t = w.homes.tile[h] as usize;
                        began.entry(w.homes.tile[h]).or_insert(w.tick);
                        for i in 0..w.agents.len() {
                            let a = &w.agents;
                            let well = a.energy[i] > 0.45 * a.cap[i] && a.water[i] > 0.4 * WATER_FULL && a.age[i] >= ADULT && a.asleep[i] <= 0;
                            if a.home[i] == t as i32 && well && w.light() > 0.3 && a.goal[i] != SETTLE && a.goal[i] != MASON && w.belongs(i, h) {
                                w.begin_goal(i, SETTLE, t, None);
                            }
                        }
                    }
                }
                let was: Vec<(u8, i32)> = (0..p.world.agents.len()).map(|i| (p.world.agents.goal[i], p.world.agents.goal_at[i])).collect();
                p.tick();
                let w = &p.world;
                for i in 0..was.len() {
                    let a = &w.agents;
                    let Ok(t) = usize::try_from(a.home[i]) else { continue };
                    if a.energy[i] <= 0.0 || a.age[i] < ADULT { continue }
                    let Some(h) = w.home_on(t) else { continue };
                    let sound = w.homes.strength[h] >= SOUND_HUT - SLIGHT && w.could_be(h) >= HOUSE;
                    out[10] += sound as u8 as f64;
                    out[11] += (sound && a.load[i] > 0.0) as u8 as f64;
                    let new = (a.goal[i], a.goal_at[i]) != was[i];
                    if new && sound && a.goal_at[i] == t as i32 { if a.goal[i] == SETTLE { out[12] += 1.0; if a.load[i] > 0.0 { out[14] += 1.0; } } if a.goal[i] == MASON { out[13] += 1.0; } }
                }
                for h in 0..w.homes.len() {
                    let (t, loads) = (w.homes.tile[h], w.homes.timber[h] + w.homes.rock[h]);
                    if before.len() <= h { before.resize(h + 1, (0, 0.0)); }
                    if before[h].0 == t && w.homes.strength[h] > 0.0 {
                        let more = loads - before[h].1;
                        out[if more > 0.0 { 2 } else { 3 }] += more.abs();
                    }
                    before[h] = (t, loads);
                    if w.homes.strength[h] >= HOUSE - 0.02 {
                        if let Some(from) = began.remove(&t) { out[8] += 1.0; out[9] += (w.tick - from) as f64; }
                    }
                }
            }
            let w = &p.world;
            for h in (0..w.homes.len()).filter(|&h| w.homes.strength[h] >= HUT) {
                out[0] += 1.0;
                out[1] += (w.could_be(h) >= HOUSE) as u8 as f64;
                let loads = w.homes.timber[h] + w.homes.rock[h];
                out[4] += loads; out[5] += (loads > 1.0) as u8 as f64; out[6] += (loads >= 6.0) as u8 as f64; out[7] += (loads >= 11.5) as u8 as f64;
            }
            out[15] = w.alive() as f64;
            out
        }).collect();
        println!("{}", if told { "told to go on" } else { "as they like" });
        for (k, name) in ["huts and houses", "  with room for a house", "loads set in, all days", "loads worn away", "loads in them now", "  more than one load", "  half a house", "  a whole house", "houses finished on the way", "  ticks from hut to house, each", "ticks that somebody has a sound hut with room", "  and a load of something", "set out to build there", "set out to set stone there", "  set out to build with a load in hand", "alive"].iter().enumerate() {
            let sum: f64 = runs.iter().map(|r| r[k]).sum();
            println!("{name:34}{:8.1}", if k == 9 { sum / runs.iter().map(|r| r[8]).sum::<f64>().max(1.0) } else { sum / n as f64 });
        }
    }
}
