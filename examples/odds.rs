//! odds: how likely is each step of the way to iron, for those who stand where it can be done? STOCK...
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::training::island::Stage;

fn main() {
    for path in std::env::args().skip(1) {
        let all = stock::load(path.as_ref()).unwrap();
        let mut sums = [(0.0f64, 0.0f64); 7];
        for seed in 0..12 {
            let set = Settings { w: 64, h: 64, founders: 80, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 900 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
            Stage::Midst.set(&mut p.world);
            for tick in 0..40 {
                if tick % 8 == 0 {
                    let w: &World = &p.world;
                    for i in 0..w.agents.len() {
                        let a = &w.agents;
                        if a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.age[i] < ADULT { continue }
                        let odds = p.leaning(w, i, None);
                        // Places come first among the choices, and acts after them.
                        let of = |act: u8| odds[act as usize + WAYS - 8] as f64;
                        let t = w.tile(i);
                        let ore = a.load[i] >= 1.0 && a.ore[i];
                        let mut add = |k: usize, v: f64| { sums[k].0 += v; sums[k].1 += 1.0 };
                        if ore && w.forge(t).is_some() { add(0, of(MAKE)); }
                        if ore && w.forge(t).is_none() { add(1, odds[9] as f64); }
                        if a.load[i] <= 0.0 && w.map.mines[t] == 2 && a.tool[i] >= PICK { add(2, of(HEW)); }
                        if a.load[i] <= 0.0 && a.tool[i] >= PICK && w.map.mines[t] != 2 { add(3, odds[14] as f64); }
                        if a.load[i] <= 0.0 && w.map.mines[t] == 1 { add(4, of(HEW)); }
                        if w.can_dress(i) { add(5, of(MAKE)); }
                        if a.load[i] > 0.0 && !a.rock[i] && w.craft(i, t).is_some() { add(6, of(MAKE)); }
                    }
                }
                p.tick();
            }
        }
        let names = ["smelt at a fire", "go to a fire with ore", "dig at a vein", "go to a vein", "break a boulder", "cut a stone", "work on wood"];
        println!("{}  {}", path.rsplit('/').next().unwrap(), names.iter().zip(&sums).map(|(n, s)| format!("{n} {:.1}% ({})", 100.0 * s.0 / s.1.max(1.0), s.1)).collect::<Vec<_>>().join(", "));
    }
}
