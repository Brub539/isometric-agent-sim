//! careful: one wood without people, from which so many loads are cut each day: by thinning (the thickest first, never
//! below a grown wood), by clearing (one tile after the other), and none.
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
fn main() {
    for seed in [1u64, 2, 3] {
        let w0 = World::new(Settings { w: 64, h: 64, founders: 0, parts: (1u32 << PARTS.len()) - 1 }, seed);
        // The largest wood by 100 tiles around its middle.
        let woods: Vec<usize> = (0..64 * 64).filter(|&t| w0.map.woodland[t]).collect();
        let far = |a: usize, b: usize| { let ((x, y), (u, v)) = (w0.map.grid.place(a), w0.map.grid.place(b)); (x - u).pow(2) + (y - v).pow(2) };
        let near = |c: usize| { let mut all = woods.clone(); all.sort_by_key(|&t| far(c, t)); all.truncate(100); all };
        let Some(&c) = woods.iter().min_by_key(|&&c| near(c).iter().map(|&t| far(c, t)).max()) else { continue };
        let here = near(c);
        for loads in [0.0, 20.0, 40.0, 60.0, 80.0] {
            for clears in [false, true] {
                let mut w = w0.clone();
                let (mut got, mut line) = (0.0, vec![]);
                for tick in 0..24 * DAY {
                    if loads > 0.0 && tick % 8 == 0 {
                        let some = loads * 8.0 / DAY as f64;
                        let has = |w: &World, t: usize| w.tiles.trees[t];
                        let pick = if clears { here.iter().copied().find(|&t| has(&w, t) > TWIGS) } else { here.iter().copied().filter(|&t| has(&w, t) > A_WOOD).max_by(|&a, &b| has(&w, a).total_cmp(&has(&w, b))) };
                        if let Some(t) = pick { w.fell(t, some); got += some; }
                    }
                    w.step(&[]);
                    if tick % (6 * DAY) == 6 * DAY - 1 { line.push(format!("{:3.0}%", here.iter().map(|&t| w.tiles.trees[t]).sum::<f64>())); }
                }
                println!("seed {seed} {loads:3} loads a day, {}: wood after each year {}, got {:.0}%", if clears { "clearing" } else { "thinning" }, line.join(" "), if loads > 0.0 { 100.0 * got / (24.0 * loads) } else { 0.0 });
                if loads == 0.0 { break; }
            }
        }
    }
}
