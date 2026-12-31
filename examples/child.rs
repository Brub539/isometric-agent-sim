//! child: where food fails to reach the children who starve. STOCK FROM DAYS, N=12 islands. Every child under
//! 14 years that is alive at the tick FROM or born after it is followed until it dies, grows up or the time is up.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use rayon::prelude::*;
use std::collections::BTreeMap;

#[derive(Default, Clone)]
struct Life { from: i32, age: i32, end: i32, why: u8, mother_died: i32, father_died: i32, milk: f64, given: f64, own: f64, t: [f64; 12], meals: usize, hungry: f64, landed: bool, c: [f64; 8], lit: [f64; 6] }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(a[0].as_ref()).unwrap();
    let (from, days): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let n = std::env::var("N").map_or(12u64, |v| v.parse().unwrap());
    let runs: Vec<Vec<Life>> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 96, h: 96, founders: 102, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 300 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        for _ in 0..from { p.tick(); }
        let mut lives: BTreeMap<i32, Life> = BTreeMap::new();
        let mut done = vec![];
        for _ in 0..days * DAY {
            let before: Vec<(i32, f64, f64)> = { let g = &p.world.agents; (0..g.len()).map(|i| (g.uid[i], g.broth[i], g.eaten[i])).collect() };
            p.tick();
            let w = &p.world; let g = &w.agents;
            for i in 0..g.len() {
                if g.died[i] != LIVING { if let Some(mut l) = lives.remove(&g.uid[i]) { (l.end, l.why) = (g.age[i], g.died[i]); done.push(l); } continue }
                if g.energy[i] <= 0.0 || g.age[i] >= ADULT { if g.energy[i] > 0.0 { if let Some(mut l) = lives.remove(&g.uid[i]) { l.end = g.age[i]; done.push(l); } } continue }
                let l = lives.entry(g.uid[i]).or_insert_with(|| Life { from: g.age[i], landed: w.tick < 3 || g.age[i] > 5 && w.tick - from < 3, mother_died: -1, father_died: -1, ..Life::default() });
                l.age = g.age[i];
                let find = |uid: i32, row: i32| usize::try_from(row).ok().filter(|&m| m < g.len() && g.uid[m] == uid && g.energy[m] > 0.0);
                let (m, f) = (find(g.mother[i], g.mother_row[i]), find(g.father[i], g.father_row[i]));
                if m.is_none() && l.mother_died < 0 { l.mother_died = g.age[i]; }
                if f.is_none() && l.father_died < 0 { l.father_died = g.age[i]; }
                let food_in = before.get(i).filter(|b| b.0 == g.uid[i]).map_or(0.0, |b| (g.broth[i] + g.eaten[i] - b.1 - b.2).max(0.0));
                if food_in > 1e-6 { l.meals += 1; if g.last_action[i] == EAT || g.last_action[i] as usize >= 9 && food_in > 0.0 && g.helped[i] < 0 { l.own += food_in } else { l.given += food_in } }
                if g.age[i] >= NURSING {
                    // Where its energy goes: the body at rest, shivering, walking, and all the rest.
                    let genes = &g.genes[i]; let root = g.mass[i].sqrt();
                    let rate = BASAL_COST * root * root.sqrt() * (1.0 + LIMB_UPKEEP * genes[HACNS1] + GUT_UPKEEP * genes[DIET] + IMMUNE_UPKEEP * genes[RESISTANCE] + if g.sick[i] > 0 { FEVER } else { 0.0 } + g.thinking[i]);
                    let t = w.tile(i); let low = w.critical(i); let air = w.feels(i, t, w.light());
                    let extra = if air < low { ((low - air) / (BODY_TEMPERATURE - low) * (1.0 - HUDDLE_WARMTH * g.company[i])).min(SHIVER) } else { 0.0 };
                    let asleep = NAP_COST + (ASLEEP_COST - NAP_COST) * (1.0 - isosim_engine::world::sunlight::brightness(w.tick));
                    let still = if g.asleep[i] > 0 { asleep } else { 1.0 };
                    l.c[0] += rate * still; l.c[1] += rate * extra; if (1..=8).contains(&g.last_action[i]) { l.c[2] += WALK_COST * g.moved[i] * g.mass[i]; }
                    l.c[3] += POISON_COST * g.poison[i]; l.c[4] += food_in;
                    let q = if w.light() < 0.05 { 1 } else { 0 };
                    l.lit[q] += 1.0; l.lit[2 + q] += rate * (still + extra); l.lit[4 + q] += (g.asleep[i] > 0) as u8 as f64;                    l.t[0] += 1.0;
                    let far = |j: Option<usize>| j.map_or(f64::MAX, |j| (g.x[j] - g.x[i]).hypot(g.y[j] - g.y[i]));
                    let near = far(m).min(far(f));
                    l.t[1] += (near < 1.5) as u8 as f64; l.t[2] += (near < 8.0) as u8 as f64;
                    let hungry = g.energy[i] < 0.4 * g.cap[i];
                    if hungry {
                        l.hungry += 1.0;
                        let holds = |j: Option<usize>| j.is_some_and(|j| g.held[j] > 0.05);
                        l.t[3] += (near < 1.5) as u8 as f64;
                        l.t[4] += (holds(m) || holds(f)) as u8 as f64;
                        l.t[5] += (near < 1.5 && (holds(m) && far(m) < 1.5 || holds(f) && far(f) < 1.5)) as u8 as f64;
                        let t = w.tile(i);
                        let (x, y) = w.map.grid.place(t);
                        let (mut plant, mut pile) = (0.0f64, 0.0f64);
                        for dy in -4..=4 { for dx in -4..=4 { if let Some(n) = w.map.grid.tile(x + dx, y + dy) { if w.tiles.plant_at[n] >= 0 { plant = plant.max(w.leaves(w.tiles.plant_at[n] as usize)); } pile = pile.max(w.tiles.pile[n]); } } }
                        l.t[6] += (plant > 0.2) as u8 as f64; l.t[7] += (pile > 0.05) as u8 as f64;
                        l.t[8] += (g.asleep[i] > 0) as u8 as f64;
                        l.t[9] += (g.last_action[i] == EAT) as u8 as f64;
                        let full = |j: Option<usize>| j.is_some_and(|j| g.energy[j] > 0.5 * g.cap[j]);
                        l.t[10] += (full(m) || full(f)) as u8 as f64;
                        l.t[11] += (g.held[i] > 0.0) as u8 as f64;
                    }
                }
            }
        }
        done.extend(lives.into_values());
        done
    }).collect();
    let all: Vec<Life> = runs.into_iter().flatten().collect();
    println!("children followed {} (landed {}), grew up {}, starved {}, died otherwise {}, still children {}", all.len(), all.iter().filter(|l| l.landed).count(), all.iter().filter(|l| l.end >= ADULT).count(), all.iter().filter(|l| l.why == STARVED).count(), all.iter().filter(|l| l.why != 0 && l.why != STARVED).count(), all.iter().filter(|l| l.end == 0).count());
    for years in [(0, 3), (3, 5), (5, 8), (8, 11), (11, 14)] {
        let ticks = |l: &&Life| { let (a, b) = (years.0 * LIFE_YEAR, years.1 * LIFE_YEAR); let end = if l.end > 0 { l.end } else { l.age }; (end.min(b) - l.from.max(a)).max(0) as f64 };
        let lived: f64 = all.iter().map(|l| ticks(&l)).sum::<f64>() / LIFE_YEAR as f64;
        let d = |s: bool| all.iter().filter(|l| l.why != 0 && (l.why == STARVED) == s && l.end >= years.0 * LIFE_YEAR && l.end < years.1 * LIFE_YEAR).count();
        println!("  age {:2} to {:2}: {:6.0} years lived, starved {:4} ({:4.1} in 100 a year), other deaths {:3}", years.0, years.1, lived, d(true), 100.0 * d(true) as f64 / lived.max(1.0), d(false));
    }
    let k: Vec<&Life> = all.iter().filter(|l| l.why == STARVED).collect();
    let share = |f: &dyn Fn(&Life) -> bool| 100.0 * k.iter().filter(|l| f(l)).count() as f64 / k.len().max(1) as f64;
    println!("of those who starved: mother dead {:.0}%, father dead {:.0}%, both {:.0}%; never had a meal {:.0}%", share(&|l| l.mother_died >= 0), share(&|l| l.father_died >= 0), share(&|l| l.mother_died >= 0 && l.father_died >= 0), share(&|l| l.meals == 0));
    for (name, them) in [("starved", k.clone()), ("grew up", all.iter().filter(|l| l.end >= ADULT).collect())] {
        let s = |j: usize| them.iter().map(|l| l.t[j]).sum::<f64>();
        let h = them.iter().map(|l| l.hungry).sum::<f64>();
        println!("{name}, after weaning: a parent beside it {:.0}% of the time, within 8 tiles {:.0}%, hungry {:.0}%", 100.0 * s(1) / s(0), 100.0 * s(2) / s(0), 100.0 * h / s(0));
        println!("   while hungry: a parent beside it {:.0}%, a parent holds food {:.0}%, beside it with food {:.0}%, a parent is well fed {:.0}%, a plant within 4 tiles {:.0}%, food lying within 4 tiles {:.0}%, it sleeps {:.0}%, it eats {:.0}%, it holds food {:.0}%", 100.0 * s(3) / h, 100.0 * s(4) / h, 100.0 * s(5) / h, 100.0 * s(10) / h, 100.0 * s(6) / h, 100.0 * s(7) / h, 100.0 * s(8) / h, 100.0 * s(9) / h, 100.0 * s(11) / h);
        let c = |j: usize| them.iter().map(|l| l.c[j]).sum::<f64>() / s(0) * DAY as f64; let q = |j: usize| them.iter().map(|l| l.lit[j]).sum::<f64>();
        println!("   units a day: at rest {:.0}, shivering {:.0}, walking {:.0}, poison {:.0}, food {:.0}", c(0), c(1), c(2), c(3), c(4));
        println!("   a tick by day costs {:.3}, by night {:.3}; asleep by day {:.0}%, by night {:.0}%", q(2) / q(0), q(3) / q(1), 100.0 * q(4) / q(0), 100.0 * q(5) / q(1));
        println!("   food in: by itself {:.1}, from others {:.1} units each", them.iter().map(|l| l.own).sum::<f64>() / them.len().max(1) as f64, them.iter().map(|l| l.given).sum::<f64>() / them.len().max(1) as f64);
    }
}
