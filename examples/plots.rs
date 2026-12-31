//! plots: how what people build stands today. STOCK [DAYS] : N islands of 128 with 182 people.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

const SIDES: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)]; // as Land.downhill in the page: 0 is +y

fn look(w: &World) -> Vec<f64> {
    let g = w.map.grid;
    let mut n = vec![0.0; 44];
    let level = |t: usize| w.map.level[t] as i32;
    for h in 0..w.homes.len() {
        let s = w.homes.strength[h];
        if s <= 0.0 { continue; }
        let t = w.homes.tile[h] as usize;
        let (x, y) = g.place(t);
        let kind = if s < HUT { 0 } else if s <= SOUND_HUT + 0.06 { 1 } else { 2 };
        n[kind] += 1.0;
        let around: Vec<usize> = (1..9).filter_map(|a| g.tile(x + STEP_X[a], y + STEP_Y[a])).collect();
        let sides: Vec<usize> = SIDES.iter().filter_map(|&(a, b)| g.tile(x + a, y + b)).collect();
        n[3] += around.iter().any(|&m| w.tiles.home[m] >= 0) as u8 as f64;
        n[4] += sides.iter().any(|&m| w.tiles.home[m] >= 0) as u8 as f64;
        n[5] += sides.iter().any(|&m| w.tiles.work[m] >= 0) as u8 as f64;
        n[6] += (w.firm(t) < PATCHES) as u8 as f64;
        n[7] += sides.iter().any(|&m| w.map.kind[m] <= FRESH) as u8 as f64;
        n[8] += sides.iter().any(|&m| (level(m) - level(t)).abs() > 1) as u8 as f64;
        n[9] += sides.iter().any(|&m| w.map.trees_at(m)) as u8 as f64;
        // the way it opens
        let at = |(a, b): (i32, i32)| g.tile((x + a).clamp(0, g.w as i32 - 1), (y + b).clamp(0, g.h as i32 - 1)).unwrap();
        let plot = w.plot_of(h);
        let out = plot.front().next().unwrap();
        let front = at((out.0 - x, out.1 - y));
        n[36] += (0..w.homes.len()).any(|j| j != h && w.homes.strength[j] > 0.0 && plot.lines_up(w.plot_of(j)) >= 0.7) as u8 as f64;
        let blocked = w.tiles.home[front] >= 0 || w.tiles.work[front] >= 0 || w.map.kind[front] <= FRESH;
        n[10] += blocked as u8 as f64;
        n[11] += (w.tiles.home[front] >= 0) as u8 as f64;
        n[12] += (w.tiles.work[front] >= 0) as u8 as f64;
        n[13] += (w.map.kind[front] <= FRESH) as u8 as f64;
        n[14] += (level(front) - level(t)).abs().gt(&1) as u8 as f64;
        n[15] += (w.tiles.plant_at[t] >= 0) as u8 as f64;
        let shut = |a: i32, b: i32| g.tile(x + a, y + b).is_none_or(|m| w.tiles.home[m] >= 0 || w.tiles.work[m] >= 0 || w.map.kind[m] <= FRESH || (level(m) - level(t)).abs() > 1);
        n[16] += SIDES.iter().all(|&(a, b)| shut(a, b)) as u8 as f64;
        // room for two by two, and for two by one
        let free = |m: usize| w.tiles.home[m] < 0 && w.tiles.work[m] < 0 && w.map.kind[m] > FRESH && w.map.kind[m] != SNOW && w.map.level[m] == w.map.level[t] && w.firm(m) >= PATCHES;
        let near = |a: i32, b: i32| g.tile(x + a, y + b).is_some_and(free);
        n[17] += [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|&(a, b)| near(a, 0) && near(0, b) && near(a, b)) as u8 as f64;
        n[18] += SIDES.iter().any(|&(a, b)| near(a, b)) as u8 as f64;
        // the nearest other home
        let far = (0..w.homes.len()).filter(|&j| j != h && w.homes.strength[j] > 0.0).map(|j| { let (u, v) = g.place(w.homes.tile[j] as usize); (u - x).abs().max((v - y).abs()) }).min().unwrap_or(99);
        n[19] += far.min(20) as f64;
    }
    for k in 0..w.works.len() {
        let loads = w.works.wood[k] + w.works.stone[k];
        if loads <= 0.0 { continue; }
        let t = w.works.tile[k] as usize;
        let (x, y) = g.place(t);
        n[20] += 1.0;
        let has = |a: i32, b: i32| g.tile(x + a, y + b).is_some_and(|m| w.tiles.work[m] >= 0);
        let side = SIDES.iter().filter(|&&(a, b)| has(a, b)).count();
        let corner = [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().filter(|&&(a, b)| has(a, b)).count();
        n[21] += (side == 0 && corner == 0) as u8 as f64;
        n[22] += (side == 0 && corner > 0) as u8 as f64;
        n[23] += w.works.gate[k] as u8 as f64;
        n[24] += SIDES.iter().any(|&(a, b)| g.tile(x + a, y + b).is_some_and(|m| w.tiles.home[m] >= 0)) as u8 as f64;
        n[25] += (loads > 1.01) as u8 as f64;
        n[26] += (loads > 3.0) as u8 as f64;
        n[27] += loads;
        n[28] += (w.map.kind[t] == FRESH) as u8 as f64;
    }
    n[29] = w.alive() as f64;
    n[30] = w.yards.iter().filter(|&&v| v > 0).count() as f64;
    n[31] = w.agents.home.iter().zip(&w.agents.energy).filter(|&(&h, &e)| e > 0.0 && h >= 0).count() as f64;
    n[32] = w.fires.len() as f64;
    n[33] = w.fires.iter().filter(|&&t| w.tiles.home[t as usize] >= 0).count() as f64;
    n[34] = w.tiles.tilled.iter().filter(|&&v| v > 0.1).count() as f64;
    let bed = |x: i32, y: i32| g.tile(x, y).is_some_and(|t| w.tiles.tilled[t] > 0.1);
    let sides = |t: usize| { let (x, y) = g.place(t); SIDES.iter().filter(|s| bed(x + s.0, y + s.1)).count() };
    n[37] = (0..w.tiles.tilled.len()).filter(|&t| w.tiles.tilled[t] > 0.1 && sides(t) >= 2).count() as f64;
    n[38] = (0..w.tiles.tilled.len()).filter(|&t| w.tiles.tilled[t] > 0.1 && sides(t) == 0).count() as f64;
    // why the rest of the block of a bed that lies alone is no field: a plant that nobody tends, bare ground that
    // would do, ground that would not, and beds whose block is whole
    let [wide, deep] = w.sizes[5].map(|v| v as i32);
    for t in (0..w.tiles.tilled.len()).filter(|&t| w.tiles.tilled[t] > 0.1) {
        let (x, y) = g.place(t);
        let block: Vec<usize> = (0..deep).flat_map(|b| (0..wide).map(move |a| (x / wide * wide + a, y / deep * deep + b))).filter_map(|(x, y)| g.tile(x, y)).collect();
        let bare = block.iter().filter(|&&m| w.tiles.tilled[m] <= 0.1).count();
        n[41] += (bare == 0) as u8 as f64;
        if sides(t) > 0 { continue }
        n[39] += block.iter().any(|&m| m != t && w.joins_field(m)) as u8 as f64;
        n[40] += block.iter().any(|&m| m != t && w.tiles.plant_at[m] >= 0 && w.tiles.tilled[m] <= 0.1) as u8 as f64;
    }
    for k in 0..w.works.len() {
        if w.works.wood[k] + w.works.stone[k] <= 0.0 || w.works.gate[k] { continue; }
        let (x, y) = g.place(w.works.tile[k] as usize);
        n[42] += !SIDES.iter().any(|&(a, b)| g.tile(x + a, y + b).is_some_and(|m| w.tiles.work[m] >= 0)) as u8 as f64;
    }
    n[35] = w.map.props.iter().filter(|&&v| v > 0).count() as f64;
    n
}
const NAMES: [&str; 43] = ["windbreaks", "huts", "houses", "home within 8 tiles around", "home on a side", "wall on a side", "ground not wholly firm", "water on a side", "cliff on a side", "trees on a side",
  "door blocked", "  by a home", "  by a wall", "  by water", "  by a cliff", "plant on the same tile", "no way out on any side", "room for 2x2", "room for 2x1", "tiles to nearest home (sum)",
  "walls", "alone", "only corner to corner", "with a door", "beside a home", "more than a load", "more than 3", "loads", "in water", "alive", "closed ground", "people with home", "fires", "fires in homes", "tilled", "propped", "homes in line with another", "beds with two beside", "beds alone", "  and more could be dug there", "  and a wild plant is there", "beds in a whole block", "walls without a door, alone"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let days: Vec<i32> = args.get(1).map_or("2,4,6".into(), |s| s.clone()).split(',').map(|v| v.parse().unwrap()).collect();
    let n = std::env::var("N").map_or(4, |v| v.parse::<u64>().unwrap());
    let runs: Vec<Vec<Vec<f64>>> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 128, h: 128, founders: 182, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 7 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        days.iter().map(|&d| { while p.world.tick < d * DAY { p.tick(); } look(&p.world) }).collect()
    }).collect();
    print!("{:32}", "mean of an island, on day");
    days.iter().for_each(|d| print!("{d:>8}"));
    println!();
    for (k, name) in NAMES.iter().enumerate() {
        print!("{name:32}");
        for d in 0..days.len() { print!("{:8.1}", runs.iter().map(|r| r[d][k]).sum::<f64>() / n as f64); }
        println!();
    }
}
