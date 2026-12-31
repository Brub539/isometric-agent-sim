//! banks: how high the ground beside running water is, and how rivers stand through two years.
use isosim_engine::settings::*; use isosim_engine::simulation::World;
fn main() {
    let side: usize = std::env::args().nth(1).map_or(128, |v| v.parse().unwrap());
    let parts = (1u32 << PARTS.len()) - 1;
    let mut open = vec![]; 
    for seed in 0..6 {
        let mut w = World::new(Settings { w: side, h: side, founders: 0, parts }, seed);
        let all = w.map.kind.iter().filter(|&&k| k == FRESH).count();
        let row: Vec<String> = (0..24).map(|k| { for _ in 0..400 { w.step(&[]); } let _ = k; let n = w.tiles.wet.iter().zip(&w.tiles.ice).filter(|(a, b)| **a || **b).count(); format!("{:3.0}", 100.0 * n as f64 / all as f64) }).collect();
        open.push(row); println!("{seed} fresh {all:4} of {} land, % open each half day: {}", w.map.land.len(), open.last().unwrap().join(" "));
    }
}
