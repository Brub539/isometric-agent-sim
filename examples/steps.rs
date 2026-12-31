//! steps: how high the ground of fresh islands steps, and what waters and lands lie beside each other. N islands, SIZE.
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

fn main() {
    let get = |name: &str, or: usize| std::env::var(name).map_or(or, |v| v.parse().unwrap());
    let (n, size) = (get("N", 12), get("SIZE", 128));
    let all: Vec<[f64; 23]> = (0..n as u64).into_par_iter().map(|seed| {
        let w = World::new(Settings { w: size, h: size, founders: 0, parts: EVERY_PART }, 7 + seed);
        let (m, mut o) = (&w.map, [0.0; 23]);
        let high = |t: usize| m.level[t] as i32;
        for t in 0..m.kind.len() {
            if m.kind[t] == SEA { continue }
            o[0] += 1.0;
            let mut low = false;
            m.grid.sides(t, |s| {
                if m.kind[t] == FRESH && m.kind[s] > FRESH && high(s) < high(t) { low = true; }
                if m.kind[t] == FRESH && m.kind[s] == FRESH && high(s) < high(t) { o[8] += 1.0; }
                if high(s) <= high(t) && m.kind[s] != SEA { o[1 + (high(t) - high(s)).min(5) as usize] += 1.0; }
                if m.kind[s] == SEA { o[9 + (high(t)).min(5) as usize] += 1.0; }
            });
            o[7] += low as u8 as f64;
            o[14] += (m.kind[t] == FRESH && m.flowx[t] == 0.0 && m.flowy[t] == 0.0) as u8 as f64;
            o[15] += (m.kind[t] == FRESH) as u8 as f64;
        }
        o[16] = m.land.len() as f64;
        o[17] = (0..m.kind.len()).filter(|&t| m.kind[t] > FRESH).count() as f64;
        for t in 0..m.kind.len() { o[18] += (m.kind[t] > FRESH && w.could_found(t)) as u8 as f64; }
        for t in 0..m.kind.len() { o[19] += (m.kind[t] > FRESH && w.best_plot(A_HOUSE, t, 0, None).is_some()) as u8 as f64; }
        // Lands that four legs get about on without a climb: how much of all dry land the largest takes, how many there
        // are of 30 tiles and more, and how much lies in smaller ones.
        let mut part = vec![usize::MAX; m.kind.len()];
        let mut sizes: Vec<usize> = vec![];
        for start in 0..part.len() {
            if part[start] != usize::MAX || m.kind[start] <= FRESH { continue }
            part[start] = sizes.len();
            let (mut open, mut size) = (vec![start], 0);
            while let Some(t) = open.pop() {
                size += 1;
                let (x, y) = m.grid.place(t);
                for a in 1..AROUND {
                    let Some(s) = m.grid.tile(x + STEP_X[a], y + STEP_Y[a]) else { continue };
                    if part[s] == usize::MAX && m.kind[s] > FRESH && (high(s) - high(t)).abs() <= 1 {
                        part[s] = sizes.len();
                        open.push(s);
                    }
                }
            }
            sizes.push(size);
        }
        sizes.sort();
        o[20] = 100.0 * *sizes.last().unwrap() as f64 / o[17];
        o[21] = sizes.iter().filter(|&&s| s >= 30).count() as f64;
        o[22] = 100.0 * sizes.iter().filter(|&&s| s < 30).sum::<usize>() as f64 / o[17];
        o
    }).collect();
    let names = ["tiles of land", "sides level", "one step", "two", "three", "four", "five and more", "fresh water above dry land beside it", "falls between waters", "", "sea beside level 1", "2", "3", "4", "of them still", "fresh tiles", "lived on", "dry tiles", "room for a hut", "room for a house", "largest walkable land, % of dry", "walkable lands of 30 tiles and more", "% of dry land in smaller ones"];
    for (k, name) in names.iter().enumerate() { println!("{name:40} {:9.1}", all.iter().map(|o| o[k]).sum::<f64>() / n as f64); }
}
