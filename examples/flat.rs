//! flat FROM TO: islands with a wide piece of level ground beside a stream, to lay out all buildings on.
use isosim_engine::settings::*;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let mut all: Vec<(i32, u64, i32, i32, i8, i32)> = (a[0]..a[1]).into_par_iter().filter_map(|seed| {
        let w = World::new(Settings { w: 128, h: 128, founders: 0, parts: (1u32 << PARTS.len()) - 1 }, seed);
        let g = w.map.grid;
        let mut best: Option<(i32, u64, i32, i32, i8, i32)> = None;
        for cy in (18..110).step_by(2) { for cx in (18..110).step_by(2) {
            let c = g.tile(cx, cy).unwrap();
            let l = w.map.level[c];
            if w.map.kind[c] <= FRESH || w.map.kind[c] == SNOW { continue; }
            let (mut score, mut river) = (0, 0);
            for y in cy - 13..=cy + 13 { for x in cx - 13..=cx + 13 {
                let t = g.tile(x, y).unwrap();
                let far = (x - cx).abs().max((y - cy).abs());
                let (k, m) = (w.map.kind[t], w.map.level[t]);
                if k == FRESH { if far <= 9 { score -= 6 } else { river += 1 } }
                else if k == SEA || k == SNOW { score -= 4 }
                else { score += if m == l { 2 } else { -((m as i32 - l as i32).abs()) } + if k == 3 { 0 } else { 0 } }
            } }
            score += river.min(14) * 8;
            if best.is_none_or(|b| score > b.0) { best = Some((score, seed, cx, cy, l as i8, river)); }
        } }
        best
    }).collect();
    all.sort(); all.reverse();
    for b in &all[..12] { println!("score {} seed {} at {} {} level {} river {}", b.0, b.1, b.2, b.3, b.4, b.5); }
    for b in &all[2..8] { show(b.1, b.2, b.3); }
}
#[allow(dead_code)]
fn show(seed: u64, cx: i32, cy: i32) {
    let w = World::new(Settings { w: 128, h: 128, founders: 0, parts: (1u32 << PARTS.len()) - 1 }, seed);
    println!("seed {seed}");
    for y in cy - 17..=cy + 17 { let s: String = (cx - 17..=cx + 17).map(|x| { let t = w.map.grid.tile(x, y).unwrap(); let k = w.map.kind[t]; if k == SEA { '~' } else if k == FRESH { '=' } else { (b'0' + w.map.level[t] as u8 + if w.map.wood_at(t) { 17 } else { 0 }) as char } }).collect(); println!("{s}"); }
}
