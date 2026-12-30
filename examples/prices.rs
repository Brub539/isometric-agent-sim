//! prices STOCK: what the hour makes of the same things: for summer, the seasons between and winter, and for eight parts of the day,
//! what a tick of work in the open and a tick of rest in the shade cost where people are (water, shivering, tiredness), and where the grazers are.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
fn main() {
    let env = |n: &str| std::env::var(n).map_or(0.0, |v| v.parse::<f64>().unwrap());
    let (sun, works, saps) = (env("SUN"), env("WORKS"), env("SAPS"));
    let n = std::env::var("N").map_or(12usize, |v| v.parse().unwrap());
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<[[[f64; 12]; 8]; 3]> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 550_000 + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = [[[0.0; 12]; 8]; 3];
            for _ in 0..2 * YEAR {
                p.think();
                if p.world.tick % 5 == 0 {
                    let w = &p.world; let a = &w.agents; let y = w.tick % YEAR; let lit = w.light();
                    let c = &mut s[if (150..450).contains(&y) { 0 } else if (750..1050).contains(&y) { 2 } else { 1 }][(w.tick % DAY * 8 / DAY) as usize];
                    for i in 0..a.len() {
                        if a.energy[i] <= 0.0 || a.age[i] < ADULT { continue; }
                        let (t, low) = (w.tile(i), w.critical(i));
                        let air = w.air(t, lit); let bright = isosim_engine::world::sunlight::brightness(w.tick);
                        let cost = |feels: f64| ((SWEAT * (feels - low - COMFORT)).max(0.0), ((low - feels) / (BODY_TEMPERATURE - low)).clamp(0.0, 4.0), (feels - low - COMFORT).max(0.0) / 10.0 * saps);
                        let work = cost(air + sun * bright + works + if air < 20.0 { a.cloak[i] } else { 0.0 });
                        let rest = cost(air + if air < 20.0 { a.cloak[i] } else { 0.0 });
                        c[0] += 1.0; c[1] += air; c[2] += work.0; c[3] += rest.0; c[4] += work.1; c[5] += rest.1; c[6] += work.2;
                        if a.asleep[i] <= 0 { c[7] += 1.0; let mut near = 0.0; w.game_near.each(a.x[i], a.y[i], 8.0, |g| if w.animals.kind[g] == GRAZER && (w.animals.x[g] - a.x[i]).hypot(w.animals.y[g] - a.y[i]) < 8.0 { near = 1.0 }); c[8] += near; }
                    }
                    for g in 0..w.animals.len() { if w.animals.kind[g] == GRAZER && w.animals.food[g] > 0.0 {
                        let t = w.animal_tile(g); c[9] += 1.0; c[10] += (w.map.kind[t] == FOREST) as u8 as f64;
                        let mut wet = false; w.map.grid.sides(t, |q| wet |= w.tiles.wet[q]); c[11] += wet as u8 as f64; } }
                }
                p.act();
                if p.world.alive() == 0 { break; }
            }
            s
        }).collect();
        println!("## {path}");
        for (q, name) in ["summer", "between", "winter"].iter().enumerate() {
            println!("{name:<8} {:>6} | {:>10} {:>10} | {:>10} {:>10} | {:>8} | {:>8} | {:>8} {:>8}", "air", "sweat wk", "rest shade", "shiver wk", "rest shade", "tires x", "game 8", "in trees", "at water");
            for d in 0..8 { let v = |j: usize| all.iter().map(|s| s[q][d][j]).sum::<f64>(); let m = |j: usize| v(j) / v(0);
                println!("  hour {:>2}  {:>6.1} | {:>10.3} {:>10.3} | {:>10.2} {:>10.2} | {:>8.2} | {:>8.2} | {:>8.2} {:>8.2}", d * 3 + 5, m(1), m(2), m(3), m(4), m(5), 1.0 + m(6), v(8) / v(7).max(1.0), v(10) / v(9).max(1.0), v(11) / v(9).max(1.0)); }
        }
    }
}
