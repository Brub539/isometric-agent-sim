//! hist: a number for the history of a few islands, to see whether anything changed. STOCK
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    let all = stock::load(std::env::args().nth(1).unwrap().as_ref()).unwrap();
    let out: Vec<String> = (0..4u64).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 100, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 50 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        if seed == 3 { p.world.begin_lived_in(0, 4000); }
        for _ in 0..2 * DAY { p.tick(); }
        let w = &p.world; let mut h = 0u64;
        let mut eat = |v: u64| h = (h ^ v).wrapping_mul(0x100000001b3).rotate_left(17);
        for v in w.agents.x.iter().chain(&w.agents.y).chain(&w.agents.energy).chain(&w.homes.strength).chain(&w.tiles.moist) { eat(v.to_bits()); }
        for v in &w.tiles.home { eat(*v as u64); }
        format!("{seed} {} {h:x}", w.alive())
    }).collect();
    out.iter().for_each(|l| println!("{l}"));
}
