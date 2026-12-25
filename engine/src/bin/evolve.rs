//! evolve TICKS ISLANDS ODDS SIZE LOTTERY SEED
use isosim_engine::brain::{genome::*, WHOLE};
use isosim_engine::evolution::{archipelago::*, population::Customs};
use isosim_engine::settings::*;

fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let all = ((1u32 << PARTS.len()) - 1) & !BIRTHS;
    let set = Settings { w: 32, h: 32, shape: 0, founders: 32, parts: all, lottery: a[4] > 0.0 };
    let customs = Customs { mind: a.get(6).map_or(WHOLE, |v| *v as u32), mutation: Mutation { odds: a[2], size: a[3] }, frozen: false };
    let mut isles = Archipelago::new(set, a[5] as u64, a[1] as usize, &[], customs);
    let (start, stay) = (std::time::Instant::now(), 3000);
    let mut steps = 0;
    for turn in 1..=a[0] as usize / stay {
        let r = Report::total(&isles.run(stay));
        steps += r.lived;
        println!("tick {:6} life {:6.0} gen {:5.1} deaths {:?} acts {:?} {:.0}k/s", turn * stay, r.life(), r.generation, &r.deaths[1..], &r.acts[9..], steps as f64 / start.elapsed().as_secs_f64() / 1e3);
        let gen: f64 = 0.0; let _ = gen;
        if turn % 3 == 0 { isles.move_on(); }
    }
    let _ = GENES;
}
