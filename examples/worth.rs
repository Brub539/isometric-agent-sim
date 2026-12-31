//! worth: is it worth having? The same people on the same islands, once as they are and once with something
//! given to every fourth grown-up at noon of the second day: how much better those are off than their twins,
//! in hundredths of the way from starved to full, summed up tick by tick as in training. STOCK.
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

type Give = fn(&mut World, usize);
const GIFTS: [(&str, Give); 20] = [
    ("nothing", |_, _| {}),
    ("a sharp stone tool", |w, i| (w.agents.tool[i], w.agents.iron[i]) = (1.0, 0.0)),
    ("an iron tool", |w, i| (w.agents.tool[i], w.agents.iron[i]) = (1.0, 1.0)),
    ("a bow and 12 stone arrows", |w, i| (w.agents.bow[i], w.agents.arrows[i], w.agents.tips[i]) = (1.0, 12.0, 0.0)),
    ("a bow and 12 iron arrows", |w, i| (w.agents.bow[i], w.agents.arrows[i], w.agents.tips[i]) = (1.0, 12.0, 1.0)),
    ("a sound hut", |w, i| home(w, i, SOUND_HUT, 0.0)),
    ("a house of stone", |w, i| home(w, i, HOUSE, 0.0)),
    ("a hut with four barrels and 6 of food", |w, i| { home(w, i, SOUND_HUT, 4.0); let t = w.agents.home[i]; if t >= 0 { let look = w.plants.look[0]; w.lay(t as usize, isosim_engine::agent::hands::Food { look, amount: 6.0, toxin: 0.0, bitter: 0.0, dry: 0.0 }); } }),
    ("told to make an iron edge", |w, i| told(w, i, SMITH)),
    ("told to make a barrel", |w, i| told(w, i, COOPER)),
    ("told to gather food", |w, i| told(w, i, GATHER)),
    ("told to build a home", |w, i| told(w, i, SETTLE)),
    ("a windbreak", |w, i| home(w, i, 0.5, 0.0)),
    ("sent to sleep every night", |_, _| {}),
    ("a hut, and sent home every night", |w, i| home(w, i, SOUND_HUT, 0.0)),
    ("a house, and sent home every night", |w, i| home(w, i, HOUSE, 0.0)),
    // For those who have a hut (OWNERS=1).
    ("their hut made a house of wood", |w, i| finish(w, i, false)),
    ("their hut made a house of stone", |w, i| finish(w, i, true)),
    ("told to bring one load for it", |w, i| told(w, i, SETTLE)),
    ("their hut gone", |w, i| { let t = w.agents.home[i] as usize; let h = w.home_on(t).unwrap(); w.homes.strength[h] = 0.3; }),
];
/// They have to do it themselves, with all that it costs.
fn told(w: &mut World, i: usize, goal: u8) {
    if let Some((at, who)) = w.place_for(i, goal) { w.begin_goal(i, goal, at, who); w.settle_mind(i, DONE); }
}
fn home(w: &mut World, i: usize, strength: f64, barrels: f64) {
    if w.agents.home[i] < 0 { let t = w.tile(i); w.build(i, t); }
    let Ok(t) = usize::try_from(w.agents.home[i]) else { return };
    let Some(h) = w.home_on(t) else { return };
    w.homes.strength[h] = w.homes.strength[h].max(strength);
    if strength >= HOUSE { w.homes.rock[h] = HOUSE_LOADS; }
    w.homes.barrels[h] = w.homes.barrels[h].max(barrels);
    w.homes.door[h] = w.sound_door(h);
    w.mark(t);
}
fn finish(w: &mut World, i: usize, rock: bool) {
    let t = w.agents.home[i] as usize;
    let had = (w.agents.load[i], w.agents.rock[i], w.agents.practice[i]);
    for _ in 0..2000 {
        if w.homes.strength[w.home_on(t).unwrap()] >= HOUSE - 0.01 { break }
        (w.agents.load[i], w.agents.rock[i], w.agents.cut[i]) = (1.0, rock, 1.0);
        w.build(i, t);
    }
    (w.agents.load[i], w.agents.rock[i], w.agents.practice[i]) = had;
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let n = std::env::var("N").map_or(24, |v| v.parse::<u64>().unwrap());
    let only: Vec<usize> = std::env::var("ONLY").map_or((0..GIFTS.len()).collect(), |v| v.split(',').map(|k| k.parse().unwrap()).collect());
    let at = std::env::var("FROM").map_or(DAY + DAY * 3 / 10, |v| v.parse().unwrap());
    let size: usize = std::env::var("SIZE").map_or(96, |v| v.parse().unwrap());
    let last = std::env::var("DAYS").map_or(2, |v| v.parse::<i32>().unwrap()) * DAY;
    let runs: Vec<Vec<Vec<f64>>> = (0..n).into_par_iter().map(|seed| {
        GIFTS.iter().enumerate().filter(|(g, _)| only.contains(g)).map(|(g, (_, give))| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 300 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
            for _ in 0..at { p.tick(); }
            let who: Vec<(usize, i32)> = (0..p.world.agents.len()).filter(|&i| p.world.agents.energy[i] > 0.0 && p.world.agents.age[i] >= ADULT && p.world.agents.age[i] < 5 * ADULT / 2).step_by(4).map(|i| (i, p.world.agents.uid[i])).collect();
            // OWNERS: one of each sound hut that has room for a house, instead.
            let who = if std::env::var("OWNERS").is_ok() {
                let w = &p.world;
                (0..w.homes.len()).filter(|&h| w.homes.strength[h] >= HUT && w.homes.strength[h] < HOUSE - 0.1 && w.homes.village[h] < 0 && w.could_be(h) >= HOUSE).filter_map(|h| {
                    (0..w.agents.len()).find(|&i| w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT && w.agents.home[i] == w.homes.tile[h] as i32).map(|i| (i, w.agents.uid[i]))
                }).collect()
            } else { who };
            // FAMILY: how their children fare counts too, as it does for them.
            let family = std::env::var("FAMILY").is_ok();
            let young: Vec<Vec<(usize, i32)>> = who.iter().map(|&(i, _)| (0..p.world.agents.len()).filter(|&j| p.world.agents.energy[j] > 0.0 && p.world.agents.age[j] < ADULT && p.world.parent_of(i, j)).map(|j| (j, p.world.agents.uid[j])).collect()).collect();
            for &(i, _) in &who { give(&mut p.world, i); }
            let mut out = vec![];
            let mut sum = vec![0.0; who.len()];
            for t in 1..=last {
                p.think();
                // Those who are sent to bed are sent again until day breaks.
                if (13..16).contains(&g) && isosim_engine::world::sunlight::brightness(p.world.tick) < 0.1 {
                    for &(i, uid) in &who {
                        let a = &p.world.agents;
                        if a.uid[i] != uid || a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.goal[i] == NAP { continue }
                        let at = usize::try_from(a.home[i]).ok().filter(|_| g > 13).unwrap_or(p.world.tile(i));
                        p.world.begin_goal(i, NAP, at, None);
                        p.world.settle_mind(i, DONE);
                    }
                }
                p.act();
                for (k, &(i, uid)) in who.iter().enumerate() {
                    let a = &p.world.agents;
                    let well = |i: usize, uid: i32| if a.uid[i] == uid && a.energy[i] > 0.0 { 1.0 + p.world.comfort(i) } else { 0.0 };
                    sum[k] += well(i, uid);
                    if family { sum[k] += 0.5 * young[k].iter().map(|&(j, uid)| well(j, uid)).sum::<f64>(); }
                }
                if [DAY / 2, DAY, last].contains(&t) { out.push(100.0 * sum.iter().sum::<f64>() / t as f64 / who.len().max(1) as f64); }
            }
            out
        }).collect()
    }).collect();
    for (g, k) in only.iter().enumerate() {
        let name = GIFTS[*k].0;
        let show = |k: usize| {
            let d: Vec<f64> = runs.iter().map(|r| r[g][k] - r[0][k]).collect();
            let m = d.iter().sum::<f64>() / n as f64;
            let e = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n * (n - 1)) as f64).sqrt();
            format!("{m:+5.1} ({e:.1})")
        };
        println!("{name:40} after half a day {}  a day {}  two days {}", show(0), show(1), show(2));
    }
}
