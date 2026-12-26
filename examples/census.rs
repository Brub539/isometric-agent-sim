//! census STOCK...: what people do of all that we hope for, counted. N islands of SIZE tiles, 3 years, frozen brains.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::world::Kind;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
type Sums = BTreeMap<&'static str, (f64, f64)>;
fn add(s: &mut Sums, k: &'static str, a: f64, b: f64) { let e = s.entry(k).or_default(); e.0 += a; e.1 += b; }
fn main() {
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (n, size) = (get("N", 16), get("SIZE", 64));
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Sums> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: if std::env::var("NOPITS").is_ok() { ((1u32 << PARTS.len()) - 1) & !PITS } else { (1u32 << PARTS.len()) - 1 } };
            let mut p = Population::new(set, 510_000 + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = Sums::new();
            let mut slept: HashMap<i32, (f64, bool)> = HashMap::new(); // tiredness when it fell asleep
            let mut lasthit: HashMap<i32, (i32, i32)> = HashMap::new(); // robber -> tick, victim
            for _ in 0..3 * YEAR {
                p.think();
                let before = { let a = &p.world.agents; (a.asleep.clone(), a.tired.clone(), a.uid.clone(), a.energy.clone(), a.cap.clone()) };
                let sown0: Vec<i32> = vec![];
                let _ = sown0;
                { // what grown people are about to do
                    let w = &p.world; let a = &w.agents; let y = w.tick % YEAR;
                    for i in 0..a.len() {
                        if a.energy[i] <= 0.0 || a.age[i] < ADULT { continue; }
                        let act = p.actions[i]; let t = w.tile(i);
                        add(&mut s, "grown person-years", 1.0 / YEAR as f64, 0.0);
                        let py = 1.0 / YEAR as f64;
                        if a.asleep[i] <= 0 {
                            let sow = act == FARM && w.tiles.plant_at[t] < 0 && a.held[i] >= SEEDLING && a.held_look[i] >= 0 && a.held_look[i] != MEAT as i8 && w.vacant(t);
                            let tend = act == FARM && w.tiles.plant_at[t] >= 0;
                            let tree = act == FARM && !sow && !tend && a.shoot[i] && w.raises_trees(i, t);
                            add(&mut s, "sows, times a person and year", sow as u8 as f64, py);
                            add(&mut s, "tends plants, ticks a person and year", tend as u8 as f64, py);
                            add(&mut s, "plants a tree, times a person and year", tree as u8 as f64, py);
                            let lay = act == LAY_BY && a.held[i] > 0.0 && w.can(i, LAY_BY);
                            let home = w.home_on(t).is_some_and(|h| w.belongs(i, h));
                            add(&mut s, "puts food by at home, times a person and year", (lay && home) as u8 as f64, py);
                            add(&mut s, "puts food down in the open, times a person and year", (lay && !home) as u8 as f64, py);
                            add(&mut s, "sets walls or fences, ticks a person and year", (act == LAY) as u8 as f64, py);
                            add(&mut s, "milks, ticks a person and year", (act == DRINK_UP && w.milch(i).is_some() && a.water[i] >= 0.95 * WATER_FULL) as u8 as f64, py);
                            add(&mut s, "pours on a fire, times a person and year", (act == POUR && w.tiles.blaze[w.pours_at(t)] > 0.0) as u8 as f64, py);
                            add(&mut s, "makes or feeds a fire, times a person and year", (act == KINDLE) as u8 as f64, py);
                            add(&mut s, "builds, ticks a person and year", (act == BUILD) as u8 as f64, py);
                            add(&mut s, "builds, ticks a person and year, in the cold half", if y >= 600 { (act == BUILD) as u8 as f64 } else { 0.0 }, if y >= 600 { py } else { 0.0 });
                            add(&mut s, "builds, ticks a person and year, in the warm half", if y < 600 { (act == BUILD) as u8 as f64 } else { 0.0 }, if y < 600 { py } else { 0.0 });
                        } else {
                            add(&mut s, "asleep under a roof, share of sleep", (w.roof(t) > 0.0) as u8 as f64, 1.0);
                            add(&mut s, "asleep in the own home, share of sleep of those who have a sound one", if a.home[i] >= 0 && w.sheltered(a.home[i] as usize) { (a.home[i] == t as i32) as u8 as f64 } else { 0.0 }, (a.home[i] >= 0 && w.sheltered(a.home[i] as usize)) as u8 as f64);
                        }
                        add(&mut s, "asleep, share of time", (a.asleep[i] > 0) as u8 as f64, 1.0);
                        let night = w.tick % DAY > (DAYLIGHT * DAY as f64) as i32;
                        add(&mut s, "asleep, share of the night", (night && a.asleep[i] > 0) as u8 as f64, night as u8 as f64);
                        add(&mut s, "asleep, share of the day", (!night && a.asleep[i] > 0) as u8 as f64, !night as u8 as f64);
                        if (y == 700 || y == 1000) && w.tick > 0 { add(&mut s, "has a sound home in winter, share", (a.home[i] >= 0 && w.roof(a.home[i] as usize) >= HUT) as u8 as f64, 1.0); }
                        if (y == 640 || y == 880) && w.tick > 0 {
                            let own: f64 = w.pits_of(i).filter(|&t| w.tiles.pit_look[t] >= 0).map(|t| w.tiles.pit[t]).sum();
                            let hut = usize::try_from(a.home[i]).ok().filter(|&t| w.home_on(t).is_some()).map_or(0.0, |t| w.tiles.pile[t] / (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.age[j] >= ADULT && a.home[j] == a.home[i]).count().max(1) as f64);
                            let (b, h, all) = if y == 640 { ("kept in the ground by its own hand at tick 640, units", "kept in its hut for each grown-up at tick 640, units", "kept in all at tick 640, units") } else { ("kept in the ground by its own hand at tick 880, units", "kept in its hut for each grown-up at tick 880, units", "kept in all at tick 880, units") };
                            add(&mut s, b, own, 1.0); add(&mut s, h, hut, 1.0); add(&mut s, all, own + hut + a.held[i], 1.0);
                        }
                        if y == 640 { add(&mut s, "food in the hands at tick 640, units", a.held[i], 1.0); }
                        if y == 880 { add(&mut s, "food in the hands at tick 880, units", a.held[i], 1.0); }
                        if w.tick % 50 == 0 && a.asleep[i] <= 0 {
                            let hungry = a.energy[i] < 0.5 * a.cap[i];
                            let g = w.wild_neighbour(i).is_some_and(|x| w.animals.kind[x] == GRAZER);
                            add(&mut s, "hungry with a grazer in reach, share of waking moments", (hungry && g) as u8 as f64, 1.0);
                            add(&mut s, "carries a spear or bow, share", (a.spear[i] > 0.0 || a.bow[i] > 0.0) as u8 as f64, 1.0);
                            add(&mut s, "hungry (under half), share of waking moments", hungry as u8 as f64, 1.0);
                            let child = w.neighbour(i).filter(|&j| w.parent_of(i, j) && a.age[j] < ADULT);
                            add(&mut s, "own hungry child in reach and food in hand, share of waking moments", child.is_some_and(|j| a.energy[j] < 0.4 * a.cap[j] && a.held[i] > 0.05) as u8 as f64, 1.0);
                        }
                    }
                    if (y == 640 || y == 880 || y == 1050) && w.tick > 0 {
                        let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT).count() as f64;
                        let name = match y { 640 => "roots in the ground for each grown-up at tick 640, units", 880 => "roots in the ground for each grown-up at tick 880, units", _ => "roots in the ground for each grown-up at tick 1050, units" };
                        add(&mut s, name, w.tiles.pit.iter().sum::<f64>(), grown);
                        let leaf = match y { 640 => "leaves on plants for each grown-up at tick 640, units", 880 => "leaves on plants for each grown-up at tick 880, units", _ => "leaves on plants for each grown-up at tick 1050, units" };
                        add(&mut s, leaf, (0..w.plants.len()).filter(|&f| w.plants.biomass[f] > 0.0).map(|f| w.leaves(f)).sum::<f64>(), grown);
                    }
                    if y == 700 { for h in 0..w.homes.len() { if w.homes.strength[h] >= HUT && w.homes.owner[h] >= 0 { let t = w.homes.tile[h] as usize; add(&mut s, "food in a hut at tick 700, units", w.tiles.pile[t], 1.0); add(&mut s, "huts that are finished houses, share", (w.homes.strength[h] >= HOUSE - 0.01) as u8 as f64, 1.0); add(&mut s, "huts that have at least one load in the walls, share", (w.homes.timber[h] + w.homes.rock[h] >= 0.9) as u8 as f64, 1.0); } }
                        let grown = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT).count() as f64;
                        add(&mut s, "huts for ten grown-ups", 10.0 * (0..w.homes.len()).filter(|&h| w.homes.strength[h] >= HUT && w.homes.owner[h] >= 0).count() as f64, grown);
                        add(&mut s, "walls and fences standing for ten grown-ups", 10.0 * (0..w.works.len()).filter(|&k| w.works.wood[k] + w.works.stone[k] > 0.0).count() as f64, grown);
                        add(&mut s, "people for each who landed", w.alive() as f64, set.founders as f64 );
                        add(&mut s, "grazers for each person", (0..w.animals.len()).filter(|&x| w.animals.kind[x] == GRAZER && w.animals.food[x] > 0.0).count() as f64, w.alive() as f64);
                    }
                }
                p.act();
                let w = &p.world; let a = &w.agents;
                for i in 0..before.0.len() {
                    if a.uid[i] != before.2[i] || a.age[i] < ADULT { continue; }
                    if before.0[i] <= 0 && a.asleep[i] > 0 { let out = p.actions[i] != SLEEP; slept.insert(a.uid[i], (before.1[i], out)); add(&mut s, "falls asleep because worn out, share of sleeps", out as u8 as f64, 1.0); add(&mut s, "tiredness on lying down", before.1[i], 1.0); }
                    if a.died[i] != LIVING { let y = w.tick % YEAR; let winter = y > 850 || y < 60; add(&mut s, "deaths of grown-ups by hunger, share", (a.died[i] == STARVED) as u8 as f64, 1.0); add(&mut s, "deaths of grown-ups by cold, share", (a.died[i] == EXPOSURE) as u8 as f64, 1.0); add(&mut s, "deaths of grown-ups from late winter to spring, share", winter as u8 as f64, 1.0); }
                }
                let years = w.alive() as f64 / YEAR as f64;
                let mut c: BTreeMap<&'static str, f64> = BTreeMap::new();
                for e in &w.events {
                    let name = match e.kind { Kind::Hunted => "kills an animal, times a person and year (all ages)", Kind::Robbed => "robs, times a person and year (all ages)", Kind::Built => "finishes a windbreak or hut, times a person and year (all ages)", Kind::Buried => "buries, ticks a person and year (all ages)", Kind::DugUp => if e.who == e.whom { "digs up its own, ticks a person and year (all ages)" } else { "digs up what others buried, ticks a person and year (all ages)" }, Kind::Stole => "takes from a store of others, times a person and year (all ages)", Kind::Raided => "blows on doors, times a person and year (all ages)", Kind::Gave => "gives food, times a person and year (all ages)", _ => continue };
                    *c.entry(name).or_default() += 1.0;
                    if e.kind == Kind::Robbed { lasthit.insert(e.who, (w.tick, e.whom)); add(&mut s, "robbers struck by a third within 12 ticks, share", 0.0, 1.0); }
                }
                for e in w.events.iter().filter(|e| e.kind == Kind::Struck) { if let Some(&(t, v)) = lasthit.get(&e.whom) { if w.tick - t <= 12 && w.tick > t && e.who != v { add(&mut s, "robbers struck by a third within 12 ticks, share", 1.0, 0.0); lasthit.remove(&e.whom); } } }
                for name in ["buries, ticks a person and year (all ages)", "digs up its own, ticks a person and year (all ages)", "digs up what others buried, ticks a person and year (all ages)", "kills an animal, times a person and year (all ages)", "robs, times a person and year (all ages)", "finishes a windbreak or hut, times a person and year (all ages)", "takes from a store of others, times a person and year (all ages)", "blows on doors, times a person and year (all ages)", "gives food, times a person and year (all ages)"] { add(&mut s, name, c.get(name).copied().unwrap_or(0.0), years); }
                if w.alive() == 0 { break; }
            }
            s
        }).collect();
        println!("## {path}");
        let mut t = Sums::new();
        for s in &all { for (k, v) in s { add(&mut t, k, v.0, v.1); } }
        for (k, v) in &t {
            if v.1 == 0.0 { println!("{k}\t{:.1}", v.0); continue; }
            // error over islands
            let r = v.0 / v.1; let m = v.1 / n as f64;
            let e = (all.iter().map(|s| s.get(k).map_or(0.0, |x| (x.0 - r * x.1).powi(2))).sum::<f64>() / (n * (n - 1)) as f64).sqrt() / m;
            println!("{k}\t{r:.4}\t({e:.4})");
        }
    }
}
