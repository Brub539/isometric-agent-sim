// Is keeping food learned? At every decision of a grown person who is at least 60% full, stands on a plant without poison and has room in its hands: the odds that it
// picks, against chance (one over the number of things it could choose just then), by the time of the year, usual and hard winters apart. Second year is not used: islands
// live one year and a bit, with the winter set from tick 600 on. `ask`: the very same moment, asked again as if it were midsummer (tick 300) and as if it were tick 620.
use isosim_engine::agent::hands::Source; use isosim_engine::brain::{network::*, packed::Packed, WHOLE}; use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
const PICK: usize = TAKE as usize - 8 + WAYS;
fn main() { let n = std::env::var("N").map_or(16, |v| v.parse().unwrap()); for path in std::env::args().skip(1) { let f = stock::load(std::path::Path::new(&path)).unwrap();
 let rows: Vec<[[[f64; 5]; 12]; 2]> = (0..n * 2usize).into_par_iter().with_max_len(1).map(|job| { let hard = job % 2; let set = Settings { w: 80, h: 80, founders: 71, parts: (1u32 << PARTS.len()) - 1 };
  let mut p = Population::new(set, 44_000 + (job / 2) as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() }); let mut o = [[[0.0; 5]; 12]; 2];
  while p.world.tick < 1200 { let t = p.world.tick; if t >= 600 { p.world.winter = if hard == 1 { HARD } else { 1.0 }; } p.think(); let w = &p.world;
   if t >= 100 { for i in 0..p.brains.len() { if !p.thought[i] || w.agents.energy[i] <= 0.0 || w.agents.age[i] < ADULT { continue; } let Some(b) = &p.brains[i] else { continue };
     let near = w.within_reach(i, w.tile(i)); if !w.takes_food(i, near) || !near.is_some_and(|(s, x)| matches!(s, Source::Plant(_)) && x.toxin < 0.2) || (w.agents.energy[i] + w.agents.broth[i]) / w.agents.cap[i] < 0.6 || !b.choice.can[PICK] { continue; }
     let can = &b.choice.can; let e = &mut o[hard][(t / 100) as usize]; e[0] += 1.0; e[1] += 1.0 / can.iter().filter(|c| **c).count() as f64;
     let ask = |season: Option<f32>| { let mut s = b.senses.clone(); if let Some(v) = season { s.me[S_SEASON] = v; } let mut pk = Packed::default(); pk.pack(&s); let mut th = Thought::default(); think(&b.genome, &pk, &b.choice.memory, &mut th); odds(&th.logits, can)[PICK] as f64 };
     e[2] += ask(None); let at = |t: i32| { let mut c = 0.0; let _ = t; let q = (t as f64 / YEAR as f64 * std::f64::consts::TAU).sin(); c += q; c as f32 }; e[3] += ask(Some(at(300))); e[4] += ask(Some(at(620))); } }
   p.act(); } o }).collect();
 println!("{path}"); for hard in 0..2 { let g = |h: usize, j: usize| rows.iter().map(|r| r[hard][h][j]).sum::<f64>(); println!("  {} winter | odds to pick, by 100 ticks from 100 on: {} | times chance: {} | moments {}", ["usual", "hard "][hard], (1..12).map(|h| format!("{:.3}", g(h, 2) / g(h, 0).max(1.0))).collect::<Vec<_>>().join(" "), (1..12).map(|h| format!("{:.1}", g(h, 2) / g(h, 1).max(1e-9))).collect::<Vec<_>>().join(" "), (1..12).map(|h| format!("{:.0}", g(h, 0))).collect::<Vec<_>>().join(" "));
  if hard == 0 { let s = |j: usize| (1..12).map(|h| g(h, j)).sum::<f64>(); println!("  the same moments asked as if it were tick 300: {:.3}, as if it were tick 620: {:.3}, chance {:.3}", s(3) / s(0), s(4) / s(0), s(1) / s(0)); } } } }
