//! day: what grown people do in a day: by the hour, how far they go, how often they change what they do, how
//! long they sit by a fire, and how far along the chains of work they get. STOCK [FROM] [DAYS], N islands.
use isosim_engine::evolution::population::*;
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::mines::Ware;
use isosim_engine::world::Kind;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};

const WHAT: [(&str, &[u8]); 17] = [
    ("sleeps", &[SLEEP]), ("rests", &[REST]), ("walks", &[1, 2, 3, 4, 5, 6, 7, 8]), ("eats", &[EAT, EAT_HELD]), ("drinks", &[DRINK_UP]), ("gathers", &[TAKE]),
    ("farms", &[FARM]), ("fells or digs", &[HEW]), ("makes", &[MAKE]), ("builds", &[BUILD, LAY]), ("tends a fire", &[KINDLE]), ("hunts", &[HUNT]), ("stores", &[LAY_BY]),
    ("fights, breaks", &[HIT, BREAK]), ("gives", &[GIVE]), ("courts", &[WOO]), ("pours", &[POUR]),
];
const HOURS: usize = 12;
#[derive(Default, Clone)]
struct One { n: i32, x0: f64, y0: f64, x: f64, y: f64, far: f64, path: f64, changes: f64, last: usize, kinds: BTreeSet<usize> }
#[derive(Default)]
struct All { hours: Vec<[f64; 17]>, fire: [f64; 4], days: Vec<[f64; 4]>, num: std::collections::BTreeMap<&'static str, f64>, people: Vec<f64> }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let get = |k: usize, or: i32| args.get(k).map_or(or, |v| v.parse().unwrap());
    let (from, days, n) = (get(1, 2 * DAY), get(2, 3), std::env::var("N").map_or(8, |v| v.parse::<u64>().unwrap()));
    let size: usize = std::env::var("SIZE").map_or(96, |v| v.parse().unwrap());
    let runs: Vec<All> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, 100 + seed, all.clone(), Customs { mind: isosim_engine::brain::WHOLE, frozen: true, ..Customs::default() });
        let mut o = All { hours: vec![[0.0; 17]; HOURS], ..Default::default() };
        o.people.push(p.world.alive() as f64);
        let mut one: HashMap<i32, One> = HashMap::new();
        let mut had: HashMap<i32, (Option<Ware>, f64)> = HashMap::new();
        for tick in 0..from + days * DAY {
            p.tick();
            let w = &p.world;
            if w.alive() == 0 { break; }
            if tick < from - DAY && std::env::var("DEATHS").is_err() { continue; }
            let live = tick >= from;
            let a = &w.agents;
            if std::env::var("DEATHS").is_ok() { for i in (0..a.len()).filter(|&i| a.died[i] != LIVING) { let c = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire"][a.died[i] as usize]; *o.num.entry(Box::leak(format!("~{} {} day {}", if a.age[i] < ADULT { "child" } else { "grown" }, c, w.tick / DAY).into_boxed_str())).or_default() += 1.0; } }
            if live { for e in &w.events { *o.num.entry(match e.kind { Kind::Built => "homes built", Kind::Ruined => "homes lost", Kind::Forged => "ore smelted", Kind::Hunted => "animals killed", Kind::Struck => "blows", Kind::Gave => "gifts", Kind::Raised => "wall loads", _ => continue }).or_default() += 1.0; } }
            let at = (w.tick % DAY) as usize * HOURS / DAY as usize;
            let lit = ((w.tick % DAY) as f64) < DAYLIGHT * DAY as f64;
            for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT) {
                let now = (w.ware_of(i).filter(|_| a.load[i] >= 1.0), a.cut[i]);
                let was = had.insert(a.uid[i], now).unwrap_or(now);
                if !live { continue; }
                if now.0.is_some() && was.0 != now.0 { *o.num.entry(match now.0.unwrap() { Ware::Wood => "loads of wood", Ware::Earth => "loads of earth", Ware::Stone => "loads of stone", Ware::Ore => "loads of ore" }).or_default() += 1.0; }
                if now.1 >= 1.0 && was.1 < 1.0 { *o.num.entry("stones cut").or_default() += 1.0; }
                let k = if a.asleep[i] > 0 { 0 } else { WHAT.iter().position(|x| x.1.contains(&a.last_action[i])).unwrap_or(1) };
                o.hours[at][k] += 1.0;
                let near = w.fires.iter().any(|&t| { let (x, y) = w.map.grid.centre(t as usize); (x - a.x[i]).hypot(y - a.y[i]) < 2.5 }) as u8 as f64;
                o.fire[0] += near; o.fire[1] += 1.0;
                if lit { o.fire[2] += near; o.fire[3] += 1.0; }
                let s = one.entry(a.uid[i]).or_insert_with(|| One { x0: a.x[i], y0: a.y[i], x: a.x[i], y: a.y[i], last: 99, ..Default::default() });
                s.n += 1; s.path += (a.x[i] - s.x).hypot(a.y[i] - s.y); (s.x, s.y) = (a.x[i], a.y[i]);
                s.far = s.far.max((s.x - s.x0).hypot(s.y - s.y0));
                if k != s.last && k != 2 { s.changes += 1.0; }
                s.last = k; s.kinds.insert(k);
                if s.n == DAY { let s = one.remove(&a.uid[i]).unwrap(); o.days.push([s.far, s.path, s.changes, s.kinds.len() as f64]); }
            }
        }
        let w = &p.world; let a = &w.agents;
        let grown: Vec<usize> = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT).collect();
        let mut put = |name, v: f64| *o.num.entry(name).or_default() += v;
        put("=grown", grown.len() as f64);
        put("=stone tool", grown.iter().filter(|&&i| a.tool[i] >= PICK && a.iron[i] <= 0.0).count() as f64);
        put("=iron tool", grown.iter().filter(|&&i| a.iron[i] > 0.0).count() as f64);
        put("=bow", grown.iter().filter(|&&i| a.bow[i] > 0.5).count() as f64);
        put("=arrows", grown.iter().filter(|&&i| a.arrows[i] >= 1.0).count() as f64);
        put("=spear", grown.iter().filter(|&&i| a.spear[i] > 0.5).count() as f64);
        put("=pail", grown.iter().filter(|&&i| a.bucket[i] > 0.5).count() as f64);
        for h in (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0) {
            let s = w.homes.strength[h];
            put(if s < HUT { "=windbreaks" } else if s < SOUND_HUT + 0.1 { "=huts" } else { "=houses" }, 1.0);
            put("=barrels", w.homes.barrels[h].floor()); put("=stone loads in houses", w.homes.rock[h]);
            put("=food at home", w.tiles.pile[w.homes.tile[h] as usize]);
        }
        put("=under a roof", grown.iter().filter(|&&i| w.roof(w.tile(i)) >= HUT).count() as f64);
        o.people.push(w.alive() as f64);
        o
    }).collect();
    if std::env::var("QUICK").is_ok() { let t = |k: usize| runs.iter().map(|r| r.people[k.min(r.people.len()-1)]).sum::<f64>(); println!("{:.0} of 100", 100.0 * t(1) / t(0)); return; }
    let sum = |f: &dyn Fn(&All) -> f64| runs.iter().map(f).sum::<f64>();
    let grown = sum(&|r| r.num.get("=grown").copied().unwrap_or(0.0)).max(1.0);
    println!("people for every 100 that landed: {:.0}, islands with people {}/{}", 100.0 * sum(&|r| *r.people.last().unwrap()) / sum(&|r| r.people[0]), runs.iter().filter(|r| *r.people.last().unwrap() > 0.0).count(), n);
    println!("by a fire {:.0}% of the time, {:.0}% by daylight", 100.0 * sum(&|r| r.fire[0]) / sum(&|r| r.fire[1]), 100.0 * sum(&|r| r.fire[2]) / sum(&|r| r.fire[3]));
    let mut d: Vec<[f64; 4]> = runs.iter().flat_map(|r| r.days.clone()).collect();
    for (k, name) in ["farthest from where it woke", "tiles walked", "changes of activity", "kinds of activity"].iter().enumerate() {
        d.sort_by(|a, b| a[k].total_cmp(&b[k]));
        if !d.is_empty() { println!("in a day, {name}: {:.1} / {:.1} / {:.1} (a tenth below, half, a tenth above)", d[d.len() / 10][k], d[d.len() / 2][k], d[d.len() * 9 / 10][k]); }
    }
    let mut names: Vec<&str> = runs.iter().flat_map(|r| r.num.keys().copied()).collect(); names.sort(); names.dedup();
    let per_day = days as f64;
    println!("for 100 grown people, in a day: {}", names.iter().filter(|n| !n.starts_with('=') && !n.starts_with('~')).map(|n| format!("{n} {:.1}", 100.0 * sum(&|r| r.num.get(n).copied().unwrap_or(0.0)) / grown / per_day)).collect::<Vec<_>>().join(", "));
    for n in names.iter().filter(|n| n.starts_with('~')) { println!("{n}: {:.0}", sum(&|r| r.num.get(n).copied().unwrap_or(0.0))); }
    println!("for 100 grown people, at the end: {}", names.iter().filter(|n| n.starts_with('=')).map(|n| format!("{} {:.1}", &n[1..], 100.0 * sum(&|r| r.num.get(n).copied().unwrap_or(0.0)) / grown)).collect::<Vec<_>>().join(", "));
    println!("{:16}{}   all", "% of the hour", (0..HOURS).map(|h| format!("{:4}", (6 + 2 * h) % 24)).collect::<String>());
    let hour = |h: usize| sum(&|r| r.hours[h].iter().sum::<f64>()).max(1.0);
    let total: f64 = (0..HOURS).map(hour).sum();
    for k in 0..17 {
        println!("{:16}{}{:6.1}", WHAT[k].0, (0..HOURS).map(|h| format!("{:4.0}", 100.0 * sum(&|r| r.hours[h][k]) / hour(h))).collect::<String>(), 100.0 * (0..HOURS).map(|h| sum(&|r| r.hours[h][k])).sum::<f64>() / total);
    }
}
