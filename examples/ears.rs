//! ears: what one worked tile gives in a year, day by day, with a harvest and without. CARE TILLED
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
fn main() {
    let v: Vec<f64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let (care, tilled) = (v[0], v[1]);
    for harvests in [false, true] {
        let set = Settings { w: 64, h: 64, founders: 0, parts: (1 << 31) - 1 };
        let mut w = World::new(set, 5);
        w.harvests = harvests;
        let mine: Vec<usize> = (0..w.plants.len()).filter(|&f| w.tiles.rich[w.plants.tile[f] as usize] > 0.4).step_by(7).take(60).collect();
        let tiles: Vec<usize> = mine.iter().map(|&f| w.plants.tile[f] as usize).collect();
        let (mut got, mut all) = (0.0, 0.0);
        println!("harvest {harvests}: day, picked a tile, standing, rich, still a plant");
        for tick in 0..YEAR {
            if tick % 200 == 0 && w.tick < (RIPE_TO * YEAR as f64) as i32 || tick % 800 == 0 && tick < 3000 {
                for &t in &tiles { if w.tiles.plant_at[t] >= 0 { let f = w.tiles.plant_at[t] as usize; w.plants.care[f] = care; w.tiles.tilled[t] = tilled; } }
            }
            if tick % 100 == 0 { for &t in &tiles { if w.tiles.plant_at[t] >= 0 { let f = w.tiles.plant_at[t] as usize;
                let some = if harvests { if w.is_ripe() { w.food_on(f) } else { 0.0 } } else { (w.food_on(f) - 0.7).max(0.0) };
                if some > 0.0 { w.pick_by_hand(f, some); got += some; } } } }
            w.step(&[]);
            if (tick + 1) % 400 == 0 {
                all += got;
                let n = tiles.len() as f64;
                let on = |g: &dyn Fn(usize) -> f64| tiles.iter().map(|&t| g(t)).sum::<f64>() / n;
                println!("{:4.1} {:6.2} {:6.2} {:6.2} {:5.2}", (tick + 1) as f64 / DAY as f64, got / n, on(&|t| usize::try_from(w.tiles.plant_at[t]).map_or(0.0, |f| w.plants.biomass[f] + w.plants.grain[f])), on(&|t| w.tiles.rich[t]), on(&|t| (w.tiles.plant_at[t] >= 0) as u8 as f64));
                got = 0.0;
            }
        }
        println!("a year: {:.2}", all / tiles.len() as f64);
    }
}
