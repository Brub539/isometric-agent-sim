//! villages: how peoples live together, day by day. STOCK [DAYS], N islands, WITHOUT a part ("villages").
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

const ROWS: [&str; 19] = ["grown people", "children", "huts for 100 grown", "windbreaks for 100", "live in a hut %", "villages", "in a village %", "food in stores", "barrels in all homes", "offers open",
    "jobs taken", "jobs done", "homes for pay", "trees for pay", "own trees set", "helped another", "of that building", "trees near homes %", "died, for 100"];

/// BRING: from day 2.6 to 3.7 every villager with time gathers for the store, whether it wants to or not.
fn fill_the_store(p: &mut Population) {
    let w = &mut p.world;
    let day = (w.tick % YEAR) as f64 / DAY as f64;
    if !(2.6..3.7).contains(&day) { return }
    for i in 0..w.agents.len() {
        let a = &w.agents;
        let Some(v) = w.village_of(i) else { continue };
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        if a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.age[i] < ADULT || full < 0.5 || a.water[i] < 0.4 * WATER_FULL || a.tired[i] > 0.7 || w.light() < 0.3 { continue }
        let at = w.villages.tile[v] as usize;
        let laden = a.held[i] > 0.6 * w.arms_full(i);
        let on = |goal: u8| a.goal[i] == goal && a.goal_at[i] >= 0;
        if laden && !(on(PUT_BY) && a.goal_at[i] == at as i32) {
            w.begin_goal(i, PUT_BY, at, None);
        } else if !laden && !on(GATHER) && !on(PUT_BY) {
            if let Some((t, _)) = w.place_for(i, GATHER) { w.begin_goal(i, GATHER, t, None); }
        } else { continue }
        w.settle_mind(i, DONE);
        p.actions[i] = match w.pursue(i) { isosim_engine::goals::Do::Act(act) => act, _ => REST };
    }
}

fn a_hut_for_all(w: &mut World) {
    let a = &w.agents;
    let living: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT).collect();
    let near = |i: usize| living.iter().filter(|&&j| w.apart2(i, j) <= 144.0).count();
    let Some(&i) = living.iter().max_by_key(|&&i| near(i)) else { return };
    let (x, y) = w.map.grid.place(w.tile(i));
    for r in 0..6i32 { for b in -r..=r { for c in -r..=r {
        if let Some(t) = w.map.grid.tile(x + c, y + b) { if w.shape_by_hand(5, t) { 
            let h = w.home_on(t).unwrap(); w.homes.owner[h] = -1; w.homes.strength[h] = SOUND_HUT; return } }
    } } }
}

fn main() {
    let bring = std::env::var("BRING").is_ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let days = args.get(1).map_or(12, |v| v.parse::<usize>().unwrap());
    let n = std::env::var("N").map_or(12, |v| v.parse::<u64>().unwrap());
    let without = std::env::var("WITHOUT").unwrap_or_default();
    let parts = (0..PARTS.len()).filter(|&k| PARTS[k] != without).map(|k| 1u32 << k).sum();
    let runs: Vec<Vec<[f64; 19]>> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 64, h: 64, founders: 45, parts };
        let mut p = Population::new(set, 61_000 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut out = vec![];
        for day in 0..days {
            // HUT: on the second day an empty hut stands where most people are, for a store.
            if day == 2 && std::env::var("HUT").is_ok() { a_hut_for_all(&mut p.world); }
            // GIFT: so much food for every store each morning, to see what people do with a full one.
            if let Some(gift) = std::env::var("GIFT").ok().and_then(|v| v.parse::<f64>().ok()) {
                let look = p.world.plants.look[0];
                for v in 0..p.world.villages.len() {
                    if p.world.villages.number[v] >= 0 && p.world.storehouse(v).is_some() {
                        let (t, whose) = (p.world.villages.tile[v] as usize, p.world.whose_store(v));
                        p.world.lay_for(t, isosim_engine::agent::hands::Food { look, amount: gift, toxin: 0.0, bitter: 0.0, dry: 0.0 }, whose);
                    }
                }
            }
            let mut o = [0.0; 19];
            for _ in 0..DAY {
                let a = &p.world.agents;
                let was: Vec<(i32, i32, i32)> = (0..a.len()).map(|i| (a.job[i], a.goal_since[i], a.helps[i])).collect();
                let done: f64 = p.world.jobs.done.iter().sum();
                p.think();
                if bring { fill_the_store(&mut p); }
                p.act();
                let w = &p.world;
                let a = &w.agents;
                for i in 0..a.len().min(was.len()) {
                    if a.energy[i] <= 0.0 { o[18] += (a.died[i] > 0) as u8 as f64; continue }
                    if a.goal_since[i] != was[i].1 {
                        if a.job[i] >= 0 && was[i].0 != a.job[i] {
                            o[10] += 1.0;
                            o[12] += (a.goal[i] == SETTLE) as u8 as f64;
                            o[13] += (a.goal[i] == PLANT_TREES) as u8 as f64;
                        }
                        o[14] += (a.goal[i] == PLANT_TREES && a.job[i] < 0) as u8 as f64;
                        if a.helps[i] >= 0 {
                            o[15] += 1.0;
                            o[16] += (GOAL_KINDS[a.goal[i] as usize].1 == BUILDS) as u8 as f64;
                        }
                    }
                }
                o[11] += (w.jobs.done.iter().sum::<f64>() - done).max(0.0);
            }
            let w = &p.world;
            let a = &w.agents;
            let living: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0).collect();
            let grown = living.iter().filter(|&&i| a.age[i] >= ADULT).count() as f64;
            let h = &w.homes;
            let huts = (0..h.len()).filter(|&k| h.strength[k] >= HUT).count() as f64;
            let winds = (0..h.len()).filter(|&k| h.strength[k] > 0.0 && h.strength[k] < HUT).count() as f64;
            let near: Vec<usize> = (0..h.len()).filter(|&k| h.strength[k] > 0.0).flat_map(|k| {
                let (x, y) = w.map.grid.place(h.tile[k] as usize);
                (-5..=5).flat_map(move |b| (-5..=5).map(move |c| (x + c, y + b))).filter_map(|(x, y)| w.map.grid.tile(x, y)).collect::<Vec<_>>()
            }).collect();
            let g = grown.max(1.0);
            (o[0], o[1], o[2], o[3]) = (grown, living.len() as f64 - grown, 100.0 * huts / g, 100.0 * winds / g);
            o[4] = 100.0 * living.iter().filter(|&&i| a.home[i] >= 0 && w.roof(a.home[i] as usize) >= HUT).count() as f64 / living.len().max(1) as f64;
            let v: Vec<usize> = (0..w.villages.len()).filter(|&v| w.villages.number[v] >= 0).collect();
            o[5] = v.len() as f64;
            o[6] = 100.0 * living.iter().filter(|&&i| a.village[i] >= 0).count() as f64 / living.len().max(1) as f64;
            o[7] = v.iter().map(|&v| w.stored(v)).sum();
            o[8] = h.barrels.iter().sum();
            o[9] = (0..w.jobs.len()).filter(|&k| w.jobs.number[k] >= 0 && w.is_open(k)).count() as f64;
            o[17] = 100.0 * near.iter().map(|&t| w.tiles.trees[t]).sum::<f64>() / near.len().max(1) as f64;
            o[18] *= 100.0 / living.len().max(1) as f64;
            out.push(o);
        }
        out
    }).collect();
    for (r, name) in ROWS.iter().enumerate() {
        print!("{name:22}");
        for d in 0..days { print!("{:7.1}", runs.iter().map(|o| o[d][r]).sum::<f64>() / n as f64); }
        println!();
    }
}
