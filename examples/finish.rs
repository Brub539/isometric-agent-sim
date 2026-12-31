//! finish: does anybody get to choose to go on with a sound hut, and how likely do they? STOCK, N islands of 96, to day DAYS.
//! For each time that a grown person who lives in such a hut decides: is it offered here or from afar, and what are its odds
//! next to those of the average choice; and why it isn't offered.
use isosim_engine::brain::network::odds;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;

const ROWS: [&str; 15] = ["decisions of those with a sound hut", "  that has room for a house", "    building is offered", "    stone is offered", "    odds of building when offered, %", "    odds of stone when offered, %",
    "    an even share would be, %", "    odds of going on, %", "  not offered: they stand elsewhere and forgot the way", "    has failed there lately", "    no wood known", "    another reason",
    "decisions of those without any home", "    building is offered", "    odds of building when offered, %"];

fn main() {
    let all = stock::load(std::env::args().nth(1).unwrap().as_ref()).unwrap();
    let get = |name: &str, usual: i32| std::env::var(name).map_or(usual, |v| v.parse().unwrap());
    let (n, days) = (get("N", 8) as u64, get("DAYS", 5));
    let runs: Vec<[f64; 15]> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 102, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 300 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut o = [0.0; 15];
        while p.world.tick < days * DAY {
            p.think();
            let w = &p.world;
            for i in (0..p.brains.len()).filter(|&i| p.thought[i] && p.world.agents.age[i] >= ADULT) {
                let Some(b) = &p.brains[i] else { continue };
                let (can, chance) = (&b.choice.can, odds(&b.thought.logits, &b.choice.can));
                let of = |goal: u8| (0..CHOICES).filter(|&c| can[c] && !matches!(chosen(c), Choose::GoOn | Choose::Offer(_)) && goal_of(c, u8::MAX) == goal).collect::<Vec<_>>();
                let sum = |all: &[usize]| 100.0 * all.iter().map(|&c| chance[c] as f64).sum::<f64>();
                let (build, stone) = (of(SETTLE), of(MASON));
                let home = usize::try_from(w.agents.home[i]).ok().and_then(|t| w.home_on(t));
                match home {
                    None => { o[12] += 1.0; if !build.is_empty() { o[13] += 1.0; o[14] += sum(&build); } }
                    Some(h) if w.homes.strength[h] >= SOUND_HUT - SLIGHT => {
                        o[0] += 1.0;
                        if w.could_be(h) < HOUSE || w.homes.strength[h] >= HOUSE - SLIGHT { continue }
                        o[1] += 1.0;
                        if can[GO_ON] { o[7] += 100.0 * chance[GO_ON] as f64; }
                        if !stone.is_empty() { o[3] += 1.0; o[5] += sum(&stone); }
                        if !build.is_empty() { o[2] += 1.0; o[4] += sum(&build); o[6] += 100.0 * build.len() as f64 / can.iter().filter(|c| **c).count() as f64; }
                        else {
                            let t = w.homes.tile[h] as usize;
                            let there = w.tile(i) == t || b.senses.goals[5] == t as i32;
                            let k = if !there { 8 } else if w.agents.failed[i] == SETTLE && w.tick < w.agents.failed_until[i] { 9 } else if w.map.wood[w.tile(i)] < 0 { 10 } else { 11 };
                            o[k] += 1.0;
                        }
                    }
                    _ => {}
                }
            }
            p.act();
        }
        o
    }).collect();
    let all: Vec<f64> = (0..15).map(|k| runs.iter().map(|r| r[k]).sum()).collect();
    for (k, name) in ROWS.iter().enumerate() {
        let v = match k { 4 | 6 => all[k] / all[2].max(1.0), 5 => all[5] / all[3].max(1.0), 7 => all[7] / all[1].max(1.0), 14 => all[14] / all[13].max(1.0), _ => all[k] / n as f64 };
        println!("{name:60}{v:10.2}");
    }
}
