//! ditch: how far a ditch leads water from a river, by how deep it is, and what a wall across a river does.
use isosim_engine::settings::*; use isosim_engine::simulation::World;
fn main() {
    let parts = (1u32 << PARTS.len()) - 1;
    let set = Settings { w: 128, h: 128, founders: 0, parts };
    let mut far = [[0; 7]; 4]; let mut n_all = 0; let mut slow = std::time::Duration::ZERO; let mut turns = 0;
    let mut dams = [0usize; 6];
    for seed in 0..4 {
        let w0 = World::new(set, seed);
        let g = w0.map.grid;
        // Straight ways of dry land out of a river.
        let mut starts = vec![];
        for t in 0..w0.map.kind.len() { if w0.map.kind[t] == FRESH && (w0.map.flowx[t] != 0.0 || w0.map.flowy[t] != 0.0) {
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] { let (x, y) = g.place(t);
                let line: Vec<usize> = (1..=6).filter_map(|k| g.tile(x + dx * k, y + dy * k)).filter(|&n| w0.map.kind[n] > FRESH).collect();
                if line.len() == 6 { starts.push((t, line)); } } } }
        for (_, line) in starts.iter().step_by((starts.len() / 12).max(1)) { n_all += 1;
            for deep in 1..=4i8 { let mut w = w0.clone();
                for &n in line { for _ in 0..deep { if w.map.level[n] > 1 || w.map.dug[n] % 2 == 0 { w.heap_up(n, -1); } } }
                let at = std::time::Instant::now(); w.turn_rivers(); slow += at.elapsed(); turns += 1;
                let k = line.iter().take_while(|&&n| w.map.kind[n] == FRESH).count(); far[deep as usize - 1][k] += 1; } }
        for (t, _) in starts.iter().step_by((starts.len() / 12).max(1)) {
            for loads in [2, 4, 6] { let mut w = w0.clone(); let was = w.map.kind.clone();
                w.pile_up(*t, (loads as f64).min(4.0), (loads as f64 - 4.0).max(0.0), false, None); w.turn_rivers();
                let new = (0..was.len()).filter(|&n| was[n] != FRESH && w.map.kind[n] == FRESH).count();
                for _ in 0..1600 { w.step(&[]); }
                let gone = (0..was.len()).filter(|&n| was[n] == FRESH && w.map.kind[n] != FRESH).count();
                let k = loads / 2 - 1; dams[k] += new; dams[k + 3] += gone; } }
    }
    println!("{n_all} ditches of six tiles; by depth in loads, how many tiles of them fill (0 to 6): ");
    for (d, row) in far.iter().enumerate() { println!("  {} loads: {row:?}", d + 1); }
    println!("a wall across a river, {n_all} of them each: new water tiles with 2, 4, 6 loads {:?}, old ones gone after two days {:?}", dams[..3].iter().map(|v| v / n_all).collect::<Vec<_>>(), dams[3..].iter().map(|v| v / n_all).collect::<Vec<_>>());
    println!("one turn of all rivers: {:?}", slow / turns);
}
