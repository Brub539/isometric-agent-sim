//! climbs: how people live with tall steps. STOCK [DAYS] : N islands of 128 with 182 people. STEEP=0 and LEVEL=0 for
//! the land and the building as they were.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::passage::{Step, Who};
use rayon::prelude::*;

const N_SHOWN: usize = 35;
const NAMES: [&str; N_SHOWN] = ["alive", "huts", "houses", "under a roof, of 100", "fields", "field blocks whole", "walls", "loads of earth moved, tiles", "posts",
    "died a day, of 100", "  starved", "  old", "  thirst", "  exposure", "  animals", "  illness", "  poison", "  fight", "  burnt", "  fall",
    "falls and jumps that hurt a day", "  from 3 levels", "  from 4 levels", "slips a day", "ticks spent climbing, of 1000", "ladders put up a day", "ladders standing", "with no way out now",
    "born a day, of 100", "steps moved a tick", "hunters", "grazers", "homes not level", "blocks with fields at two heights, of 100", "ms a tick"];

/// Can i get about on 80 tiles from where it is, on foot and climbing?
fn shut_in(w: &World, i: usize) -> bool {
    let (g, start) = (w.map.grid, w.ground(i));
    let mut seen = vec![start];
    let mut k = 0;
    while k < seen.len() && seen.len() < ROOM_ENOUGH {
        let t = seen[k];
        k += 1;
        if w.map.kind[t] == SEA { return false; }
        let (x, y) = g.place(t);
        for a in 1..AROUND {
            let Some(n) = g.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
            if !seen.contains(&n) && matches!(w.step_into(t, n, Who::Person(i)), Step::Open | Step::Climb(_)) { seen.push(n); }
        }
    }
    seen.len() < ROOM_ENOUGH
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let days: Vec<i32> = args.get(1).map_or("2,4,8".into(), |s| s.clone()).split(',').map(|v| v.parse().unwrap()).collect();
    let n = std::env::var("N").map_or(4, |v| v.parse::<u64>().unwrap());
    let runs: Vec<Vec<[f64; N_SHOWN]>> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 128, h: 128, founders: 182, parts: EVERY_PART };
        let mut p = Population::new(set, 7 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut from = 0;
        days.iter().map(|&d| {
            let mut n = [0.0; N_SHOWN];
            let (mut lives, mut ticks, begun) = (0.0, 0.0, std::time::Instant::now());
            while p.world.tick < d * DAY {
                let stood = p.world.ladders.len();
                let was: Vec<(f64, f64)> = p.world.agents.x.iter().zip(&p.world.agents.y).map(|(&x, &y)| (x, y)).collect();
                p.tick();
                let w = &p.world;
                let a = &w.agents;
                n[25] += w.ladders.len().saturating_sub(stood) as f64;
                for i in 0..a.len() {
                    if a.fell[i] > 0.0 {
                        let jumps = a.fell[i] == 3.0 || a.fell[i] == 4.0 || a.fell[i] == 2.5 || a.fell[i] == 3.5;
                        n[20] += 1.0;
                        n[21] += (a.fell[i] == 3.0) as u8 as f64;
                        n[22] += (a.fell[i] == 4.0) as u8 as f64;
                        n[23] += !jumps as u8 as f64;
                    }
                    if a.died[i] != LIVING && a.energy[i] <= 0.0 { n[9 + if a.died[i] == FELL { 10 } else { a.died[i] as usize }] += 1.0; n[9] += 1.0; continue; }
                    if a.energy[i] <= 0.0 { continue; }
                    lives += 1.0;
                    n[24] += (a.climbed[i] > 0.0) as u8 as f64;
                    n[28] += (a.age[i] == 1) as u8 as f64;
                    if let Some(&(x, y)) = was.get(i) { n[29] += (a.x[i] - x).hypot(a.y[i] - y).min(1.0); }
                }
                ticks += 1.0;
            }
            let ms = begun.elapsed().as_secs_f64() * 1000.0 / ticks;
            let w = &p.world;
            (9..20).chain([28]).for_each(|k| n[k] *= 100.0 * DAY as f64 / lives);
            [20, 21, 22, 23, 25].iter().for_each(|&k| n[k] /= (d - from) as f64);
            from = d;
            n[24] *= 1000.0 / lives;
            n[29] /= lives;
            n[34] = ms;
            n[0] = w.alive() as f64;
            let (mut uneven, mut wholes) = (0.0, 0.0);
            for h in 0..w.homes.len() {
                let s = w.homes.strength[h];
                if s < HUT { continue; }
                n[if s <= SOUND_HUT + 0.06 { 1 } else { 2 }] += 1.0;
                let tiles: Vec<usize> = w.tiles_of(w.plot_of(h)).collect();
                n[32] += tiles.iter().any(|&t| w.map.lies(t) != w.map.lies(tiles[0])) as u8 as f64;
            }
            let living: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0).collect();
            n[3] = 100.0 * living.iter().filter(|&&i| w.home_on(w.tile(i)).is_some_and(|h| w.homes.strength[h] >= HUT)).count() as f64 / living.len() as f64;
            let [wide, deep] = w.sizes[A_FIELD].map(|v| v as i32);
            for t in 0..w.tiles.tilled.len() {
                if !w.is_field(t) { continue; }
                n[4] += 1.0;
                let (x, y) = w.map.grid.place(t);
                let block: Vec<usize> = (0..deep).flat_map(|b| (0..wide).map(move |a| (x / wide * wide + a, y / deep * deep + b))).filter_map(|(x, y)| w.map.grid.tile(x, y)).filter(|&m| w.is_field(m)).collect();
                n[5] += (block.len() as i32 == wide * deep) as u8 as f64 / (wide * deep) as f64;
                wholes += 1.0 / block.len() as f64;
                uneven += block.iter().any(|&m| w.map.lies(m) != w.map.lies(t)) as u8 as f64 / block.len() as f64;
            }
            n[33] = 100.0 * uneven / wholes;
            n[6] = (0..w.works.len()).filter(|&k| w.works.wood[k] + w.works.stone[k] > 0.0).count() as f64;
            n[7] = w.map.shaped.len() as f64;
            n[8] = w.posts.iter().filter(|p| p.tile >= 0).count() as f64;
            n[26] = w.ladders.len() as f64;
            n[27] = living.iter().filter(|&&i| shut_in(w, i)).count() as f64;
            for (k, kind) in [(30, HUNTER), (31, GRAZER)] {
                n[k] = (0..w.animals.len()).filter(|&a| w.animals.kind[a] == kind && w.animals.food[a] > 0.0).count() as f64;
            }
            n
        }).collect()
    }).collect();
    print!("{:32}", "mean of an island, on day");
    days.iter().for_each(|d| print!("{d:>8}"));
    println!();
    for (k, name) in NAMES.iter().enumerate() {
        print!("{name:32}");
        for d in 0..days.len() { print!("{:8.2}", runs.iter().map(|r| r[d][k]).sum::<f64>() / n as f64); }
        println!();
    }
}
